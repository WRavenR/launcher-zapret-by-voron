// LauncherZapretByVoron v1.5.0 — entry point
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod commands;

use std::ffi::c_void;

// --- single-instance takeover (kernel32 FFI, no extra deps) ---
// The first copy creates a mutex and waits on a quit event in a background
// thread. A second copy signals that event — the old copy exits — and becomes
// the new primary. This is what used to leave "old copies" running after an
// elevated relaunch. Release builds also embed a requireAdministrator
// manifest (see build.rs), so a fresh UAC prompt always precedes a launch.
const MUTEX_NAME: &str = "Local\\LauncherZapretByVoron";
const QUIT_EVENT: &str = "Local\\LauncherZapretByVoronQuit";
const ERROR_ALREADY_EXISTS: u32 = 183;
const EVENT_MODIFY_STATE: u32 = 0x0002;
const SYNCHRONIZE: u32 = 0x001F0001;
const INFINITE: u32 = u32::MAX;

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(lpMutexAttributes: *const c_void, bInitialOwner: i32, lpName: *const u16) -> *mut c_void;
    fn CreateEventW(lpEventAttributes: *const c_void, bManualReset: i32, bInitialState: i32, lpName: *const u16) -> *mut c_void;
    fn OpenEventW(dwDesiredAccess: u32, bInheritHandle: i32, lpName: *const u16) -> *mut c_void;
    fn SetEvent(hEvent: *mut c_void) -> i32;
    fn ResetEvent(hEvent: *mut c_void) -> i32;
    fn WaitForSingleObject(hHandle: *mut c_void, dwMilliseconds: u32) -> u32;
    fn GetLastError() -> u32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Raw handles are not Send; this wrapper lets the quit-event handle move
/// into the watcher thread. `get()` forces the whole wrapper to be captured
/// (a direct `ev_ptr.0` access would capture the raw field alone, edition
/// 2021 disjoint captures).
struct SendPtr(*mut c_void);
unsafe impl Send for SendPtr {}
impl SendPtr {
    fn get(&self) -> *mut c_void {
        self.0
    }
}

fn single_instance_takeover() {
    unsafe {
        let mname = wide(MUTEX_NAME);
        // The handle is never closed, keeping the named mutex alive for the
        // whole process lifetime.
        let _mutex = CreateMutexW(std::ptr::null(), 0, mname.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Another copy is running: tell it to quit and take over.
            let ename = wide(QUIT_EVENT);
            let ev = OpenEventW(EVENT_MODIFY_STATE | SYNCHRONIZE, 0, ename.as_ptr());
            if !ev.is_null() {
                SetEvent(ev);
            }
            return;
        }
        // We are the primary: watch for a newer copy taking over.
        let ename = wide(QUIT_EVENT);
        let ev = CreateEventW(std::ptr::null(), 1, 0, ename.as_ptr());
        if ev.is_null() {
            return;
        }
        ResetEvent(ev);
        let ev_ptr = SendPtr(ev);
        std::thread::spawn(move || {
            WaitForSingleObject(ev_ptr.get(), INFINITE);
            std::process::exit(0);
        });
    }
}

fn main() {
    single_instance_takeover();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::list_strategies,
            commands::install_service,
            commands::remove_service,
            commands::start_service,
            commands::stop_service,
            commands::run_strategy_standalone,
            commands::save_game_filter,
            commands::save_ws_mode,
            commands::set_check_updates,
            commands::ipset_switch,
            commands::update_ipset,
            commands::check_hosts,
            commands::check_updates,
            commands::list_fakes,
            commands::replace_fake,
            commands::run_diagnostics,
            commands::run_tests,
            commands::read_list,
            commands::write_list,
            commands::ensure_user_lists,
            commands::enable_tcp_timestamps,
            commands::elevation,
            commands::relaunch_elevated,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_close,
            commands::window_start_drag
        ])
        .run(tauri::generate_context!())
        .expect("error while running LauncherZapretByVoron");
}