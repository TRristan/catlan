//! Kitty: el gato de catlan en cada PC. `kitty servicio` (servicio de Windows, como SYSTEM) cuenta a catlan cada 15 s cómo
//! está el equipo; sin argumentos, vive en la bandeja y abre una ventana para avisar a IT y ver el estado del PC.
#![cfg_attr(windows, windows_subsystem = "windows")] // la ventana, sin consola detrás

#[cfg(windows)]
mod app;
mod apps;
mod conf;
mod facts;
#[cfg(windows)]
mod install;
mod net;
#[cfg(windows)]
mod remote;
mod scripts;
#[cfg(windows)]
mod svc;
mod update;
#[cfg(windows)]
mod win;

/// Un envío, con lo lento recién sacado o reaprovechado, y su resultado anotado para el instalador.
fn send(ps: &serde_json::Value, fresh: bool) -> bool {
    let r = net::send(ps, fresh);
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0).to_string();
    let (state, error) = match &r {
        Ok(s) => (s.as_str(), ""),
        Err(e) => ("error", e.as_str()),
    };
    conf::set("state", state);
    conf::set("error", error);
    conf::set("when", &when);
    r.is_ok()
}

/// El servicio: envía cada 15 s; lo lento (sistema, eventos, parches, seguridad) se recoge aparte cada 5 minutos y va en
/// el envío siguiente, así nunca frena los envíos (catlan da el PC por perdido si pasan 45 s sin noticias).
/// `stop(espera)`: espera como mucho eso y dice si hay que parar. Devuelve true si sale porque se ha actualizado.
fn service_loop(stop: &dyn Fn(std::time::Duration) -> bool) -> bool {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    apps::start();
    facts::pending_start();
    // (lo último recogido, si aún no ha llegado a catlan)
    let slow = Arc::new(Mutex::new((facts::slow(conf::get("since").as_deref()), true)));
    let s = slow.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(net::SLOW_EVERY);
            let v = facts::slow(conf::get("since").as_deref());
            *s.lock().unwrap_or_else(|e| e.into_inner()) = (v, true);
        }
    });
    let mut checked = Instant::now();
    loop {
        let t0 = Instant::now();
        let (ps, fresh) = slow.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if send(&ps, fresh) && fresh {
            let mut g = slow.lock().unwrap_or_else(|e| e.into_inner());
            if g.0.get("now") == ps.get("now") {
                g.1 = false; // sus eventos ya están en catlan
            }
        }
        // cada 5 minutos, ¿hay un Kitty nuevo en catlan? Si se instala, sale y Windows arranca el nuevo
        if checked.elapsed() >= net::SLOW_EVERY {
            checked = Instant::now();
            if conf::Conf::load().is_ok_and(|c| update::check(&c.url).unwrap_or(false)) {
                return true;
            }
        }
        if stop(net::EVERY.saturating_sub(t0.elapsed()).max(Duration::from_secs(5))) {
            return false;
        }
    }
}

/// Sin consola propia (es una app de ventana): lo que se escribe va a la consola desde la que lo han lanzado, si la hay.
#[cfg(windows)]
fn attach_console() {
    unsafe { windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS) };
}

/// El resultado de instalar o desinstalar: a la consola y, si falla, también a instalar.log y con código 1.
#[cfg(windows)]
fn finish(r: Result<String, String>, log: &std::path::Path) {
    match r {
        Ok(m) => println!("{m}"),
        Err(e) => {
            eprintln!("Kitty: {e}");
            let _ = std::fs::create_dir_all(conf::dir());
            let _ = std::fs::write(log, &e); // la ventana que lo ha pedido lo lee de aquí
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = args.first().cloned().unwrap_or_default();
    match arg.as_str() {
        // un envío y fuera (para probar a mano)
        "enviar" => std::process::exit(if send(&facts::slow(conf::get("since").as_deref()), true) { 0 } else { 1 }),
        "servicio" => {
            #[cfg(windows)]
            if svc::dispatch() || svc::migrate() {
                return; // como servicio de Windows, o era la tarea programada de antes y ya ha pasado el relevo al servicio
            }
            service_loop(&|wait| {
                std::thread::sleep(wait);
                false
            });
        }
        #[cfg(windows)]
        "instalar" => {
            attach_console();
            let log = conf::dir().join("instalar.log");
            let _ = std::fs::remove_file(&log);
            let r = match args.get(1) {
                Some(url) => install::install(url, args.get(2).map(String::as_str).filter(|p| !p.is_empty())),
                None => Err("Uso: kitty instalar https://catlan:8080 [huella]".into()),
            };
            finish(r, &log);
        }
        #[cfg(windows)]
        "desinstalar" => {
            attach_console();
            finish(install::uninstall(), &conf::dir().join("instalar.log"));
        }
        #[cfg(windows)]
        // --actualizada: la reabre la Kitty anterior tras actualizarse (oculta, esperando a que la otra suelte la bandeja)
        "" | "--oculto" | "--actualizada" => app::run(!arg.is_empty(), arg == "--actualizada"),
        _ => {
            #[cfg(windows)]
            attach_console();
            eprintln!("Uso: kitty [instalar https://catlan:8080 [huella] | desinstalar | servicio | enviar | --oculto]");
            std::process::exit(2);
        }
    }
}
