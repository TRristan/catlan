//! Kitty como servicio de Windows («Kitty», SYSTEM, arranque automático): envía el estado del PC aunque nadie inicie
//! sesión y, si se cae o se actualiza, Windows lo vuelve a arrancar a los 10 s. Sustituye a la tarea programada de antes.
use std::ffi::OsString;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;
use windows_service::service::{
    ServiceAccess, ServiceAction, ServiceActionType, ServiceControl, ServiceControlAccept, ServiceErrorControl, ServiceExitCode, ServiceFailureActions,
    ServiceFailureResetPeriod, ServiceInfo, ServiceStartType, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};

const NAME: &str = "Kitty";

windows_service::define_windows_service!(ffi_main, service_main);

/// Si lo ha lanzado el administrador de servicios, se queda aquí hasta que lo paren y devuelve true. Si no (a mano,
/// o la tarea programada de antes), false enseguida.
pub fn dispatch() -> bool {
    windows_service::service_dispatcher::start(NAME, ffi_main).is_ok()
}

fn service_main(_: Vec<OsString>) {
    let (tx, rx) = mpsc::channel::<()>();
    let handler = move |c| match c {
        ServiceControl::Stop | ServiceControl::Shutdown => {
            let _ = tx.send(());
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    };
    let Ok(status) = service_control_handler::register(NAME, handler) else { return };
    let set = |state, exit| {
        let _ = status.set_service_status(ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: state,
            controls_accepted: if state == ServiceState::Running { ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN } else { ServiceControlAccept::empty() },
            exit_code: exit,
            checkpoint: 0,
            wait_hint: Duration::from_secs(10),
            process_id: None,
        });
    };
    set(ServiceState::Running, ServiceExitCode::Win32(0));
    let updated = crate::service_loop(&|wait| !matches!(rx.recv_timeout(wait), Err(mpsc::RecvTimeoutError::Timeout)));
    // actualizado: se para «con error» para que Windows lo vuelva a arrancar, ya con el kitty.exe nuevo
    set(ServiceState::Stopped, ServiceExitCode::Win32(if updated { 1 } else { 0 }));
}

/// Crea el servicio (o lo pone al día si ya estaba) y lo arranca. Hace falta ser administrador.
pub fn install(exe: &Path) -> Result<(), String> {
    let m = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE).map_err(|e| format!("sin acceso a los servicios de Windows: {e}"))?;
    let info = ServiceInfo {
        name: NAME.into(),
        display_name: "Kitty (catlan)".into(),
        service_type: ServiceType::OWN_PROCESS,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: exe.to_path_buf(),
        launch_arguments: vec!["servicio".into()],
        dependencies: vec![],
        account_name: None, // LocalSystem
        account_password: None,
    };
    let access = ServiceAccess::QUERY_STATUS | ServiceAccess::START | ServiceAccess::STOP | ServiceAccess::CHANGE_CONFIG;
    let s = match m.open_service(NAME, access) {
        Ok(s) => {
            s.change_config(&info).map_err(|e| format!("no he podido actualizar el servicio Kitty: {e}"))?;
            s
        }
        Err(_) => m.create_service(&info, access).map_err(|e| format!("no he podido crear el servicio Kitty: {e}"))?,
    };
    let _ = s.set_description("Envía a catlan el estado de este PC cada 15 segundos");
    let restart = ServiceAction { action_type: ServiceActionType::Restart, delay: Duration::from_secs(10) };
    let _ = s.update_failure_actions(ServiceFailureActions {
        reset_period: ServiceFailureResetPeriod::After(Duration::from_secs(86400)),
        reboot_msg: None,
        command: None,
        actions: Some(vec![restart.clone(), restart.clone(), restart]), // la última se repite: siempre vuelve
    });
    let _ = s.set_failure_actions_on_non_crash_failures(true); // también si sale con error (al actualizarse)
    if s.query_status().is_ok_and(|st| st.current_state == ServiceState::Stopped) {
        s.start::<&str>(&[]).map_err(|e| format!("el servicio Kitty no arranca: {e}"))?;
    }
    Ok(())
}

/// Para el servicio y espera a que suelte kitty.exe (para sustituirlo). Si no existe, nada.
pub fn stop() {
    let Ok(m) = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT) else { return };
    let Ok(s) = m.open_service(NAME, ServiceAccess::QUERY_STATUS | ServiceAccess::STOP) else { return };
    let _ = s.stop();
    for _ in 0..50 {
        if s.query_status().is_ok_and(|st| st.current_state == ServiceState::Stopped) {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// La tarea programada «Kitty» del instalador de PowerShell, fuera (por COM, sin schtasks ni PowerShell).
pub fn remove_old_task() {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    use windows::Win32::System::TaskScheduler::{ITaskService, TaskScheduler};
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::BSTR;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(ts) = CoCreateInstance::<_, ITaskService>(&TaskScheduler, None, CLSCTX_INPROC_SERVER) else { return };
        let v = VARIANT::default();
        if ts.Connect(&v, &v, &v, &v).is_ok()
            && let Ok(root) = ts.GetFolder(&BSTR::from("\\"))
        {
            let _ = root.DeleteTask(&BSTR::from(NAME), 0);
        }
    }
}

/// El servicio de antes era una tarea programada: si es ella quien lanza este Kitty (ya instalado, como SYSTEM), crea el
/// servicio, borra la tarea y le pasa el relevo. true si lo ha hecho (este proceso debe salir).
pub fn migrate() -> bool {
    let Some(exe) = crate::update::installed() else { return false };
    if install(&exe).is_err() {
        return false; // sin permiso (no es SYSTEM): sigue como siempre
    }
    remove_old_task();
    true
}

/// Para el servicio y lo borra (desinstalar). Si no existe, nada.
pub fn remove() -> Result<(), String> {
    let m = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT).map_err(|e| format!("sin acceso a los servicios de Windows: {e}"))?;
    let Ok(s) = m.open_service(NAME, ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE) else { return Ok(()) };
    stop();
    s.delete().map_err(|e| format!("no he podido borrar el servicio Kitty: {e}"))
}
