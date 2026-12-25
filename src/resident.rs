//! The resident stub: `--resident` runs outside GPUI as a message-only
//! window owning the tray icon and the selector hotkey, spawning the
//! studio on demand. Hiding the studio now EXITS the studio process;
//! this stub (a few MB) is what stays, the way frame-rust's worker
//! stays after its WebView2 manager session is dropped.
//!
//! Launch paths: the normal studio launch spawns `--resident` first
//! (detached) and continues as the studio. The resident owns the tray
//! and `RegisterHotKey` for its whole lifetime; the studio owns
//! neither — two `RegisterHotKey` owners would fight. The icon is the
//! app's one tray icon: it wears the RustyWallpaper mark in the user's
//! accent and its menu is drawn in the app's own palette (see
//! `tray_menu.rs`); the engine attaches no tray icon of its own.
//!
//! Handoff: tray click / Win+T asks the resident to open the studio
//! (`--selector` for the hotkey path). If a studio is already up
//! (its single-instance mutex is held), the resident signals its
//! named events instead of spawning a second one; the studio watches
//! them on its activation watcher.

#![allow(unsafe_op_in_unsafe_fn)]

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

pub const RESIDENT_MUTEX: &str = "Local\\RustyWallpaper-resident-single-instance-v1";
/// The studio single-instance mutex name (same pair `instance.rs`
/// uses): liveness = "a `CreateMutex` on this name reports
/// ERROR_ALREADY_EXISTS" — which is false the moment the studio
/// process dies, crash or not. No open-event to leave lying.
pub const STUDIO_MUTEX: &str = "Local\\RustyWallpaper-studio-single-instance-v1";
/// Auto-reset, signaled to bring the running studio forward.
pub const STUDIO_ACTIVATE_EVENT: &str = "Local\\RustyWallpaper-studio-activate-v1";
/// Auto-reset, signaled to open the selector in the running studio.
pub const STUDIO_SELECTOR_EVENT: &str = "Local\\RustyWallpaper-studio-selector-v1";

const WM_TRAY: u32 = 0x8000 + 1; // WM_APP + 1, same as tray.rs
const TRAY_ID: u32 = 1;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Signals a named studio event if the studio created it.
fn signal(name: &str) {
    crate::instance::signal_event(name);
}

/// True while a studio process holds the single-instance mutex.
/// Probing with CreateMutex is race-free here: if we create it, no
/// studio is running (and we close ours immediately); if it already
/// existed, a studio is alive. A crashed studio releases the mutex
/// at process death, so this can never report a ghost.
fn studio_running() -> bool {
    let w = wide(STUDIO_MUTEX);
    match unsafe {
        windows::Win32::System::Threading::CreateMutexW(
            None,
            false,
            windows::core::PCWSTR(w.as_ptr()),
        )
    } {
        Ok(handle) => {
            let exists = unsafe {
                windows::Win32::Foundation::GetLastError()
                    == windows::Win32::Foundation::ERROR_ALREADY_EXISTS
            };
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(handle);
            }
            exists
        }
        Err(_) => false,
    }
}

/// Spawns the studio (`--selector` when `selector`), detached. Its
/// own single-instance guard folds a duplicate into "bring forward".
fn spawn_studio(selector: bool) {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut cmd = std::process::Command::new(exe);
    if selector {
        cmd.arg("--selector");
    }
    use std::os::windows::process::CommandExt;
    // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: survive our exit,
    // no console window.
    cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        cmd.current_dir(dir);
    }
    let _ = cmd.spawn();
}

fn open_studio(selector: bool) {
    if studio_running() {
        if selector {
            signal(STUDIO_SELECTOR_EVENT);
        } else {
            signal(STUDIO_ACTIVATE_EVENT);
        }
    } else {
        spawn_studio(selector);
    }
}

fn settings_hotkey() -> String {
    let settings = crate::state::load_settings();
    if settings.hotkey_selector.trim().is_empty() {
        crate::hotkey::DEFAULT_LABEL.to_string()
    } else {
        settings.hotkey_selector.clone()
    }
}

static HWND_CELL: AtomicIsize = AtomicIsize::new(0);
static ICON_ADDED: AtomicBool = AtomicBool::new(false);
/// The tray icon handle in use (ours to destroy when the accent changes).
static ICON_HANDLE: AtomicIsize = AtomicIsize::new(0);
static ICON_OWNED: AtomicBool = AtomicBool::new(false);
/// The look the icon and menu are drawn with: resolved at start and refreshed on
/// the same files the studio follows (look.json / settings).
static LOOK: std::sync::Mutex<Option<crate::look_file::Resolved>> = std::sync::Mutex::new(None);

fn look() -> Option<crate::look_file::Resolved> {
    LOOK.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The accent base the tray is drawn with (the studio's default teal until a look is set).
fn current_accent() -> u32 {
    look().map(|r| r.accent_base).unwrap_or(0x2DD4BF)
}

fn set_look(resolved: crate::look_file::Resolved) {
    *LOOK.lock().unwrap_or_else(|e| e.into_inner()) = Some(resolved);
}

/// `--theme <light|dark|black>` wherever it sits in the command line.
fn theme_arg() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    let at = args.iter().position(|a| a == "--theme")?;
    args.get(at + 1).cloned()
}

/// Everything the resolved look depends on that changes on disk (plus Windows'
/// light/dark for the no-look fallback). Compared between polls so the tray
/// follows look.json and the studio's settings the way the window does.
fn look_key(theme: Option<&str>) -> String {
    let mut key = String::new();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    if let Some(path) = crate::look_file::resolve_path(
        std::env::var_os("RUSTYFILES_LOOK").as_deref(),
        exe_dir.as_deref(),
    ) {
        key.push_str(&std::fs::read_to_string(path).unwrap_or_default());
    }
    key.push('\u{1f}');
    key.push_str(
        &std::fs::read_to_string(crate::state::dir().join("settings.json")).unwrap_or_default(),
    );
    key.push('\u{1f}');
    if let Some(legacy) = crate::look_file::legacy_path(
        std::env::var_os("APPDATA").map(std::path::PathBuf::from).as_deref(),
    ) {
        key.push_str(&std::fs::read_to_string(legacy).unwrap_or_default());
    }
    key.push('\u{1f}');
    key.push_str(if litewall_win::session::system_uses_light_theme() {
        "light"
    } else {
        "dark"
    });
    key.push('\u{1f}');
    key.push_str(theme.unwrap_or(""));
    key
}

/// The RustyWallpaper mark in the user's accent at the shell's tray size, or the
/// exe's own icon / the stock application icon when the mark cannot be built.
unsafe fn tray_icon_handle(accent: u32) -> (windows::Win32::UI::WindowsAndMessaging::HICON, bool) {
    use windows::Win32::UI::WindowsAndMessaging::HICON;
    let dpi = windows::Win32::UI::HiDpi::GetDpiForSystem().max(96);
    let size = ((16 * dpi + 48) / 96).clamp(16, 64);
    if let Some(icon) = crate::app_icon::tray_hicon_at(accent, size) {
        return (icon, true);
    }
    use windows::core::PCWSTR;
    use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
    use windows::Win32::UI::Shell::ExtractIconW;
    use windows::Win32::UI::WindowsAndMessaging::{IDI_APPLICATION, LoadIconW};
    let mut path = [0u16; 260];
    let n = GetModuleFileNameW(None, &mut path);
    if n > 0 {
        let icon = ExtractIconW(None, PCWSTR(path.as_ptr()), 0);
        if icon.0 as isize > 1 {
            return (icon, true);
        }
    }
    (
        LoadIconW(None, IDI_APPLICATION).unwrap_or(HICON(std::ptr::null_mut())),
        false,
    )
}

/// Keeps the new handle and destroys the one it replaced when that one was ours.
unsafe fn remember_icon(icon: windows::Win32::UI::WindowsAndMessaging::HICON, owned: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};
    let old = ICON_HANDLE.swap(icon.0 as isize, Ordering::Relaxed);
    let was_owned = ICON_OWNED.swap(owned, Ordering::Relaxed);
    if old != 0 && was_owned && old != icon.0 as isize {
        let _ = DestroyIcon(HICON(old as *mut core::ffi::c_void));
    }
}

unsafe fn notify_data(
    hwnd: windows::Win32::Foundation::HWND,
    icon: windows::Win32::UI::WindowsAndMessaging::HICON,
) -> windows::Win32::UI::Shell::NOTIFYICONDATAW {
    use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NOTIFYICONDATAW};
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = icon;
    let tip = wide(&format!(
        "RustyWallpaper \u{00b7} {}: wallpaper selector",
        settings_hotkey()
    ));
    let n = tip.len().min(127);
    nid.szTip[..n].copy_from_slice(&tip[..n]);
    nid
}

unsafe fn add_icon(hwnd: windows::Win32::Foundation::HWND, accent: u32) {
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIM_ADD};
    let (icon, owned) = tray_icon_handle(accent);
    remember_icon(icon, owned);
    let nid = notify_data(hwnd, icon);
    if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
        ICON_ADDED.store(true, Ordering::Relaxed);
    } else {
        eprintln!("tray: Shell_NotifyIconW NIM_ADD was refused");
    }
}

/// Swaps the icon in place (new accent, new tooltip): the notification entry keeps
/// its position in the tray, the way the studio's own windows re-theme live.
unsafe fn refresh_icon(hwnd: windows::Win32::Foundation::HWND, accent: u32) {
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIM_MODIFY};
    if !ICON_ADDED.load(Ordering::Relaxed) {
        return;
    }
    let (icon, owned) = tray_icon_handle(accent);
    let nid = notify_data(hwnd, icon);
    let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    remember_icon(icon, owned);
}

unsafe fn remove_icon(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{NIM_DELETE, NOTIFYICONDATAW};
    if !ICON_ADDED.swap(false, Ordering::Relaxed) {
        return;
    }
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    let _ = windows::Win32::UI::Shell::Shell_NotifyIconW(NIM_DELETE, &nid);
}

/// Stops the wallpaper through the engine CLI (same verb the studio uses).
fn stop_wallpaper() {
    if let Some(exe) = crate::engine::engine_path() {
        let _ = std::process::Command::new(exe).arg("--stop").spawn();
    }
}

/// A wallpaper is on the desktop (engine states that carry one; `desktop-tools`,
/// `stopped` and `not-running` have none, so Pause/Mute have nothing to act on).
fn live_wallpaper(now: &crate::engine::Now) -> bool {
    matches!(
        now.state.as_str(),
        "video" | "video-starting" | "web" | "scene" | "static-gpu" | "static-fallback" | "paused"
    )
}

fn toggle_mute(live: Option<&crate::engine::Now>) {
    let mut settings = crate::state::load_settings();
    let muted = live
        .and_then(|now| now.raw.get("audio_muted").and_then(serde_json::Value::as_bool))
        .unwrap_or(settings.audio_muted);
    settings.audio_muted = !muted;
    crate::state::save_settings(&settings);
    if live.is_some() {
        let _ = crate::engine::set_settings(&crate::state::engine_settings(&settings));
    }
}

unsafe fn show_menu(_hwnd: windows::Win32::Foundation::HWND) {
    use crate::tray_menu::{show, style_from, Entry};
    let Some(resolved) = look() else { return };
    let style = style_from(&resolved);
    let settings = crate::state::load_settings();
    let selector = settings_hotkey();
    let live = crate::engine::status_live();
    let mut entries = vec![
        Entry::item(1, "Wallpaper selector", &selector),
        Entry::item(2, "Open RustyWallpaper", ""),
    ];
    if let Some(now) = live.as_ref().filter(|now| live_wallpaper(now)) {
        entries.push(Entry::Separator);
        let paused = now.state == "paused";
        entries.push(Entry::item(
            5,
            if paused {
                "Resume wallpaper"
            } else {
                "Pause wallpaper"
            },
            settings.hotkey_pause.trim(),
        ));
        let muted = now
            .raw
            .get("audio_muted")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(settings.audio_muted);
        entries.push(Entry::item(
            6,
            if muted {
                "Unmute wallpaper"
            } else {
                "Mute wallpaper"
            },
            settings.hotkey_mute.trim(),
        ));
    }
    entries.push(Entry::Separator);
    entries.push(Entry::item(3, "Stop wallpaper", ""));
    entries.push(Entry::Separator);
    entries.push(Entry::item(4, "Quit RustyWallpaper", ""));
    let Some(choice) = show(style, entries) else {
        return;
    };
    match choice {
        1 => open_studio(true),
        2 => open_studio(false),
        3 => stop_wallpaper(),
        4 => {
            // Quit the stub itself; the engine keeps running (as before).
            let h = HWND_CELL.load(Ordering::Relaxed);
            if h != 0 {
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                    Some(windows::Win32::Foundation::HWND(h as *mut core::ffi::c_void)),
                    windows::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                    windows::Win32::Foundation::WPARAM(0),
                    windows::Win32::Foundation::LPARAM(0),
                );
            }
        }
        5 => {
            if let Some(now) = live.as_ref() {
                if now.state == "paused" {
                    let _ = crate::engine::resume();
                } else {
                    let _ = crate::engine::pause();
                }
            }
        }
        6 => toggle_mute(live.as_ref()),
        _ => {}
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::WindowsAndMessaging::{DefWindowProcW, PostQuitMessage, WM_DESTROY, WM_HOTKEY};
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_RBUTTONUP: u32 = 0x0205;
    if msg == WM_TRAY {
        match (lparam.0 as u32) & 0xFFFF {
            WM_LBUTTONUP => open_studio(true),
            WM_RBUTTONUP => show_menu(hwnd),
            _ => {}
        }
        return LRESULT(0);
    }
    // The selector hotkey (`hotkey.rs` registers it on this window).
    if msg == WM_HOTKEY {
        open_studio(true);
        return LRESULT(0);
    }
    static TASKBAR_CREATED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let created = TASKBAR_CREATED.load(Ordering::Relaxed);
    if created != 0 && msg == created {
        ICON_ADDED.store(false, Ordering::Relaxed);
        add_icon(hwnd, current_accent());
        return LRESULT(0);
    }
    // Expose the TaskbarCreated id once (first message after creation).
    if created == 0 && msg == 0 {
        let w = wide("TaskbarCreated");
        TASKBAR_CREATED.store(
            windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW(windows::core::PCWSTR(w.as_ptr())),
            Ordering::Relaxed,
        );
    }
    let _ = (wparam,);
    if msg == WM_DESTROY {
        remove_icon(hwnd);
        PostQuitMessage(0);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Runs the resident message loop. Called from `main()` when argv
/// contains `--resident`. Returns the process exit code.
pub fn run() -> i32 {
    unsafe { run_inner() }
}

unsafe fn run_inner() -> i32 {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::GetLastError;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows::Win32::Storage::FileSystem::{FindCloseChangeNotification, FindNextChangeNotification};
    use windows::Win32::System::Threading::{CreateMutexW, INFINITE};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, MsgWaitForMultipleObjects, PeekMessageW, RegisterClassW,
        RegisterWindowMessageW, TranslateMessage, UnregisterClassW, HWND_MESSAGE, MSG, PM_REMOVE,
        QS_ALLINPUT, WINDOW_EX_STYLE, WINDOW_STYLE, WM_QUIT, WNDCLASSW,
    };

    // Per-monitor DPI before the menu window exists: it is drawn in physical px on
    // whichever display holds the tray, so the tray menu matches that monitor's scale.
    let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
        windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    );
    let theme = theme_arg();
    let resolved = crate::look_file::resolve_now(theme.as_deref());
    let mut accent = resolved.accent_base;
    set_look(resolved);

    let mutex_w = wide(RESIDENT_MUTEX);
    let mutex = match CreateMutexW(None, false, PCWSTR(mutex_w.as_ptr())) {
        Ok(h) => h,
        Err(_) => return 1,
    };
    if GetLastError() == windows::Win32::Foundation::ERROR_ALREADY_EXISTS {
        let _ = windows::Win32::Foundation::CloseHandle(mutex);
        // A resident is already up: ask it to open the studio.
        signal(STUDIO_ACTIVATE_EVENT);
        return 0;
    }
    let _guard = mutex; // held for the process lifetime

    let instance: windows::Win32::Foundation::HINSTANCE =
        GetModuleHandleW(None).map(|m| m.into()).unwrap_or_default();
    let class_name = wide("RustyWallpaperResidentClass");
    let wc = WNDCLASSW {
        style: Default::default(),
        lpfnWndProc: Some(wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: Default::default(),
        hCursor: Default::default(),
        hbrBackground: Default::default(),
        lpszMenuName: PCWSTR::null(),
        lpszClassName: PCWSTR(class_name.as_ptr()),
    };
    if RegisterClassW(&wc) == 0 {
        return 1;
    }
    let taskbar_w = wide("TaskbarCreated");
    let _taskbar_id = RegisterWindowMessageW(PCWSTR(taskbar_w.as_ptr()));
    let hwnd = match CreateWindowExW(
        WINDOW_EX_STYLE(0),
        PCWSTR(class_name.as_ptr()),
        PCWSTR(class_name.as_ptr()),
        WINDOW_STYLE(0),
        0, 0, 0, 0,
        Some(HWND_MESSAGE),
        None,
        Some(instance),
        None,
    ) {
        Ok(h) => h,
        Err(_) => {
            let _ = UnregisterClassW(PCWSTR(class_name.as_ptr()), Some(instance));
            return 1;
        }
    };
    if hwnd.0.is_null() {
        let _ = UnregisterClassW(PCWSTR(class_name.as_ptr()), Some(instance));
        return 1;
    }
    HWND_CELL.store(hwnd.0 as isize, Ordering::Relaxed);

    add_icon(hwnd, accent);
    // Boot path: a resident started by the Logon Run entry (or a
    // manual `--resident` after a reboot) brings the wallpaper up
    // too. A resident spawned by a running studio finds the pipe
    // already up and the engine CLI just answers-and-exits.
    spawn_engine_start();

    // Everything this process reacts to can wake it: its window's messages (tray, hotkey)
    // and writes in the settings folder or beside look.json. It only wakes on a clock while
    // a write settles (the studio truncates settings.json and then fills it) or while
    // another app holds a chord.
    let dir = crate::state::dir();
    let _ = std::fs::create_dir_all(&dir);
    let settings_path = dir.join("settings.json");
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let look_dir = crate::look_file::resolve_path(
        std::env::var_os("RUSTYFILES_LOOK").as_deref(),
        exe_dir.as_deref(),
    )
    .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let mut watch = watch_folder(&dir);
    let mut look_watch = look_dir.as_deref().and_then(watch_folder);
    let mut settings_mtime = modified(&settings_path);
    let mut binding = settings_hotkey();
    let mut hotkeys = crate::hotkey::Registered::default();
    let mut all_registered = hotkeys.apply(hwnd, &binding);
    let mut settling = false;
    let mut last_look_key = look_key(theme.as_deref());
    let mut msg = MSG::default();
    loop {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == WM_QUIT {
                remove_icon(hwnd);
                let _ = UnregisterClassW(PCWSTR(class_name.as_ptr()), Some(instance));
                return 0;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let timeout = if settling {
            100
        } else if watch.is_none() || !all_registered {
            1000
        } else {
            INFINITE
        };
        let mut handles: Vec<windows::Win32::Foundation::HANDLE> = Vec::new();
        if let Some(h) = watch {
            handles.push(h);
        }
        if let Some(h) = look_watch {
            handles.push(h);
        }
        let watched = if handles.is_empty() {
            None
        } else {
            Some(handles.as_slice())
        };
        let woke = MsgWaitForMultipleObjects(watched, false, timeout, QS_ALLINPUT);
        if woke == WAIT_TIMEOUT {
            settling = false;
            watch = watch.or_else(|| watch_folder(&dir));
            look_watch = look_watch.or_else(|| look_dir.as_deref().and_then(watch_folder));
            let mtime = modified(&settings_path);
            if mtime != settings_mtime {
                settings_mtime = mtime;
                let next = settings_hotkey();
                if next != binding {
                    binding = next;
                    refresh_icon(hwnd, accent);
                }
            }
            all_registered = hotkeys.apply(hwnd, &binding);
        } else if let Some(folder) = watch.filter(|_| woke == WAIT_OBJECT_0) {
            settling = true;
            if FindNextChangeNotification(folder).is_err() || !dir.is_dir() {
                // Somebody deleted the folder; the one that replaces it needs a watch of its own.
                let _ = FindCloseChangeNotification(folder);
                watch = None;
            }
        } else if let Some(folder) = look_watch.filter(|_| woke == WAIT_OBJECT_0 + 1) {
            settling = true;
            if FindNextChangeNotification(folder).is_err() {
                let _ = FindCloseChangeNotification(folder);
                look_watch = None;
            }
        }
        // The tray icon and menu follow look.json / the studio's accent the way
        // the studio window does (issue #5: the menu in the app's own colours).
        let key = look_key(theme.as_deref());
        if key != last_look_key {
            last_look_key = key;
            let resolved = crate::look_file::resolve_now(theme.as_deref());
            let new_accent = resolved.accent_base;
            set_look(resolved);
            if new_accent != accent {
                accent = new_accent;
                refresh_icon(hwnd, accent);
            }
        }
    }
}
    }
}

fn modified(path: &std::path::Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// A handle that is signalled when a file in `dir` is written, created or renamed.
fn watch_folder(dir: &std::path::Path) -> Option<windows::Win32::Foundation::HANDLE> {
    use windows::Win32::Storage::FileSystem::{
        FindFirstChangeNotificationW, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
    };
    let path = wide(&dir.to_string_lossy());
    unsafe {
        FindFirstChangeNotificationW(
            windows::core::PCWSTR(path.as_ptr()),
            false,
            FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME,
        )
    }
    .ok()
}

// ---------------------------------------------------------------------
// Autostart: HKCU Run -> `"exe" --resident`. The Logon task keeps
// booting the engine at logon; the Run entry boots this stub, which
// brings the tray/hotkey up and spawns the engine `--start` at boot,
// so a reboot lands with wallpaper + tray and no studio window.
// ---------------------------------------------------------------------

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "RustyWallpaper";

/// The Run command for this exe in resident mode (quoted: paths with
/// spaces must survive regsvr-style parsing).
fn run_command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" --resident", exe.to_string_lossy()))
}

/// The command line the Run entry holds right now, if there is one.
fn run_value_text() -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let key = wide(RUN_KEY);
    let name = wide(RUN_VALUE);
    let mut buf = vec![0u16; 512];
    let mut bytes = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            Some(&mut bytes),
        )
    };
    if status.is_err() {
        return None;
    }
    let len = ((bytes as usize) / 2).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// True when the Run value exists and points at --resident.
pub fn startup_enabled() -> bool {
    run_value_text()
        .map(|text| text.to_ascii_lowercase().contains("--resident"))
        .unwrap_or(false)
}

/// True when the Run entry exists but names a different copy of the app than
/// the one running now. A rustyfiles add-on update moves the exe into a new
/// version folder while the entry keeps the old path (issue #5).
fn startup_needs_repair() -> bool {
    let Some(text) = run_value_text() else { return false };
    if !text.to_ascii_lowercase().contains("--resident") {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let want = exe.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
    let have = text
        .trim()
        .trim_start_matches('"')
        .split('"')
        .next()
        .unwrap_or("")
        .trim()
        .replace('/', "\\")
        .to_ascii_lowercase();
    !have.is_empty() && have != want
}

/// Points the logon entry at this copy of the app when it still names an older
/// one, so the next logon brings the wallpaper up by itself (issue #5). The
/// engine's logon task is re-registered from the new folder the same way.
pub fn repair_startup() {
    if !startup_needs_repair() {
        return;
    }
    set_startup(true);
    if let Some(exe) = crate::engine::engine_path() {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new(exe)
            .arg("--register-startup")
            .creation_flags(0x0000_0008 | 0x0000_0200)
            .spawn();
    }
}

/// Writes/removes the Run value. `HKEY` import kept explicit for the
/// RegSetKeyValueW signature.
pub fn set_startup(enabled: bool) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ,
    };
    let key = wide(RUN_KEY);
    let name = wide(RUN_VALUE);
    if enabled {
        let Some(cmd) = run_command() else { return false };
        let data = wide(&cmd);
        let status = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(name.as_ptr()),
                REG_SZ.0,
                Some(data.as_ptr() as *const core::ffi::c_void),
                (data.len() * 2) as u32,
            )
        };
        status.is_ok()
    } else {
        let status = unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(name.as_ptr()),
            )
        };
        status.is_ok() || status.0 == 2 // ERROR_FILE_NOT_FOUND: already gone
    }
}

/// Engine first-boot at resident start: detached `--start` (restores
/// the saved assignment). No-op when the engine pipe is already up
/// (the engine then answers-and-exits, per its CLI discipline).
fn spawn_engine_start() {
    use std::os::windows::process::CommandExt;
    if let Some(exe) = crate::engine::engine_path() {
        let _ = std::process::Command::new(exe)
            .arg("--start")
            .creation_flags(0x0000_0008 | 0x0000_0200)
            .spawn();
    }
}

/// Spawns `--resident` detached if the stub mutex is not already held.
/// Called by the normal studio launch so the tray/hotkey survive the
/// studio's exit. A second resident signals the first and exits 0.
pub fn ensure_running() {
    use std::os::windows::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(dir) = exe.parent() else { return };
    let _ = std::process::Command::new(&exe)
        .arg("--resident")
        .current_dir(dir)
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: survive our exit.
        .creation_flags(0x0000_0008 | 0x0000_0200)
        .spawn();
}
