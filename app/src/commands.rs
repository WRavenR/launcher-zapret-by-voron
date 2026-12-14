// LauncherZapretByVoron v1.5.0 — Tauri command layer
use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;

use crate::engine::{
    self, Check, Engine, FakeEntry, GameFilter, Settings, Strategy, compare_versions, fetch_text,
    is_elevated, service_state, service_state_name, is_process_running, DOWNLOAD_URL,
    RELEASE_URL, VERSION_URL,
};

// Engine root: <exe dir>/engine, with fallbacks for dev builds.
pub fn engine_root() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    let candidates = vec![
        dir.join("engine"),
        dir.clone(),
        dir.join("..").join("engine"),
        PathBuf::from("E:\\LauncherZapret\\LauncherZapretByVoron\\engine"),
    ];
    for c in &candidates {
        if c.join("bin").join("winws2.exe").exists() { return c.clone(); }
    }
    for c in &candidates {
        if c.join("winws2.exe").exists() { return c.clone(); }
    }
    dir.join("engine")
}

fn engine() -> Engine { Engine::new(engine_root()) }

#[derive(serde::Serialize)]
pub struct Status {
    pub service_state: Option<u32>,
    pub service_state_name: String,
    pub windivert_state: Option<u32>,
    pub winws_running: bool,
    pub current_strategy: String,
    pub settings: Settings,
}

#[tauri::command]
pub fn get_status() -> Status {
    let e = engine();
    let s = e.settings();
    let svc = service_state(engine::SERVICE_NAME);
    Status {
        service_state: svc,
        service_state_name: svc.map(service_state_name).unwrap_or("NOT INSTALLED").to_string(),
        windivert_state: service_state("WinDivert"),
        winws_running: is_process_running("winws2.exe"),
        current_strategy: s.current_strategy.clone(),
        settings: s,
    }
}

#[tauri::command]
pub fn list_strategies() -> Vec<Strategy> { engine().strategies() }

#[tauri::command]
pub fn install_service(strategy_file: String) -> Result<String, String> {
    require_elevation()?;
    engine().install_service(&strategy_file)
}

#[tauri::command]
pub fn remove_service() -> Result<String, String> {
    require_elevation()?;
    Ok(engine().remove_service())
}

#[tauri::command]
pub fn start_service() -> Result<String, String> {
    require_elevation()?;
    let (code, out) = engine::run("sc", &["start", engine::SERVICE_NAME]);
    if code == 0 { Ok(out) } else { Err(out) }
}

#[tauri::command]
pub fn stop_service() -> Result<String, String> {
    require_elevation()?;
    let e = engine();
    let state = engine::service_state(engine::SERVICE_NAME);
    let mut stopped = false;

    // Stop the service record so it won't auto-restart, if it is running.
    if matches!(state, Some(4)) {
        let (code, out) = engine::run("net", &["stop", engine::SERVICE_NAME]);
        if code != 0 { return Err(out); }
        stopped = true;
    }

    // winws2 is NOT a real Windows service — `net stop` cannot be relied upon to
    // terminate it (the original tool has no "stop" at all; its Remove kills the
    // process with taskkill). Always kill winws2/winws so the bypass truly stops
    // instead of leaving traffic desynced after the user pressed Stop.
    if engine::is_process_running("winws2.exe") || engine::is_process_running("winws.exe") {
        engine::run("taskkill", &["/IM", "winws.exe", "/IM", "winws2.exe", "/F"]);
        stopped = true;
    }

    if stopped {
        e.clear_standalone_strategy();
        return Ok("обход остановлен".into());
    }
    Ok(if state.is_some() {
        "служба zapret не запущена — останавливать нечего".into()
    } else {
        "обход не запущен и служба не установлена — останавливать нечего".into()
    })
}

#[tauri::command]
pub fn run_strategy_standalone(strategy_file: String) -> Result<String, String> {
    // Run the selected strategy as a standalone bypass (no service), like the
    // original launchers. winws2 never exits on its own, so spawn it detached —
    // but capture its output so that when it dies immediately the user sees the
    // real reason instead of "nothing happens".
    require_elevation()?;
    let e = engine();
    let text = engine::read_text(std::path::Path::new(&strategy_file));
    let raw = engine::parse_winws_args(&text).ok_or("could not read the winws2 command from the strategy file")?;
    let args = e.resolve_args(&raw, &e.game_filter());
    let exe = e.bin().join("winws2.exe");
    let name = std::path::Path::new(&strategy_file)
        .file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    // The original .bat launchers run winws2 from bin/ WITHOUT --chdir (the
    // parser adds --chdir for the service binPath); the cwd is set explicitly.
    // Tokenize shell-style so quoted sections stay together and the quotes are
    // dropped — winws2 must receive plain tokens exactly like cmd passes them.
    // (Rust's Command::args would escape embedded quotes to \" and break
    // winws2's parser; see engine::split_shell_args.)
    let args: Vec<String> = engine::split_shell_args(&args)
        .into_iter()
        .filter(|a| a != "--chdir")
        .collect();
    let mut child = std::process::Command::new(&exe)
        .args(&args)
        .current_dir(e.bin())
        .creation_flags(engine::CREATE_NO_WINDOW)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to start winws2: {e}"))?;

    // Drain both pipes on background threads so winws2 can never block on a
    // full buffer. If it exits immediately the collected output becomes the
    // error message; if it keeps running the threads idle until it exits.
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let out_task = std::thread::spawn(move || drain_capped(stdout, 32 * 1024));
    let err_task = std::thread::spawn(move || drain_capped(stderr, 32 * 1024));

    // winws2 exits immediately when the configuration is bad; a working bypass
    // keeps running. Give it a moment and report accordingly.
    std::thread::sleep(std::time::Duration::from_millis(2000));
    match child.try_wait() {
        Ok(Some(status)) => {
            let out = out_task.join().unwrap_or_default();
            let err = err_task.join().unwrap_or_default();
            let mut detail = String::new();
            if !out.is_empty() { detail.push_str(&out); }
            if !err.is_empty() {
                if !detail.is_empty() { detail.push('\n'); }
                detail.push_str(&err);
            }
            let mut msg = format!("winws2 завершился сразу (код выхода {:?}).", status.code());
            if detail.trim().is_empty() {
                msg.push_str(" Вывод пуст — проверьте права администратора и что в engine/bin есть все файлы.");
            } else {
                msg.push_str("\nВывод winws2:\n");
                msg.push_str(&detail);
                if detail.to_lowercase().contains("windivert") {
                    msg.push_str("\nПодсказка: служба WinDivert может быть занята. Перезагрузите компьютер или выполните от администратора «net stop WinDivert» и повторите запуск.");
                }
            }
            Err(msg)
        }
        Ok(None) => {
            // Record which strategy is running so the UI can show it (the
            // original tool only tracks the service strategy).
            e.write_standalone_strategy(&name);
            Ok(format!("strategy '{name}' started standalone (winws2 pid {})", child.id()))
        }
        Err(e) => Err(format!("failed to check winws2 state: {e}")),
    }
}

/// Read a pipe on a background thread with a size cap, decoding OEM/cp866.
/// Keeps draining even past the cap so the child never blocks on a full buffer.
fn drain_capped<R: std::io::Read + Send + 'static>(pipe: Option<R>, cap: usize) -> String {
    let mut buf: Vec<u8> = Vec::new();
    if let Some(mut r) = pipe {
        let mut chunk = [0u8; 4096];
        loop {
            match r.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    if buf.len() < cap {
                        let take = n.min(cap - buf.len());
                        buf.extend_from_slice(&chunk[..take]);
                    }
                }
                Err(_) => break,
            }
        }
    }
    engine::decode_console(&buf)
}

#[tauri::command]
pub fn save_game_filter(gf: GameFilter) -> Result<String, String> {
    engine().save_game_filter(&gf)?;
    Ok(format!("game filter saved: mode={} tcp={} udp={} — restart the service to apply", gf.mode, gf.tcp, gf.udp))
}

#[tauri::command]
pub fn save_ws_mode(mode: String) -> Result<String, String> {
    engine().save_ws_mode(&mode)?;
    Ok(format!("youtube ws mode saved: {mode} — reinstall/start the service to apply"))
}

#[tauri::command]
pub fn set_check_updates(enabled: bool) -> Result<String, String> {
    engine().set_check_updates(enabled)?;
    Ok(format!("check updates {}", if enabled { "enabled" } else { "disabled" }))
}

#[tauri::command]
pub fn ipset_switch(target: String) -> Result<String, String> { engine().ipset_switch(&target) }

#[tauri::command]
pub fn update_ipset() -> Result<String, String> { engine().update_ipset() }

#[tauri::command]
pub fn check_hosts() -> Result<String, String> { engine().check_hosts() }

#[tauri::command]
pub fn check_updates() -> Result<Value, String> {
    let remote = fetch_text(VERSION_URL).map_err(|e| format!("failed to fetch the latest version: {e}"))?;
    let remote = remote.trim().to_string();
    let local = engine::engine_version(&engine());
    Ok(serde_json::json!({
        "local": local,
        "remote": remote,
        "update_available": compare_versions(&local, &remote),
        "release_page": format!("{RELEASE_URL}{remote}"),
        "download_page": DOWNLOAD_URL,
    }))
}

#[tauri::command]
pub fn list_fakes() -> Vec<FakeEntry> { engine().fakes() }

#[tauri::command]
pub fn replace_fake(kind: String, name: String) -> Result<String, String> {
    engine().replace_active_fake(&kind, &name)
}

#[tauri::command]
pub fn run_diagnostics() -> Vec<Check> { engine::diagnostics(&engine()) }

#[tauri::command]
pub fn run_tests() -> Result<String, String> {
    let e = engine();
    let script = e.utils().join("test zapret.ps1");
    if !script.exists() { return Err("utils/test zapret.ps1 not found".into()); }
    let (code, out) = engine::run("powershell", &[
        "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &script.to_string_lossy(),
    ]);
    if out.is_empty() { return Err(format!("tests produced no output (exit {code})")); }
    Ok(out)
}

#[tauri::command]
pub fn read_list(name: String) -> Result<String, String> {
    let e = engine();
    let p = e.lists().join(&name);
    if !p.exists() { return Err(format!("list file not found: {name}")); }
    Ok(engine::read_text(&p))
}

#[tauri::command]
pub fn write_list(name: String, content: String) -> Result<String, String> {
    let e = engine();
    let p = e.lists().join(&name);
    std::fs::write(&p, content).map_err(|e| e.to_string())?;
    Ok(format!("saved {}", p.display()))
}

#[tauri::command]
pub fn ensure_user_lists() -> Vec<String> { engine().ensure_user_lists() }

#[tauri::command]
pub fn enable_tcp_timestamps() -> String { engine().tcp_enable() }

#[tauri::command]
pub fn elevation() -> bool { is_elevated() }

#[tauri::command]
pub fn relaunch_elevated() -> Result<String, String> {
    if is_elevated() { return Ok("already elevated".into()); }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (code, out) = engine::run("powershell", &["-NoProfile", "-Command",
        &format!("Start-Process '{}' -Verb RunAs", exe.display())]);
    if code == 0 { Ok("elevation requested — the app will restart as administrator".into()) }
    else { Err(out) }
}

fn require_elevation() -> Result<(), String> {
    if is_elevated() { Ok(()) } else { Err("нужны права администратора — нажмите «Запустить от администратора» в левом нижнем углу".into()) }
}

// --- frameless window controls (custom titlebar) ---
#[tauri::command]
pub fn window_minimize(window: tauri::WebviewWindow) {
    let _ = window.minimize();
}

#[tauri::command]
pub fn window_toggle_maximize(window: tauri::WebviewWindow) {
    if let Ok(max) = window.is_maximized() {
        if max { let _ = window.unmaximize(); } else { let _ = window.maximize(); }
    }
}

#[tauri::command]
pub fn window_close(window: tauri::WebviewWindow) {
    let _ = window.close();
}

// Begin a native window drag (titlebar). Robust fallback for frameless windows.
#[tauri::command]
pub fn window_start_drag(window: tauri::WebviewWindow) {
    let _ = window.start_dragging();
}
