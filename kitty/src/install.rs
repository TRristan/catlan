//! `kitty instalar https://catlan:8080 [huella]`: instala Kitty en este PC, como administrador y sin PowerShell. Sirve
//! a mano, desde la ventana («Conectar este PC») y para repartirlo con GPO o un RMM. Deja:
//!  - kitty.exe en Archivos de programa\Kitty;
//!  - la clave del equipo en HKLM\SOFTWARE\Kitty, solo para SYSTEM y administradores (la de antes, si ya estaba);
//!  - %ProgramData%\Kitty\kitty.json con lo que necesita la ventana (dirección, id y huella de catlan, clave de incidencias);
//!  - el servicio «Kitty» y el gato en la bandeja de cada usuario al iniciar sesión.
//!
//! Con la huella (la da catlan en Inventario → Añadir con Kitty) solo habla con ese catlan; sin ella, se fía del que
//! conteste la primera vez, como SSH.
use crate::{conf, net};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

fn random_key() -> Result<String, String> {
    let mut b = [0u8; 32];
    getrandom::getrandom(&mut b).map_err(|e| format!("sin números aleatorios: {e}"))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

fn is_admin() -> bool {
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

/// HKLM\SOFTWARE\Kitty: solo SYSTEM y administradores (quien tenga la clave se hace pasar por este PC).
fn lock_down(k: &winreg::RegKey) -> Result<(), String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
    use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};
    use windows_sys::Win32::System::Registry::RegSetKeySecurity;
    let sddl: Vec<u16> = "O:BAG:SYD:PAI(A;CI;KA;;;SY)(A;CI;KA;;;BA)".encode_utf16().chain([0]).collect();
    let mut sd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), SDDL_REVISION_1, &mut sd, std::ptr::null_mut()) == 0 {
            return Err("no he podido preparar los permisos de la clave".into());
        }
        let r = RegSetKeySecurity(k.raw_handle() as _, OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION, sd);
        LocalFree(sd as _);
        if r != 0 { Err(format!("no he podido restringir HKLM\\SOFTWARE\\Kitty (error {r})")) } else { Ok(()) }
    }
}

/// Las demás Kitty abiertas (la ventana de cada usuario, una copia de pruebas), fuera: si no, se quedan con la bandeja.
fn close_others() {
    let me = std::process::id();
    let sys = sysinfo::System::new_with_specifics(sysinfo::RefreshKind::nothing().with_processes(sysinfo::ProcessRefreshKind::nothing()));
    for (pid, p) in sys.processes() {
        if pid.as_u32() != me && p.name().eq_ignore_ascii_case("kitty.exe") {
            p.kill();
        }
    }
}

/// Instala o reinstala. Devuelve el mensaje final para quien lo lanzó.
pub fn install(url: &str, want_pin: Option<&str>) -> Result<String, String> {
    if !is_admin() {
        return Err("Hace falta ser administrador: abre la consola como administrador y repite el comando.".into());
    }
    let url = net::normalize(url).ok_or("Dirección de catlan no válida: algo como https://catlan:8080")?;
    let (catlan, pin) = net::probe(&url).ok_or_else(|| format!("No encuentro catlan en {url} (¿encendido, con https y en esta red?)."))?;
    if let Some(w) = want_pin
        && !w.eq_ignore_ascii_case(&pin)
    {
        return Err(format!("El certificado de {url} no es el de la huella del comando: no instalo (¿alguien en medio?)."));
    }

    // el programa, en su sitio; si ya estaba (en marcha), se aparta y se sustituye
    let dir = PathBuf::from(std::env::var("ProgramFiles").map_err(|_| "sin %ProgramFiles%")?).join("Kitty");
    std::fs::create_dir_all(&dir).map_err(|e| format!("no he podido crear {}: {e}", dir.display()))?;
    let exe = dir.join("kitty.exe");
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    crate::svc::stop();
    close_others();
    if !me.to_string_lossy().eq_ignore_ascii_case(&exe.to_string_lossy()) {
        let new = exe.with_extension("exe.nuevo");
        std::fs::copy(&me, &new).map_err(|e| format!("no he podido copiar kitty.exe: {e}"))?;
        let old = exe.with_extension("exe.viejo");
        let _ = std::fs::remove_file(&old);
        if exe.exists() {
            std::fs::rename(&exe, &old).map_err(|e| format!("no he podido apartar el kitty.exe anterior: {e}"))?;
        }
        std::fs::rename(&new, &exe).map_err(|e| format!("no he podido poner kitty.exe en {}: {e}", dir.display()))?;
    }

    // la clave del equipo (la de antes si ya estaba: así conserva su ficha en catlan)
    use winreg::RegKey;
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_ALL_ACCESS};
    let hk = RegKey::predef(HKEY_LOCAL_MACHINE);
    let (k, _) = hk.create_subkey_with_flags(r"SOFTWARE\Kitty", KEY_ALL_ACCESS).map_err(|e| format!("no he podido crear HKLM\\SOFTWARE\\Kitty: {e}"))?;
    let key = match k.get_value::<String, _>("key") {
        Ok(k) if k.len() >= 32 => k,
        _ => {
            let n = random_key()?;
            k.set_value("key", &n).map_err(|e| e.to_string())?;
            n
        }
    };
    let warn = lock_down(&k).err();
    let _ = k.delete_value("when"); // para esperar al primer envío de esta instalación

    // lo que necesita la ventana: la clave de incidencias, la de antes si ya estaba
    let pub_dir = conf::dir();
    std::fs::create_dir_all(&pub_dir).map_err(|e| e.to_string())?;
    let cfg = pub_dir.join("kitty.json");
    let ukey = std::fs::read(&cfg).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["ukey"].as_str().map(String::from)).filter(|u| u.len() >= 32);
    let ukey = match ukey {
        Some(u) => u,
        None => random_key()?,
    };
    std::fs::write(&cfg, json!({"url": url, "catlan": catlan, "ukey": ukey, "pin": pin}).to_string()).map_err(|e| format!("no he podido escribir {}: {e}", cfg.display()))?;

    // el gato en la bandeja de cada usuario, al iniciar sesión
    let run = hk.open_subkey_with_flags(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run", KEY_ALL_ACCESS).map_err(|e| e.to_string())?;
    run.set_value("Kitty", &format!("\"{}\" --oculto", exe.display())).map_err(|e| e.to_string())?;

    crate::svc::remove_old_task();
    crate::svc::install(&exe)?;
    // la ventana, ya, como el usuario y no como administrador (explorer la abre en su nombre); sin nadie conectado, nada
    let _ = std::process::Command::new("explorer.exe").arg(&exe).spawn();

    // el primer envío dice si catlan ya lo conoce o tiene que aceptarlo
    let code = {
        use sha2::Digest;
        let h = sha2::Sha256::digest(key.as_bytes());
        format!("{:02X}{:02X}-{:02X}{:02X}", h[0], h[1], h[2], h[3])
    };
    let mut msg = format!("Kitty instalado en {} (código {code}).", crate::facts::name());
    for _ in 0..30 {
        if k.get_value::<String, _>("when").is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    match k.get_value::<String, _>("state").unwrap_or_default().as_str() {
        "pendiente" => msg += &format!(" Acéptalo en catlan: PCs (Kitty) → Kitty pide entrar (código {code})."),
        "error" => msg += &format!(" Primer envío con error: {}", k.get_value::<String, _>("error").unwrap_or_default()),
        "" => msg += " Aún no ha llegado el primer envío.",
        s => msg += &format!(" Primer envío: {s}."),
    }
    if let Some(w) = warn {
        msg += &format!(" Aviso: {w}; los usuarios locales podrán leer su clave.");
    }
    Ok(msg)
}

/// `kitty desinstalar`: el servicio, la tarea de antes, el gato al iniciar sesión, la clave y los archivos, fuera.
/// En catlan la ficha se queda (con su historial) hasta que IT la olvide.
pub fn uninstall() -> Result<String, String> {
    if !is_admin() {
        return Err("Hace falta ser administrador: abre la consola como administrador y repite el comando.".into());
    }
    crate::svc::remove()?;
    crate::svc::remove_old_task();
    close_others();
    use winreg::RegKey;
    use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_ALL_ACCESS};
    let hk = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(run) = hk.open_subkey_with_flags(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run", KEY_ALL_ACCESS) {
        let _ = run.delete_value("Kitty");
    }
    let _ = hk.delete_subkey_all(r"SOFTWARE\Kitty");
    let _ = std::fs::remove_dir_all(conf::dir());
    let dir = PathBuf::from(std::env::var("ProgramFiles").map_err(|_| "sin %ProgramFiles%")?).join("Kitty");
    if std::fs::remove_dir_all(&dir).is_err() {
        // este mismo kitty.exe está dentro y no se puede borrar en marcha: Windows lo quita al reiniciar
        use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW};
        let w = |p: &std::path::Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
        use std::os::windows::ffi::OsStrExt;
        for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            unsafe { MoveFileExW(w(&f.path()).as_ptr(), std::ptr::null(), MOVEFILE_DELAY_UNTIL_REBOOT) };
        }
        unsafe { MoveFileExW(w(&dir).as_ptr(), std::ptr::null(), MOVEFILE_DELAY_UNTIL_REBOOT) };
        return Ok(format!("Kitty desinstalado. {} se borra al reiniciar el PC.", dir.display()));
    }
    Ok("Kitty desinstalado.".into())
}
