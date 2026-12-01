//! La ventana de Kitty: un icono en la bandeja y una página (ui.html, con el diseño de catlan) en un WebView2.
use crate::{conf, facts, net, remote};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowBuilderExtWindows;
use tao::window::WindowBuilder;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

const UI: &str = include_str!("ui.html");

enum Ev {
    Ipc(String),
    Js(String),
    Tray(TrayIconEvent),
    Menu(MenuEvent),
    /// IT pide conectarse: {id, who}
    Ask(Value),
    /// Control remoto en marcha (con quién) o terminado (por qué)
    Remote(Result<String, String>),
    /// Un administrador de catlan ha dado permiso para cerrar Kitty
    Quit,
    /// Hay algo que el usuario tiene que ver: un aviso de IT o una respuesta en una incidencia
    Show,
}

/// El logo de Kitty en naranja (docs/logo/kitty/kit/kitty-symbol-small.svg): n x n píxeles RGBA, con suavizado.
fn icon(n: u32) -> Vec<u8> {
    let inside = |x: f32, y: f32| -> bool {
        let (x, y) = (x * 256.0, y * 256.0); // la misma rejilla de 256 que el SVG
        // la cabeza de catlan (orejas a 45°, mandíbula de radio 56) metida t unidades hacia dentro
        let head = |t: f32| {
            let e = t * std::f32::consts::SQRT_2;
            let top = (88.0 + t).min(x - 8.0 + e).min(248.0 - x + e);
            let jaw = |cx: f32| (x - cx).powi(2) + (y - 164.0).powi(2) <= (56.0 - t).powi(2);
            let bottom = y <= 164.0
                || if x < 96.0 {
                    jaw(96.0)
                } else if x > 160.0 {
                    jaw(160.0)
                } else {
                    y <= 220.0 - t
                };
            (40.0 + t..=216.0 - t).contains(&x) && y >= top && bottom
        };
        let eye = |cx: f32| (x - cx).powi(2) + (y - 154.0).powi(2) <= 18f32.powi(2);
        (head(0.0) && !head(30.0)) || eye(102.0) || eye(154.0)
    };
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for py in 0..n {
        for px in 0..n {
            let mut hits = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    if inside((px as f32 + (sx as f32 + 0.5) / 4.0) / n as f32, (py as f32 + (sy as f32 + 0.5) / 4.0) / n as f32) {
                        hits += 1;
                    }
                }
            }
            out.extend([0xe8, 0x77, 0x2e, (hits * 255 / 16) as u8]);
        }
    }
    out
}

/// Una sola Kitty por usuario: la segunda se cierra (el candado es un archivo abierto sin compartir).
fn single_instance() -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    let d = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into())).join("Kitty");
    let _ = std::fs::create_dir_all(&d);
    std::fs::OpenOptions::new().write(true).create(true).truncate(true).share_mode(0).open(d.join("kitty.lock")).ok()
}

/// Sin consola: por qué no ha arrancado, a %LOCALAPPDATA%\Kitty\kitty.log.
fn fail(why: &str) {
    let d = std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("Kitty");
    let _ = std::fs::write(d.join("kitty.log"), format!("{why}
"));
}

fn js_call(f: &str, v: &Value) -> String {
    format!("window.kitty && kitty.{f}({v})")
}

/// En otro hilo, para no congelar la ventana; el resultado vuelve como una llamada a la página.
fn ask(proxy: &EventLoopProxy<Ev>, f: &'static str, url: String, body: Value) {
    let p = proxy.clone();
    std::thread::spawn(move || {
        let (status, body) = net::post(&url, &body);
        let _ = p.send_event(Ev::Js(js_call(f, &json!({"status": status, "body": body}))));
    });
}

/// Instala Kitty en este PC con el instalador de ese catlan, como administrador (Windows pide permiso). Mismo instalador
/// que el comando de catlan: deja la clave, el servicio que envía el estado cada minuto y el gato al iniciar sesión, y abre la Kitty
/// instalada (cerrando esta). En catlan aparece en «Kitty pide entrar» hasta que IT lo acepta.
fn install(url: &str, pin: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows_sys::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let log = conf::dir().join("instalar.log");
    let _ = std::fs::remove_file(&log);
    // url ya validada (sin comillas ni espacios). PowerShell va oculto: el fallo, a un archivo que esta ventana pueda leer.
    // Por https y, si catlan es autofirmado, solo con el certificado que ha enseñado al buscarlo (pin: hex, sin comillas)
    if !pin.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("La huella del certificado de catlan no es válida.".into());
    }
    // en C#: un scriptblock de PowerShell 5 se ejecuta en un hilo sin runspace y falla con «Error inesperado de envío»
    let check = if pin.is_empty() {
        String::new()
    } else {
        format!(
            "Add-Type 'public static class KittyPin {{ public static void Set(string p) {{ System.Net.ServicePointManager.ServerCertificateValidationCallback = (s, c, h, e) => System.BitConverter.ToString(System.Security.Cryptography.SHA256.Create().ComputeHash(c.GetRawCertData())).Replace(\"-\", \"\") == p; }} }}'; [KittyPin]::Set('{pin}'); "
        )
    };
    let script = format!(
        "try {{ [Net.ServicePointManager]::SecurityProtocol = 'Tls12'; {check}irm '{url}/kitty.ps1' | iex }} catch {{ $d = Join-Path $env:ProgramData 'Kitty'; \
         New-Item -ItemType Directory -Force $d | Out-Null; $_.ToString() | Out-File -Encoding utf8 (Join-Path $d 'instalar.log'); exit 1 }}"
    );
    // codificado: las comillas dobles del C# no sobreviven a -Command "..."
    let utf16: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let args = format!("-NoProfile -ExecutionPolicy Bypass -EncodedCommand {}", crate::facts::b64(&utf16));
    let (verb, file, params) = (w("runas"), w("powershell.exe"), w(&args));
    let mut i: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    i.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    i.fMask = SEE_MASK_NOCLOSEPROCESS;
    i.lpVerb = verb.as_ptr();
    i.lpFile = file.as_ptr();
    i.lpParameters = params.as_ptr();
    i.nShow = 0; // SW_HIDE
    if unsafe { ShellExecuteExW(&mut i) } == 0 || i.hProcess.is_null() {
        return Err("Hace falta el permiso de administrador para instalar Kitty.".into());
    }
    let mut code = 1u32;
    unsafe {
        WaitForSingleObject(i.hProcess, INFINITE);
        GetExitCodeProcess(i.hProcess, &mut code);
        CloseHandle(i.hProcess);
    }
    if code == 0 {
        return Ok(());
    }
    let why = std::fs::read_to_string(&log).unwrap_or_default();
    let why = why.trim_start_matches('\u{feff}').trim();
    Err(if why.is_empty() { format!("La instalación ha fallado (código {code}).") } else { why.to_string() })
}

pub fn run(start_hidden: bool, updated: bool) {
    // recién actualizada: la anterior tarda un momento en cerrarse y soltar el candado
    let tries = if updated { 50 } else { 1 };
    let lock = (0..tries).find_map(|i| {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(200));
        }
        single_instance()
    });
    let Some(_lock) = lock else { return };
    // instalado en claro (catlan antiguo): no recibe actualizaciones ni llega a un catlan que ya solo habla https.
    // Se trata como sin instalar, para que el usuario lo vuelva a conectar desde la ventana
    let conf = conf::Conf::load().and_then(|c| {
        if c.url.starts_with("https://") { Ok(c) } else { Err(format!("Este Kitty se instaló sin cifrar ({}) y ya no se actualiza: vuelve a conectarlo.", c.url)) }
    });
    let http = conf.as_ref().is_err_and(|e| e.contains("sin cifrar"));
    let el = EventLoopBuilder::<Ev>::with_user_event().build();
    let proxy = el.create_proxy();
    let win_icon = tao::window::Icon::from_rgba(icon(64), 64, 64).ok();
    let window = match WindowBuilder::new()
        .with_title("Kitty")
        .with_inner_size(LogicalSize::new(420.0, 660.0))
        .with_min_inner_size(LogicalSize::new(360.0, 520.0))
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_visible(false) // se enseña cuando la página está lista: sin destello en blanco
        .with_window_icon(win_icon)
        .build(&el)
    {
        Ok(w) => w,
        Err(e) => return fail(&format!("no se ha podido crear la ventana: {e}")),
    };
    let p = proxy.clone();
    // los datos de WebView2, en la carpeta de cada usuario: junto al .exe (Program Files) no puede escribir y la ventana no abre
    let data = std::env::var_os("LOCALAPPDATA").map(|d| std::path::PathBuf::from(d).join("Kitty")).unwrap_or_else(|| std::env::temp_dir().join("Kitty"));
    let mut ctx = wry::WebContext::new(Some(data));
    let webview = match wry::WebViewBuilder::new_with_web_context(&mut ctx)
        .with_html(UI)
        .with_ipc_handler(move |r: wry::http::Request<String>| {
            let _ = p.send_event(Ev::Ipc(r.into_body()));
        })
        .build(&window)
    {
        Ok(w) => w,
        Err(e) => return fail(&format!("no se ha podido abrir WebView2: {e}")),
    };

    let menu = Menu::new();
    let open = MenuItem::new("Avisar a IT…", true, None);
    let quit = MenuItem::new("Salir de Kitty", true, None);
    let _ = menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit]);
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip(format!("Kitty · {}", facts::name()))
        .with_icon(tray_icon::Icon::from_rgba(icon(32), 32, 32).expect("icono"))
        .build();
    let p = proxy.clone();
    TrayIconEvent::set_event_handler(Some(move |e| {
        let _ = p.send_event(Ev::Tray(e));
    }));
    let p = proxy.clone();
    MenuEvent::set_event_handler(Some(move |e| {
        let _ = p.send_event(Ev::Menu(e));
    }));

    // cómo va el equipo, cada 2 s
    let p = proxy.clone();
    std::thread::spawn(move || {
        let mut sys = sysinfo::System::new();
        loop {
            if p.send_event(Ev::Js(js_call("stats", &facts::stats(&mut sys)))).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    });

    // ¿quiere IT conectarse? Cada 3 s, una pregunta corta (sin dejar conexiones abiertas en catlan); de paso, el latido
    // que dice a la ventana si llega a catlan. En claro catlan lo rechaza (403) y la ventana parpadearía entre «Conectado»
    // (Mis avisos sí pasa) y «Sin conexión»: sin https no hay control remoto, y el estado lo da Mis avisos
    if let Ok(c) = &conf
        && c.url.starts_with("https://")
    {
        let (url, ukey, p) = (c.url.clone(), c.ukey.clone(), proxy.clone());
        std::thread::spawn(move || {
            loop {
                let (code, r) = net::post(&format!("{url}/api/agent/remote"), &json!({"ukey": ukey}));
                if p.send_event(Ev::Js(js_call("conn", &json!({"status": code, "body": r})))).is_err() {
                    break;
                }
                if r.get("id").is_some() && p.send_event(Ev::Ask(r)).is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_secs(if code == 200 { 3 } else { 5 }));
            }
        });
    }

    // Avisos de IT y respuestas en «Mis avisos», también con la ventana escondida: cada minuto. Lo nuevo la abre.
    if let Ok(c) = &conf {
        let (url, ukey, p) = (c.url.clone(), c.ukey.clone(), proxy.clone());
        std::thread::spawn(move || {
            let (mut seen_notices, mut seen_it): (std::collections::HashSet<i64>, Option<i64>) = (Default::default(), None);
            loop {
                let (code, r) = net::post(&format!("{url}/api/agent/mine"), &json!({"ukey": ukey}));
                if code == 200 {
                    let ids = |k: &str, f: &str| -> Vec<i64> { r[k].as_array().map(|a| a.iter().filter_map(|x| x[f].as_i64()).collect()).unwrap_or_default() };
                    // las respuestas de antes de abrir Kitty no la abren: solo las que llegan después
                    let last_it = ids("incidents", "last_it").into_iter().max();
                    let new_reply = seen_it.is_some_and(|s| last_it.is_some_and(|l| l > s));
                    seen_it = Some(last_it.unwrap_or(0).max(seen_it.unwrap_or(0)));
                    let new_notice = ids("notices", "id").into_iter().any(|i| seen_notices.insert(i));
                    if p.send_event(Ev::Js(js_call("mine", &json!({"status": code, "body": r})))).is_err() {
                        break;
                    }
                    if (new_notice || new_reply) && p.send_event(Ev::Show).is_err() {
                        break;
                    }
                }
                std::thread::sleep(Duration::from_secs(60));
            }
        });
    }

    // ¿el servicio ha instalado un Kitty nuevo? Esta ventana se reabre con él
    if let Some(me) = crate::update::installed() {
        let p = proxy.clone();
        std::thread::spawn(move || {
            let mine = crate::update::sha256(&me);
            loop {
                std::thread::sleep(Duration::from_secs(60));
                let now = crate::update::sha256(&me);
                if now.is_some() && now != mine && std::process::Command::new(&me).arg("--actualizada").spawn().is_ok() {
                    let _ = p.send_event(Ev::Quit);
                    break;
                }
            }
        });
    }

    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    let mut remote_stop: Option<Arc<AtomicBool>> = None;
    let mut shown_once = false;
    el.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _keep = &tray;
        let show = |w: &tao::window::Window, wv: &wry::WebView| {
            w.set_visible(true);
            w.set_minimized(false);
            w.set_focus();
            let _ = wv.evaluate_script("window.kitty && kitty.shown()");
        };
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => window.set_visible(false),
            Event::UserEvent(Ev::Js(js)) => {
                let _ = webview.evaluate_script(&js);
            }
            Event::UserEvent(Ev::Tray(TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. })) => show(&window, &webview),
            Event::UserEvent(Ev::Tray(TrayIconEvent::DoubleClick { .. })) => show(&window, &webview),
            Event::UserEvent(Ev::Menu(e)) if e.id == open_id => show(&window, &webview),
            // sin instalar, se cierra sin más; instalado, pide un administrador de catlan
            Event::UserEvent(Ev::Menu(e)) if e.id == quit_id && conf.is_err() => *flow = ControlFlow::Exit,
            Event::UserEvent(Ev::Menu(e)) if e.id == quit_id => {
                show(&window, &webview);
                let _ = webview.evaluate_script("kitty.askQuit()");
            }
            Event::UserEvent(Ev::Quit) => *flow = ControlFlow::Exit,
            Event::UserEvent(Ev::Show) => show(&window, &webview),
            Event::UserEvent(Ev::Ask(r)) => {
                show(&window, &webview);
                let _ = webview.evaluate_script(&js_call("remoteAsk", &r));
            }
            Event::UserEvent(Ev::Remote(r)) => {
                // mientras dure, también lo dice la bandeja
                let _ = tray.as_ref().map(|t| {
                    t.set_tooltip(Some(match &r {
                        Ok(who) => format!("Kitty · {who} (IT) está conectado"),
                        Err(_) => format!("Kitty · {}", facts::name()),
                    }))
                });
                let js = match r {
                    Ok(who) => js_call("remoteOn", &json!({"who": who})),
                    Err(why) => {
                        remote_stop = None;
                        js_call("remoteOff", &json!({"why": why}))
                    }
                };
                let _ = webview.evaluate_script(&js);
            }
            Event::UserEvent(Ev::Ipc(msg)) => {
                let m: Value = serde_json::from_str(&msg).unwrap_or_default();
                match m.get("op").and_then(Value::as_str).unwrap_or("") {
                    "ready" => {
                        let init = match &conf {
                            Ok(c) => json!({"name": facts::name(), "configured": true, "server": c.host()}),
                            Err(e) => json!({"name": facts::name(), "configured": false, "error": e, "note": if http { e.as_str() } else { "" }}),
                        };
                        let _ = webview.evaluate_script(&js_call("init", &init));
                        if !shown_once && (!start_hidden || http) {
                            show(&window, &webview);
                        }
                        shown_once = true;
                    }
                    "drag" => {
                        let _ = window.drag_window();
                    }
                    "hide" => window.set_visible(false),
                    "min" => window.set_minimized(true),
                    "remote-answer" => {
                        let Ok(c) = &conf else { return };
                        let (url, ukey, p) = (c.url.clone(), c.ukey.clone(), proxy.clone());
                        let id = m["id"].as_str().unwrap_or("").to_string();
                        let ok = m["ok"].as_bool().unwrap_or(false);
                        let stop = Arc::new(AtomicBool::new(false));
                        if ok {
                            remote_stop = Some(stop.clone());
                        }
                        std::thread::spawn(move || {
                            let (_, r) = net::post(&format!("{url}/api/agent/remote/answer"), &json!({"ukey": ukey, "id": id, "ok": ok}));
                            if !ok {
                                return;
                            }
                            if r.get("state").and_then(Value::as_str) != Some("aceptada") {
                                let _ = p.send_event(Ev::Remote(Err("IT ya no estaba esperando: no se ha conectado nadie.".into())));
                                return;
                            }
                            let _ = p.send_event(Ev::Remote(Ok(r["who"].as_str().unwrap_or("IT").to_string())));
                            let pn = p.clone();
                            let note: remote::Note = Arc::new(move |t: String| {
                                let _ = pn.send_event(Ev::Js(js_call("remoteNote", &json!({"text": t}))));
                            });
                            let why = remote::session(&url, &ukey, &id, &stop, note);
                            let _ = p.send_event(Ev::Remote(Err(why)));
                        });
                    }
                    "quit" => {
                        let Ok(c) = &conf else { return };
                        let (url, p) = (c.url.clone(), proxy.clone());
                        let body = json!({"ukey": c.ukey, "name": m["name"], "pass": m["pass"], "code": m["code"]});
                        std::thread::spawn(move || {
                            let (code, r) = net::post(&format!("{url}/api/agent/quit"), &body);
                            let _ = p.send_event(if code == 200 { Ev::Quit } else { Ev::Js(js_call("quitErr", &json!({"status": code, "body": r}))) });
                        });
                    }
                    "remote-stop" => {
                        if let Some(s) = &remote_stop {
                            s.store(true, Ordering::Relaxed);
                        }
                    }
                    "find" => {
                        let p = proxy.clone();
                        std::thread::spawn(move || {
                            let _ = p.send_event(Ev::Js(js_call("found", &json!({"url": net::find()}))));
                        });
                    }
                    "join" => {
                        let (p, typed) = (proxy.clone(), m["url"].as_str().unwrap_or("").to_string());
                        std::thread::spawn(move || {
                            let r = match net::normalize(&typed) {
                                None => Err("Esa dirección no es válida. Algo como https://catlan:8080".to_string()),
                                Some(u) => match net::probe(&u) {
                                    None => Err(format!("No encuentro catlan en {u}.")),
                                    Some((_, pin)) => install(&u, &pin),
                                },
                            };
                            match r {
                                Ok(()) => std::process::exit(0), // ya abre la Kitty instalada
                                Err(e) => {
                                    let _ = p.send_event(Ev::Js(js_call("joined", &json!({"error": e}))));
                                }
                            }
                        });
                    }
                    // la conversación de una incidencia, contestar y la autoayuda de la wiki
                    op @ ("thread" | "reply" | "help") => {
                        let Ok(c) = &conf else { return };
                        let (f, body) = match op {
                            "thread" => ("thread", json!({"ukey": c.ukey, "id": m["id"]})),
                            "reply" => ("replied", json!({"ukey": c.ukey, "id": m["id"], "text": m["text"]})),
                            _ => ("help", json!({"ukey": c.ukey, "q": m["q"]})),
                        };
                        ask(&proxy, f, format!("{}/api/agent/{op}", c.url), body);
                    }
                    op @ ("mine" | "send") => match &conf {
                        Ok(c) if op == "mine" => ask(&proxy, "mine", format!("{}/api/agent/mine", c.url), json!({"ukey": c.ukey})),
                        Ok(c) => {
                            let mut body = json!({"ukey": c.ukey, "title": m["title"], "body": m["body"], "priority": m["priority"]});
                            let url = format!("{}/api/agent/incident", c.url);
                            if m["shot"].as_bool() != Some(true) {
                                ask(&proxy, "sent", url, body);
                                return;
                            }
                            // la captura sin Kitty delante: se esconde, captura y vuelve
                            window.set_visible(false);
                            let p = proxy.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_millis(400));
                                let shot = remote::screenshot();
                                let _ = p.send_event(Ev::Show);
                                body["shot"] = shot.map(|j| facts::b64(&j)).into();
                                let (status, r) = net::post(&url, &body);
                                let _ = p.send_event(Ev::Js(js_call("sent", &json!({"status": status, "body": r}))));
                            });
                        }
                        // sin instalar: la página tiene que saberlo, o el botón se queda esperando
                        Err(e) => {
                            let f = if op == "mine" { "mine" } else { "sent" };
                            let _ = webview.evaluate_script(&js_call(f, &json!({"status": 0, "body": {"error": e}})));
                        }
                    },
                    _ => {}
                }
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_es_el_logo() {
        let n = 64;
        let px = super::icon(n);
        let alpha = |x: u32, y: u32| px[((y * n + x) * 4 + 3) as usize];
        assert_eq!(px.len(), (n * n * 4) as usize);
        assert_eq!(alpha(32, 50), 255); // barbilla (contorno)
        assert_eq!(alpha(11, 14), 255); // oreja izquierda
        assert_eq!(alpha(32, 10), 0); // entre las orejas
        assert_eq!(alpha(32, 38), 0); // hueco de la cara, entre los ojos
        assert_eq!(alpha(25, 38), 255); // ojo izquierdo
        assert_eq!(alpha(38, 38), 255); // ojo derecho
        assert_eq!(alpha(2, 62), 0); // esquina
    }
}
