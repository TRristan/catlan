//! Lo lento de Windows, sin PowerShell: WMI (sistema, modelo, parches, seguridad), el Visor de eventos (wevtapi) y
//! Windows Update (su API COM). Las mismas claves que enviaba el Kitty de PowerShell, para que catlan no note el cambio.
use chrono::{DateTime, Local, NaiveDateTime, TimeZone, Utc};
use serde_json::{Value, json};
use std::collections::HashMap;
use wmi::{Variant, WMIConnection};

type Row = HashMap<String, Variant>;

/// Las filas de una consulta WMI; None si ese espacio de nombres no existe aquí (un Windows Server sin Centro de seguridad…).
fn rows(ns: &str, q: &str) -> Option<Vec<Row>> {
    WMIConnection::with_namespace_path(ns).and_then(|c| c.raw_query::<Row>(q)).ok()
}

fn text(r: &Row, k: &str) -> String {
    match r.get(k) {
        Some(Variant::String(s)) => s.trim().to_string(),
        _ => String::new(),
    }
}

fn int(r: &Row, k: &str) -> Option<i64> {
    Some(match r.get(k)? {
        Variant::I1(n) => *n as i64,
        Variant::I2(n) => *n as i64,
        Variant::I4(n) => *n as i64,
        Variant::I8(n) => *n,
        Variant::UI1(n) => *n as i64,
        Variant::UI2(n) => *n as i64,
        Variant::UI4(n) => *n as i64,
        Variant::UI8(n) => *n as i64,
        Variant::Bool(b) => *b as i64,
        Variant::String(s) => s.trim().parse().ok()?,
        _ => return None,
    })
}

const UTC_S: &str = "%Y-%m-%dT%H:%M:%SZ";

/// `since`: el «now» de la vez anterior. En UTC con Z; el Kitty de PowerShell la guardaba en hora local, sin zona.
fn parse_since(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s).map(|d| d.with_timezone(&Utc)).ok().or_else(|| {
        let n = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S").ok()?;
        Local.from_local_datetime(&n).earliest().map(|d| d.with_timezone(&Utc))
    })
}

/// Sistema, modelo, nº de serie, eventos desde `since` (o el último día), parches y seguridad.
pub fn slow(since: Option<&str>) -> Value {
    let now = Utc::now();
    let from = since.and_then(parse_since).filter(|f| *f <= now).unwrap_or(now - chrono::Duration::days(1));
    let one = |ns: &str, q: &str| rows(ns, q).and_then(|v| v.into_iter().next()).unwrap_or_default();
    let os = one(r"ROOT\CIMV2", "SELECT Caption, Version FROM Win32_OperatingSystem");
    let cs = one(r"ROOT\CIMV2", "SELECT Manufacturer, Model FROM Win32_ComputerSystem");
    let serial = text(&one(r"ROOT\CIMV2", "SELECT SerialNumber FROM Win32_BIOS"), "SerialNumber");
    const JUNK: [&str; 7] = ["0", "none", "default string", "to be filled by o.e.m.", "system serial number", "not specified", "not applicable"];
    let serial = if JUNK.contains(&serial.to_lowercase().as_str()) { String::new() } else { serial };
    json!({
        "now": now.format(UTC_S).to_string(),
        "osver": format!("{} {}", text(&os, "Caption"), text(&os, "Version")).trim(),
        "model": format!("{} {}", text(&cs, "Manufacturer"), text(&cs, "Model")).trim(),
        "serial": serial, "events": events(from), "patch": patch(), "sec": security(),
    })
}

/// El último parche instalado y si Windows espera un reinicio (los pendientes, aparte: buscarlos tarda minutos).
fn patch() -> Value {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;
    let has = |k: &str| RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(k).is_ok();
    let mut p = json!({"reboot": has(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending")
        || has(r"SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired")});
    // InstalledOn: «11/26/2026» (mes/día/año, sea cual sea el idioma)
    let date = |s: &str| {
        let mut it = s.split('/').map(|x| x.trim().parse::<u32>().ok());
        let (m, d, y) = (it.next()??, it.next()??, it.next()??);
        (y > 1990 && (1..=12).contains(&m) && (1..=31).contains(&d)).then(|| format!("{y:04}-{m:02}-{d:02}"))
    };
    let last = rows(r"ROOT\CIMV2", "SELECT HotFixID, InstalledOn FROM Win32_QuickFixEngineering")
        .unwrap_or_default()
        .iter()
        .filter_map(|r| Some((date(&text(r, "InstalledOn"))?, text(r, "HotFixID"))))
        .max();
    if let Some((d, kb)) = last {
        p["last"] = d.into();
        p["kb"] = kb.into();
    }
    p
}

/// Antivirus, BitLocker en el disco del sistema, firewall y la cuenta Administrador de serie. Lo que no se puede saber, no va.
fn security() -> Value {
    let mut s = json!({});
    if let Some(r) = rows(r"ROOT\Microsoft\Windows\Defender", "SELECT AntivirusEnabled, RealTimeProtectionEnabled, AntivirusSignatureAge FROM MSFT_MpComputerStatus").and_then(|v| v.into_iter().next()) {
        s["defender"] = json!(int(&r, "AntivirusEnabled") == Some(1) && int(&r, "RealTimeProtectionEnabled") == Some(1));
        if let Some(n) = int(&r, "AntivirusSignatureAge") {
            s["sigdays"] = n.into();
        }
    }
    if let Some(v) = rows(r"ROOT\SecurityCenter2", "SELECT displayName, productState FROM AntiVirusProduct") {
        // productState: el bit 0x1000 es «activado»
        let av: Vec<String> = v.iter().filter(|r| int(r, "productState").unwrap_or(0) & 0x1000 != 0).map(|r| text(r, "displayName")).filter(|n| !n.contains("Defender")).collect();
        s["av"] = json!(av);
    }
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let q = format!("SELECT ProtectionStatus FROM Win32_EncryptableVolume WHERE DriveLetter='{}'", drive.replace('\'', ""));
    if let Some(n) = rows(r"ROOT\CIMV2\Security\MicrosoftVolumeEncryption", &q).and_then(|v| v.into_iter().next()).and_then(|r| int(&r, "ProtectionStatus")) {
        s["bitlocker"] = n.into();
    }
    // Enabled: 0 no, 1 sí, 2 sin configurar (cuenta como activado, como en Get-NetFirewallProfile)
    if let Some(v) = rows(r"ROOT\StandardCimv2", "SELECT Name, Enabled FROM MSFT_NetFirewallProfile") {
        s["fwoff"] = json!(v.iter().filter(|r| int(r, "Enabled") == Some(0)).map(|r| text(r, "Name")).collect::<Vec<_>>());
    }
    if let Some(r) = rows(r"ROOT\CIMV2", "SELECT SID, Disabled FROM Win32_UserAccount WHERE LocalAccount=True").and_then(|v| v.into_iter().find(|r| text(r, "SID").ends_with("-500"))) {
        s["admin"] = json!(int(&r, "Disabled") == Some(0));
    }
    s
}

/// Rutas de usuario fuera del mensaje («C:\Users\ana\…» → «C:\Users\(usuario)\…») y los espacios seguidos en uno.
fn clean(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len());
    let mut rest = msg;
    while let Some(i) = rest.to_ascii_lowercase().find("\\users\\") {
        out.push_str(&rest[..i + 7]);
        out.push_str("(usuario)");
        rest = &rest[i + 7..];
        rest = &rest[rest.find(|c: char| c == '\\' || c.is_whitespace()).unwrap_or(rest.len())..];
    }
    out.push_str(rest);
    let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.chars().take(400).collect()
}

/// Errores y críticos de Sistema y Aplicación desde `from`: los 20 más recientes.
fn events(from: DateTime<Utc>) -> Vec<Value> {
    use windows::Win32::System::EventLog::*;
    use windows::core::{HSTRING, PCWSTR};
    struct H(EVT_HANDLE);
    impl Drop for H {
        fn drop(&mut self) {
            let _ = unsafe { EvtClose(self.0) };
        }
    }
    let wide = |p: PCWSTR| if p.is_null() { String::new() } else { unsafe { p.to_string() }.unwrap_or_default() };
    let t = from.format("%Y-%m-%dT%H:%M:%S%.3fZ");
    let sel = format!("*[System[(Level=1 or Level=2) and TimeCreated[@SystemTime&gt;='{t}']]]");
    let q = format!("<QueryList><Query Id='0'><Select Path='System'>{sel}</Select><Select Path='Application'>{sel}</Select></Query></QueryList>");
    let Ok(set) = (unsafe { EvtQuery(None, PCWSTR::null(), &HSTRING::from(q), EvtQueryChannelPath.0 | EvtQueryReverseDirection.0) }) else {
        return Vec::new();
    };
    let set = H(set);
    let Ok(ctx) = (unsafe { EvtCreateRenderContext(None, EvtRenderContextSystem.0) }) else {
        return Vec::new();
    };
    let ctx = H(ctx);
    // (hora, registro, canal, nivel, origen, id, el evento para sacar luego su mensaje)
    let mut found: Vec<(u64, u64, String, u8, String, u16, H)> = Vec::new();
    let mut buf: Vec<u64> = vec![0; 1024]; // alineado para EVT_VARIANT
    loop {
        let mut batch = [0isize; 64];
        let mut n = 0u32;
        if unsafe { EvtNext(set.0, &mut batch, 5000, 0, &mut n) }.is_err() || n == 0 {
            break;
        }
        for &e in &batch[..n as usize] {
            let e = H(EVT_HANDLE(e));
            let (mut used, mut count) = (0u32, 0u32);
            let size = (buf.len() * 8) as u32;
            if unsafe { EvtRender(Some(ctx.0), e.0, EvtRenderEventValues.0, size, Some(buf.as_mut_ptr().cast()), &mut used, &mut count) }.is_err() {
                buf.resize((used as usize).div_ceil(8) + 1, 0);
                if unsafe { EvtRender(Some(ctx.0), e.0, EvtRenderEventValues.0, (buf.len() * 8) as u32, Some(buf.as_mut_ptr().cast()), &mut used, &mut count) }.is_err() {
                    continue;
                }
            }
            let v = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<EVT_VARIANT>(), count as usize) };
            let get = |i: EVT_SYSTEM_PROPERTY_ID| v.get(i.0 as usize).filter(|x| x.Type != EvtVarTypeNull.0 as u32);
            let (Some(time), Some(rec)) = (get(EvtSystemTimeCreated), get(EvtSystemEventRecordId)) else { continue };
            let s = |i| get(i).map(|x| wide(unsafe { x.Anonymous.StringVal })).unwrap_or_default();
            found.push((
                unsafe { time.Anonymous.FileTimeVal },
                unsafe { rec.Anonymous.UInt64Val },
                s(EvtSystemChannel),
                get(EvtSystemLevel).map(|x| unsafe { x.Anonymous.ByteVal }).unwrap_or(0),
                s(EvtSystemProviderName),
                get(EvtSystemEventID).map(|x| unsafe { x.Anonymous.UInt16Val }).unwrap_or(0),
                e,
            ));
        }
        if found.len() > 2000 {
            break; // shortcut: con miles de errores desde la última vez, basta con una muestra; los 20 más nuevos entre ellos
        }
    }
    found.sort_by_key(|e| std::cmp::Reverse(e.0));
    found.truncate(20);
    let mut publishers: HashMap<String, Option<H>> = HashMap::new();
    found
        .into_iter()
        .map(|(ft, rec, log, level, source, code, e)| {
            let p = publishers.entry(source.clone()).or_insert_with(|| unsafe { EvtOpenPublisherMetadata(None, &HSTRING::from(&source), PCWSTR::null(), 0, 0) }.ok().map(H));
            let mut used = 0u32;
            let mut msg = vec![0u16; 2048];
            let pm = p.as_ref().map(|h| h.0);
            let mut ok = unsafe { EvtFormatMessage(pm, Some(e.0), 0, None, EvtFormatMessageEvent.0, Some(&mut msg), &mut used) }.is_ok();
            if !ok && used as usize > msg.len() {
                msg.resize(used as usize, 0);
                ok = unsafe { EvtFormatMessage(pm, Some(e.0), 0, None, EvtFormatMessageEvent.0, Some(&mut msg), &mut used) }.is_ok();
            }
            let text = if ok { String::from_utf16_lossy(&msg[..msg.iter().position(|&c| c == 0).unwrap_or(msg.len())]) } else { String::new() };
            let secs = (ft / 10_000_000) as i64 - 11_644_473_600; // FILETIME: desde 1601, en décimas de microsegundo
            let time = Utc.timestamp_opt(secs, 0).single().map(|d| d.format(UTC_S).to_string()).unwrap_or_default();
            json!({"rec": rec, "log": log, "time": time, "level": level, "source": source, "code": code, "msg": clean(&text)})
        })
        .collect()
}

/// Actualizaciones de Windows por instalar, preguntando a Windows Update (tarda minutos).
pub fn pending_updates() -> Option<i64> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    use windows::Win32::System::UpdateAgent::{IUpdateSession, UpdateSession};
    use windows::core::BSTR;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let s: IUpdateSession = CoCreateInstance(&UpdateSession, None, CLSCTX_INPROC_SERVER).ok()?;
        let r = s.CreateUpdateSearcher().ok()?.Search(&BSTR::from("IsInstalled=0 and IsHidden=0 and Type='Software'")).ok()?;
        r.Updates().ok()?.Count().ok().map(i64::from)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn limpia_mensajes() {
        assert_eq!(super::clean("Falta C:\\Users\\Ana López\\x.dll"), "Falta C:\\Users\\(usuario) López\\x.dll");
        assert_eq!(super::clean("en c:\\users\\pepe\\app\t\n  ok"), "en c:\\users\\(usuario)\\app ok");
        assert_eq!(super::clean(&"a".repeat(500)).len(), 400);
    }

    #[test]
    fn since_antiguo_y_nuevo() {
        assert_eq!(super::parse_since("2026-11-30T20:00:00Z").unwrap().to_rfc3339(), "2026-11-30T20:00:00+00:00");
        assert!(super::parse_since("2026-11-30T21:00:00").is_some()); // el del Kitty de PowerShell, en hora local
        assert!(super::parse_since("basura").is_none());
    }

    #[test]
    fn lo_lento_sin_powershell() {
        let t = std::time::Instant::now();
        let v = super::slow(None);
        eprintln!("{} en {:?}", v, t.elapsed());
        assert!(v["osver"].as_str().unwrap().contains("Windows"));
        assert!(v["now"].as_str().unwrap().ends_with('Z'));
        assert!(v["patch"]["reboot"].is_boolean());
        assert!(v["events"].as_array().unwrap().iter().all(|e| e["time"].as_str().unwrap().ends_with('Z') && e["rec"].as_u64().is_some()));
    }
}
