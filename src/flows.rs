//! NetFlow v5 y v9, IPFIX y sFlow v5 por UDP: quién gasta el ancho de banda, por IP y por aplicación.
//! Solo se aceptan paquetes de los equipos dados de alta en Hardware (por su IP); se suma en memoria y se vuelca
//! a la tabla `flows` cada minuto. Todo el parseo lee con `get`: un paquete corto o roto se descarta, nunca un panic.
use crate::config::FLOW_PORT;
use crate::db::{self, q};
use crate::p;
use crate::util::lock;
use anyhow::Result;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, UdpSocket};
use std::time::{Duration, Instant};

/// Días que se guardan los flujos (por minuto).
pub const KEEP_DAYS: i64 = 7;
/// Claves distintas por minuto como mucho: una red enorme o un escaneo no se comen la memoria.
const MAX_KEYS: usize = 50_000;

#[derive(Debug, PartialEq)]
pub struct Flow {
    pub src: IpAddr,
    pub dst: IpAddr,
    pub proto: u8,
    /// El de la aplicación: el menor de los dos (el del servidor casi siempre); 0 si no es TCP/UDP/SCTP.
    pub port: u16,
    pub bytes: u64,
}

/// Plantillas de v9 e IPFIX: (exportador, dominio, id) → campos (tipo, longitud).
pub type Templates = HashMap<(IpAddr, u32, u16), Vec<(u16, u16)>>;
/// Lo de un minuto: (origen, destino, protocolo, puerto) → bytes.
pub type Window = HashMap<(IpAddr, IpAddr, u8, u16), u64>;

/// Entero big-endian de n bytes (1 a 8) en b[at..]; None si no cabe.
fn be(b: &[u8], at: usize, n: usize) -> Option<u64> {
    let s = b.get(at..at.checked_add(n)?)?;
    (1..=8).contains(&n).then(|| s.iter().fold(0, |a, &x| a << 8 | x as u64))
}

fn ip(b: &[u8], at: usize, n: usize) -> Option<IpAddr> {
    let s = b.get(at..at.checked_add(n)?)?;
    match n {
        4 => Some(IpAddr::from(<[u8; 4]>::try_from(s).ok()?)),
        16 => Some(IpAddr::from(<[u8; 16]>::try_from(s).ok()?)),
        _ => None,
    }
}

fn app_port(proto: u8, sp: Option<u64>, dp: Option<u64>) -> u16 {
    match (proto, sp, dp) {
        (6 | 17 | 132, Some(a), Some(b)) => a.min(b) as u16,
        _ => 0,
    }
}

/// Los flujos de un paquete; los de un exportador sin plantilla todavía (v9/IPFIX) se pierden hasta que la mande.
pub fn parse(pkt: &[u8], from: IpAddr, tpl: &mut Templates) -> Vec<Flow> {
    let mut out = Vec::new();
    match be(pkt, 0, 2) {
        Some(5) => v5(pkt, &mut out),
        Some(9) => v9(pkt, from, tpl, &mut out, false),
        Some(10) => v9(pkt, from, tpl, &mut out, true),
        Some(0) if be(pkt, 0, 4) == Some(5) => sflow(pkt, &mut out),
        _ => None,
    };
    out
}

/// NetFlow v5: cabecera de 24 bytes y registros fijos de 48.
fn v5(b: &[u8], out: &mut Vec<Flow>) -> Option<()> {
    let rate = (be(b, 22, 2)? & 0x3fff).max(1); // 1 de cada N paquetes, si el equipo muestrea
    for i in 0..(be(b, 2, 2)? as usize).min(30) {
        let r = b.get(24 + i * 48..24 + (i + 1) * 48)?;
        let proto = be(r, 38, 1)? as u8;
        out.push(Flow { src: ip(r, 0, 4)?, dst: ip(r, 4, 4)?, proto, port: app_port(proto, be(r, 32, 2), be(r, 34, 2)), bytes: be(r, 20, 4)? * rate });
    }
    Some(())
}

/// NetFlow v9 e IPFIX (v10): la misma idea, con cabecera y números de conjunto distintos.
fn v9(b: &[u8], from: IpAddr, tpl: &mut Templates, out: &mut Vec<Flow>, ipfix: bool) -> Option<()> {
    let (mut at, dom, end) = if ipfix { (16, be(b, 12, 4)?, (be(b, 2, 2)? as usize).min(b.len())) } else { (20, be(b, 16, 4)?, b.len()) };
    while let (Some(id), Some(len)) = (be(b, at, 2), be(b, at + 2, 2)) {
        let len = len as usize;
        let set = b.get(at + 4..at + len).filter(|_| len >= 4 && at + len <= end)?;
        at += len;
        match id as u16 {
            0 if !ipfix => templates(set, (from, dom as u32), tpl, false),
            2 if ipfix => templates(set, (from, dom as u32), tpl, true),
            id @ 256.. => tpl.get(&(from, dom as u32, id)).and_then(|f| records(set, f, out)),
            // shortcut: sin plantillas de opciones (1 y 3), así que v9/IPFIX con muestreo cuentan solo lo muestreado; leer su campo 34 si algún equipo muestrea
            _ => None,
        };
    }
    Some(())
}

fn templates(s: &[u8], key: (IpAddr, u32), tpl: &mut Templates, ipfix: bool) -> Option<()> {
    let mut at = 0;
    while let (Some(id), Some(n)) = (be(s, at, 2), be(s, at + 2, 2)) {
        at += 4;
        let mut fields = Vec::new();
        for _ in 0..n {
            let t = be(s, at, 2)? as u16;
            fields.push((t, be(s, at + 2, 2)? as u16));
            at += if ipfix && t & 0x8000 != 0 { 8 } else { 4 }; // IPFIX: el de empresa lleva su número detrás
        }
        if id >= 256 && (tpl.len() < 1000 || tpl.contains_key(&(key.0, key.1, id as u16))) {
            tpl.insert((key.0, key.1, id as u16), fields);
        }
    }
    Some(())
}

fn records(s: &[u8], f: &[(u16, u16)], out: &mut Vec<Flow>) -> Option<()> {
    // shortcut: plantillas con campos de longitud variable (65535, solo IPFIX) se ignoran; leerlos si un exportador los usa para estos campos
    let size: usize = f.iter().map(|x| x.1 as usize).sum();
    if size == 0 || f.iter().any(|x| x.1 == 0xffff) {
        return None;
    }
    for r in s.chunks_exact(size) {
        let (mut src, mut dst, mut proto, mut sp, mut dp, mut inb, mut outb, mut at) = (None, None, 0, None, None, 0, 0, 0);
        for &(t, l) in f {
            let l = l as usize;
            match t {
                1 => inb = be(r, at, l).unwrap_or(0),
                23 => outb = be(r, at, l).unwrap_or(0),
                4 => proto = be(r, at, l).unwrap_or(0) as u8,
                7 => sp = be(r, at, l),
                11 => dp = be(r, at, l),
                8 | 27 => src = ip(r, at, l),
                12 | 28 => dst = ip(r, at, l),
                _ => {}
            }
            at += l;
        }
        if let (Some(src), Some(dst)) = (src, dst) {
            out.push(Flow { src, dst, proto, port: app_port(proto, sp, dp), bytes: if inb > 0 { inb } else { outb } });
        }
    }
    Some(())
}

/// sFlow v5: muestras de flujo (normales y expandidas) con la cabecera Ethernet en bruto, multiplicadas por la tasa de muestreo.
fn sflow(b: &[u8], out: &mut Vec<Flow>) -> Option<()> {
    let mut at = match be(b, 4, 4)? {
        1 => 12,
        2 => 24,
        _ => return None,
    } + 16; // agente, subagente, secuencia, tiempo y nº de muestras
    while let (Some(fmt), Some(len)) = (be(b, at, 4), be(b, at + 4, 4)) {
        let s = b.get(at + 8..(at + 8).checked_add(len as usize)?)?;
        at += 8 + len as usize;
        let (rate_at, recs) = match fmt {
            1 => (8, 32),
            3 => (12, 44),
            _ => continue, // contadores y formatos de empresa
        };
        let rate = be(s, rate_at, 4)?.max(1);
        let mut r = recs;
        // shortcut: solo el registro de cabecera en bruto (el que manda casi todo); añadir el 3 (IPv4 ya resumido) si un equipo no manda cabeceras
        while let (Some(rf), Some(rl)) = (be(s, r, 4), be(s, r + 4, 4)) {
            let d = s.get(r + 8..(r + 8).checked_add(rl as usize)?)?;
            r += 8 + rl as usize;
            if rf == 1
                && be(d, 0, 4) == Some(1)
                && let (Some(frame), Some(hl)) = (be(d, 4, 4), be(d, 12, 4))
                && let Some(f) = d.get(16..).and_then(|h| h.get(..hl as usize)).and_then(|h| ether(h, frame * rate))
            {
                out.push(f);
            }
        }
    }
    Some(())
}

fn ether(h: &[u8], bytes: u64) -> Option<Flow> {
    let mut at = 12;
    while matches!(be(h, at, 2)?, 0x8100 | 0x88a8) {
        at += 4; // VLAN
    }
    let p = h.get(at + 2..)?;
    let (src, dst, proto, l4) = match be(h, at, 2)? {
        0x0800 => (ip(p, 12, 4)?, ip(p, 16, 4)?, be(p, 9, 1)? as u8, (be(p, 0, 1)? as usize & 15) * 4),
        // shortcut: IPv6 con cabeceras de extensión queda con puerto 0
        0x86dd => (ip(p, 8, 16)?, ip(p, 24, 16)?, be(p, 6, 1)? as u8, 40),
        _ => return None,
    };
    Some(Flow { src, dst, proto, port: app_port(proto, be(p, l4, 2), be(p, l4 + 2, 2)), bytes })
}

pub fn add(w: &mut Window, f: &Flow) {
    let k = (f.src, f.dst, f.proto, f.port);
    // shortcut: pasado el límite, lo de claves nuevas de ese minuto no se cuenta; agrupar por /24 si una red real lo alcanza
    if w.len() < MAX_KEYS || w.contains_key(&k) {
        let v = w.entry(k).or_default();
        *v = v.saturating_add(f.bytes);
    }
}

/// Lo del minuto, a la tabla, en una sola transacción.
pub fn flush(w: &mut Window) -> Result<()> {
    if w.is_empty() {
        return Ok(());
    }
    let c = lock(db::writer());
    let tx = c.unchecked_transaction()?;
    {
        let mut st = tx.prepare_cached("INSERT INTO flows(ts, src, dst, proto, port, bytes) VALUES(strftime('%Y-%m-%d %H:%M:00', 'now'), ?, ?, ?, ?, ?)")?;
        for ((s, d, proto, port), b) in w.drain() {
            st.execute(rusqlite::params![s.to_string(), d.to_string(), proto, port, b.min(i64::MAX as u64) as i64])?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Las IPs de los equipos de Hardware: de los demás no se acepta nada.
fn exporters() -> Result<HashSet<IpAddr>> {
    Ok(q("SELECT host FROM sources", p![])?.iter().filter_map(|r| r["host"].as_str()?.trim().parse().ok()).collect())
}

/// El colector (CATLAN_FLOW_PORT, apagado con 0): un hilo, una ventana de un minuto en memoria.
pub fn server() {
    let s = match UdpSocket::bind(("0.0.0.0", *FLOW_PORT)) {
        Ok(s) => s,
        Err(e) => {
            println!("netflow: no puedo escuchar en UDP {} ({e}); prueba con otro CATLAN_FLOW_PORT (0 = apagado)", *FLOW_PORT);
            return;
        }
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(1)));
    let (mut buf, mut tpl, mut w) = (vec![0u8; 65535], Templates::new(), Window::new());
    let mut ok = exporters().unwrap_or_default();
    let mut last = Instant::now();
    loop {
        if let Ok((n, from)) = s.recv_from(&mut buf)
            && ok.contains(&from.ip())
        {
            for f in parse(buf.get(..n).unwrap_or_default(), from.ip(), &mut tpl) {
                add(&mut w, &f);
            }
        }
        if last.elapsed() >= Duration::from_secs(60) {
            last = Instant::now();
            if let Err(e) = flush(&mut w) {
                println!("netflow: {e}"); // la BD ocupada no tumba el colector; ese minuto se pierde
                w.clear();
            }
            ok = exporters().unwrap_or(ok);
        }
    }
}

/// Nombre de la aplicación por protocolo y puerto.
pub fn app_name(proto: i64, port: i64) -> String {
    let known = match (proto, port) {
        (1, _) => "ICMP",
        (58, _) => "ICMPv6",
        (17, 443) => "QUIC (HTTPS)",
        (_, 20 | 21) => "FTP",
        (_, 22) => "SSH",
        (_, 23) => "Telnet",
        (_, 25 | 465 | 587) => "Correo (SMTP)",
        (_, 53) => "DNS",
        (_, 67 | 68) => "DHCP",
        (_, 80 | 8080) => "HTTP",
        (_, 110 | 995) => "Correo (POP3)",
        (_, 123) => "NTP",
        (_, 137..=139) => "NetBIOS",
        (_, 143 | 993) => "Correo (IMAP)",
        (_, 161 | 162) => "SNMP",
        (_, 389 | 636) => "LDAP",
        (_, 443 | 8443) => "HTTPS",
        (_, 445) => "SMB (carpetas compartidas)",
        (_, 500 | 4500) => "IPsec",
        (_, 514) => "Syslog",
        (_, 1194) => "OpenVPN",
        (_, 1433) => "SQL Server",
        (_, 3306) => "MySQL",
        (_, 3389) => "Escritorio remoto (RDP)",
        (_, 5060 | 5061) => "SIP (telefonía)",
        (_, 5432) => "PostgreSQL",
        (_, 5900) => "VNC",
        (_, 51820) => "WireGuard",
        _ => "",
    };
    let p = match proto {
        6 => "TCP".into(),
        17 => "UDP".into(),
        132 => "SCTP".into(),
        n => format!("protocolo {n}"),
    };
    if !known.is_empty() {
        known.into()
    } else if port > 0 {
        format!("{p} {port}")
    } else {
        p
    }
}

/// Lo que más gasta en las últimas `hours` horas: por origen, por destino y por aplicación, con el nombre del inventario.
pub fn top(hours: i64, n: i64) -> Result<Value> {
    let since = format!("-{hours} hours");
    let by = |col: &str| {
        q(
            &format!(
                "SELECT {col} AS ip, (SELECT name FROM items WHERE ip = f.{col} ORDER BY id LIMIT 1) AS name, total(bytes) AS bytes FROM flows f WHERE ts >= datetime('now', ?) GROUP BY {col} ORDER BY bytes DESC LIMIT ?"
            ),
            p![&since, n],
        )
    };
    let mut apps = q("SELECT proto, port, total(bytes) AS bytes FROM flows WHERE ts >= datetime('now', ?) GROUP BY proto, port ORDER BY bytes DESC LIMIT ?", p![&since, n])?.rows;
    for a in &mut apps {
        let name = app_name(a["proto"].as_i64().unwrap_or(0), a["port"].as_i64().unwrap_or(0));
        a.insert("name".into(), json!(name));
    }
    let total = db::val("SELECT total(bytes) FROM flows WHERE ts >= datetime('now', ?)", p![&since])?;
    Ok(json!({"on": *FLOW_PORT, "hours": hours, "total": total, "src": by("src")?.rows, "dst": by("dst")?.rows, "apps": apps}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    const FROM: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));

    fn v5_packet() -> Vec<u8> {
        let mut p = vec![0, 5, 0, 2];
        p.resize(24, 0);
        p[22..24].copy_from_slice(&[0x40, 0x0a]); // muestreo 1 de 10 (modo en los 2 bits altos)
        for (s, d, sp, dp, bytes, proto) in [([10, 0, 0, 5], [8, 8, 8, 8], 51000u16, 53u16, 100u32, 17u8), ([10, 0, 0, 6], [1, 1, 1, 1], 443, 50123, 2000, 6)] {
            let mut r = [0u8; 48];
            r[0..4].copy_from_slice(&s);
            r[4..8].copy_from_slice(&d);
            r[20..24].copy_from_slice(&bytes.to_be_bytes());
            r[32..34].copy_from_slice(&sp.to_be_bytes());
            r[34..36].copy_from_slice(&dp.to_be_bytes());
            r[38] = proto;
            p.extend(r);
        }
        p
    }

    fn v9_packet(ipfix: bool) -> Vec<u8> {
        let be16 = |v: u16| v.to_be_bytes();
        // plantilla 300: origen, destino, protocolo, puertos y bytes (4)
        let fields: [(u16, u16); 6] = [(8, 4), (12, 4), (4, 1), (7, 2), (11, 2), (1, 4)];
        let mut t = [be16(300), be16(fields.len() as u16)].concat();
        for (a, b) in fields {
            t.extend([be16(a), be16(b)].concat());
        }
        let mut rec = vec![192, 168, 1, 10, 192, 168, 1, 20, 6];
        rec.extend([be16(49999), be16(445)].concat());
        rec.extend(5000u32.to_be_bytes());
        let set = |id: u16, body: &[u8]| [&be16(id)[..], &be16(body.len() as u16 + 4), body].concat();
        let body = [set(if ipfix { 2 } else { 0 }, &t), set(300, &[rec.clone(), vec![0, 0]].concat())].concat(); // 2 bytes de relleno
        let mut h = if ipfix { [&be16(10)[..], &be16(16 + body.len() as u16), &[0; 8], &7u32.to_be_bytes()].concat() } else { [&be16(9)[..], &be16(2), &[0; 12], &7u32.to_be_bytes()].concat() };
        h.extend(body);
        h
    }

    #[test]
    fn netflow_v5() {
        let f = parse(&v5_packet(), FROM, &mut Templates::new());
        assert_eq!(f.len(), 2);
        assert_eq!(f[0], Flow { src: "10.0.0.5".parse().unwrap(), dst: "8.8.8.8".parse().unwrap(), proto: 17, port: 53, bytes: 1000 });
        assert_eq!((f[1].port, f[1].bytes), (443, 20000));
    }

    #[test]
    fn netflow_v9_e_ipfix() {
        for ipfix in [false, true] {
            let mut tpl = Templates::new();
            let f = parse(&v9_packet(ipfix), FROM, &mut tpl);
            assert_eq!(f, vec![Flow { src: "192.168.1.10".parse().unwrap(), dst: "192.168.1.20".parse().unwrap(), proto: 6, port: 445, bytes: 5000 }], "ipfix={ipfix}");
            // la plantilla queda guardada para ese exportador y su dominio
            assert!(tpl.len() == 1 && tpl.contains_key(&(FROM, 7, 300)));
        }
    }

    #[test]
    fn sflow_v5() {
        let u32b = |v: u32| v.to_be_bytes().to_vec();
        // trama Ethernet con VLAN, IPv4 y TCP 10.1.1.1:443 → 10.1.1.2:50000
        let mut fr = vec![0u8; 12];
        fr.extend([0x81, 0, 0, 1, 0x08, 0]);
        let mut ip4 = vec![0x45, 0, 0, 40, 0, 0, 0, 0, 64, 6, 0, 0, 10, 1, 1, 1, 10, 1, 1, 2];
        ip4.extend([1, 187, 0xc3, 0x50]);
        fr.extend(ip4);
        let rec = [u32b(1), u32b(1500), u32b(0), u32b(fr.len() as u32), fr.clone()].concat();
        let sample = [u32b(1), u32b(0), u32b(256), u32b(0), u32b(0), u32b(1), u32b(2), u32b(1), u32b(1), u32b(rec.len() as u32), rec].concat();
        let p = [u32b(5), u32b(1), vec![192, 0, 2, 1], u32b(0), u32b(1), u32b(0), u32b(1), u32b(1), u32b(sample.len() as u32), sample].concat();
        let f = parse(&p, FROM, &mut Templates::new());
        assert_eq!(f, vec![Flow { src: "10.1.1.1".parse().unwrap(), dst: "10.1.1.2".parse().unwrap(), proto: 6, port: 443, bytes: 1500 * 256 }]);
        for n in 0..p.len() {
            parse(&p[..n], FROM, &mut Templates::new()); // corto: sin panic
        }
    }

    #[test]
    fn paquetes_cortos_o_rotos_sin_panic() {
        let mut tpl = Templates::new();
        for p in [v5_packet(), v9_packet(false), v9_packet(true)] {
            for n in 0..p.len() {
                parse(&p[..n], FROM, &mut tpl);
                let mut bad = p.clone();
                bad[n] ^= 0xff; // un byte cambiado en cada sitio
                parse(&bad, FROM, &mut tpl);
                bad[n] = 0;
                parse(&bad, FROM, &mut tpl);
            }
        }
        // v5 cortado a mitad del segundo registro: el primero vale
        assert_eq!(parse(&v5_packet()[..24 + 48 + 10], FROM, &mut Templates::new()).len(), 1);
        // longitudes absurdas
        parse(&[0, 9, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 44, 255, 255], FROM, &mut tpl);
        parse(&[0, 0, 0, 5, 0, 0, 0, 1, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 1, 255, 255, 255, 255], FROM, &mut tpl);
    }

    #[test]
    fn agregacion_top() {
        db::test_init();
        let mut w = Window::new();
        let f = |s: &str, d: &str, port, bytes| Flow { src: s.parse().unwrap(), dst: d.parse().unwrap(), proto: 6, port, bytes };
        for x in [f("198.51.100.1", "203.0.113.9", 443, 700), f("198.51.100.1", "203.0.113.9", 443, 300), f("198.51.100.2", "203.0.113.9", 3389, 50), f("198.51.100.3", "203.0.113.8", 445, 400)] {
            add(&mut w, &x);
        }
        assert_eq!(w.len(), 3); // los dos primeros, sumados
        q("INSERT INTO items(name, ip) VALUES('portátil de Ana', '198.51.100.1')", p![]).unwrap();
        q("INSERT INTO flows(ts, src, dst, proto, port, bytes) VALUES(datetime('now', '-3 hours'), '198.51.100.9', '203.0.113.9', 6, 22, 99999)", p![]).unwrap(); // fuera de la última hora
        flush(&mut w).unwrap();
        assert!(w.is_empty());
        let t = top(1, 2).unwrap();
        assert_eq!(t["src"], json!([{"ip": "198.51.100.1", "name": "portátil de Ana", "bytes": 1000.0}, {"ip": "198.51.100.3", "name": null, "bytes": 400.0}]));
        assert_eq!(t["dst"][0], json!({"ip": "203.0.113.9", "name": null, "bytes": 1050.0}));
        assert_eq!(t["apps"][0]["name"], "HTTPS");
        assert_eq!(t["total"], 1450.0);
        assert_eq!(app_name(6, 8000), "TCP 8000");
    }
}
