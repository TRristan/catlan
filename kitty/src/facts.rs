//! Lo que Kitty cuenta de su equipo: lo justo para ver fallos. Nada de usuarios, procesos ni archivos; los programas
//! instalados, solo si la política de catlan lo pide.
use serde_json::{Value, json};
use std::time::Duration;
use sysinfo::{Disks, Networks, System};

/// Discos locales: «C:» en Windows (así las gráficas de catlan siguen igual).
fn disks() -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    Disks::new_with_refreshed_list()
        .iter()
        .filter(|d| !d.is_removable() && d.total_space() > 0)
        .filter_map(|d| {
            let m = d.mount_point().to_string_lossy().to_string();
            let name = if cfg!(windows) { m.trim_end_matches('\\').to_string() } else { m };
            seen.insert(name.clone()).then(|| json!({"name": name, "total": d.total_space(), "free": d.available_space()}))
        })
        .collect()
}

fn ips() -> Vec<String> {
    let mut out: Vec<String> = Networks::new_with_refreshed_list()
        .values()
        .flat_map(|n| n.ip_networks().iter().map(|i| i.addr))
        .filter(|a| !a.is_loopback() && !a.is_unspecified() && !matches!(a, std::net::IpAddr::V6(v) if (v.segments()[0] & 0xffc0) == 0xfe80))
        .map(|a| a.to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// MAC de las tarjetas con IP, para encender el PC desde catlan (Wake-on-LAN).
fn macs() -> Vec<String> {
    let mut out: Vec<String> = Networks::new_with_refreshed_list()
        .values()
        .filter(|n| n.ip_networks().iter().any(|i| !i.addr.is_loopback()))
        .map(|n| n.mac_address().to_string())
        .filter(|m| m != "00:00:00:00:00:00")
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Actualizaciones de Windows pendientes (None: aún no se ha mirado). Las busca `pending_start` cada 6 horas.
static PENDING: std::sync::Mutex<Option<i64>> = std::sync::Mutex::new(None);

/// El hilo que pregunta a Windows Update cuántas faltan (tarda minutos: no puede frenar los envíos).
pub fn pending_start() {
    if !cfg!(windows) {
        return;
    }
    std::thread::spawn(|| {
        loop {
            #[cfg(windows)]
            if let Some(n) = crate::win::pending_updates() {
                *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(n);
            }
            std::thread::sleep(Duration::from_secs(6 * 3600));
        }
    });
}

pub fn name() -> String {
    std::env::var("COMPUTERNAME").ok().filter(|n| !n.is_empty()).or_else(System::host_name).unwrap_or_else(|| "equipo".into())
}

/// Para la ventana: carga, memoria y discos de ahora mismo (cada 2 s).
pub fn stats(sys: &mut System) -> Value {
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    json!({"name": name(), "os": System::long_os_version().unwrap_or_default(), "uptime": System::uptime(),
           "cpu": sys.global_cpu_usage().round(), "mem_total": sys.total_memory(), "mem_used": sys.total_memory().saturating_sub(sys.available_memory()),
           "disks": disks(), "ips": ips()})
}

/// Programas instalados, como en «Aplicaciones instaladas»: el registro de desinstalación de la máquina (64 y 32 bits)
/// y el de cada usuario con sesión cargada (los que se instalan sin administrador). Sin componentes del sistema ni parches.
/// shortcut: los portables (AnyDesk sin instalar) y las apps de la Tienda no salen; leer Prefetch o Appx si hace falta.
#[cfg(windows)]
pub fn software() -> Vec<Value> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_USERS};
    const U: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    let mut roots: Vec<(RegKey, String)> =
        vec![(RegKey::predef(HKEY_LOCAL_MACHINE), U.into()), (RegKey::predef(HKEY_LOCAL_MACHINE), r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall".into())];
    let users: Vec<String> = RegKey::predef(HKEY_USERS).enum_keys().flatten().filter(|s| !s.ends_with("_Classes")).collect();
    roots.extend(users.into_iter().map(|s| (RegKey::predef(HKEY_USERS), format!(r"{s}\{U}"))));
    let mut out: Vec<(String, String, String)> = Vec::new();
    for (root, path) in roots {
        let Ok(k) = root.open_subkey(&path) else { continue };
        for sub in k.enum_keys().flatten() {
            let Ok(e) = k.open_subkey(&sub) else { continue };
            let s = |n: &str| e.get_value::<String, _>(n).unwrap_or_default().trim().to_string();
            if e.get_value::<u32, _>("SystemComponent").unwrap_or(0) == 1 || !s("ParentKeyName").is_empty() || s("DisplayName").is_empty() {
                continue;
            }
            out.push((s("DisplayName"), s("DisplayVersion"), s("Publisher")));
        }
    }
    out.sort();
    out.dedup();
    out.into_iter().map(|(n, v, p)| json!({"name": n, "version": v, "publisher": p})).collect()
}

#[cfg(not(windows))]
pub fn software() -> Vec<Value> {
    Vec::new()
}

pub fn b64(b: &[u8]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

/// Lo lento (unos segundos): sistema, modelo, nº de serie, eventos desde `since`, parches y seguridad. {} fuera de Windows.
pub fn slow(since: Option<&str>) -> Value {
    #[cfg(windows)]
    return crate::win::slow(since);
    #[cfg(not(windows))]
    {
        let _ = since;
        json!({})
    }
}

/// Todo lo que va a catlan: (facts, nº de serie, eventos, la hora de `ps` para el próximo `since`).
/// `ps` es lo de `slow`; si no es `fresh` (reaprovechado de un envío anterior), sin eventos ni hora.
pub fn collect(ps: &Value, fresh: bool) -> (Value, String, Value, Option<String>) {
    let mut sys = System::new();
    sys.refresh_cpu_usage();
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL.max(Duration::from_millis(500)));
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    let s = |k: &str| ps.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let osver = Some(s("osver")).filter(|o| !o.is_empty()).or_else(System::long_os_version).unwrap_or_default();
    let cpus = sys.cpus();
    let facts = json!({
        "osver": osver, "model": s("model"), "cpu": cpus.first().map(|c| c.brand().trim().to_string()).unwrap_or_default(), "cores": cpus.len(),
        "load": (sys.global_cpu_usage() as f64 * 10.0).round() / 10.0, "mem_total": sys.total_memory(), "mem_free": sys.available_memory(),
        "uptime": System::uptime(), "serial": s("serial"), "disks": disks(), "ips": ips(), "macs": macs(),
        "patch": ps.get("patch").cloned().map(|mut p| { p["pending"] = json!(*PENDING.lock().unwrap_or_else(|e| e.into_inner())); p }), "sec": ps.get("sec"),
    });
    if !fresh {
        return (facts, s("serial"), json!([]), None); // catlan guarda los eventos que ya tenía
    }
    let events = ps.get("events").cloned().unwrap_or(json!([]));
    (facts, s("serial"), events, Some(s("now")).filter(|n| !n.is_empty()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_como_powershell() {
        assert_eq!(super::b64(b"Ma"), "TWE=");
        assert_eq!(super::b64(b"Man"), "TWFu");
        assert_eq!(super::b64(b"M"), "TQ==");
    }

    #[test]
    fn programas_instalados() {
        let l = super::software();
        assert!(l.iter().all(|p| !p["name"].as_str().unwrap().is_empty()) && l.windows(2).all(|w| w[0] != w[1]));
        if cfg!(windows) {
            assert!(!l.is_empty(), "un Windows sin ningún programa en el registro de desinstalación");
        }
    }
}
