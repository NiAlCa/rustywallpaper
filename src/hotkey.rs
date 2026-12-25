//! Global hotkeys for the wallpaper selector, anywhere on the desktop.
//! The resident registers them on its own message window, so a hit
//! arrives as `WM_HOTKEY` in the loop it already runs. The user binding
//! (Preferences) always lives alongside the baked-in fallbacks
//! (`Win+T` default, `Ctrl+Alt+W` fallback) so the selector stays reachable whatever
//! the field holds.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS};

/// Baked-in bindings that always live, whatever the user sets.
/// Win+W is NOT here: Windows 11 owns it (Widgets panel), so binds
/// there are flaky and fight the shell. Win+T (taskbar focus) is the
/// default instead; Win+W stays available only if the user picks it.
pub const ALWAYS: [&str; 2] = ["Win+T", "Ctrl+Alt+W"];
/// The shortcut shown in the UI when no user binding is set.
pub const LABEL: &str = "Win+T";
pub const DEFAULT_LABEL: &str = "Win+T";

const ID_BASE: i32 = 0x5257; // "RW"

/// Parses `Ctrl+Alt+Shift+W`-style text into (modifiers, vk).
/// Returns `None` for shapes RegisterHotKey cannot take (function
/// keys, bare key without modifiers, unknown names).
pub fn parse(text: &str) -> Option<(u32, u32)> {
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const MOD_SHIFT: u32 = 0x0004;
    const MOD_WIN: u32 = 0x0008;
    const MOD_NOREPEAT: u32 = 0x4000;
    let mut mods: u32 = 0;
    let mut vk: Option<u32> = None;
    for part in text
        .split('+')
        .map(|p| p.trim().to_ascii_uppercase())
        .filter(|p| !p.is_empty())
    {
        match part.as_str() {
            "CTRL" | "CONTROL" => mods |= MOD_CONTROL,
            "ALT" => mods |= MOD_ALT,
            "SHIFT" => mods |= MOD_SHIFT,
            "WIN" | "WINDOWS" | "META" => mods |= MOD_WIN,
            k if k.len() == 1 => {
                let c = k.chars().next().unwrap();
                vk = Some(match c {
                    'A'..='Z' => c as u32,
                    '0'..='9' => c as u32,
                    _ => return None,
                });
            }
            _ => return None,
        }
    }
    match vk {
        Some(v) if mods != 0 => Some((mods | MOD_NOREPEAT, v)),
        _ => None,
    }
}

/// Effective bindings: the user combo (if it parses) plus ALWAYS.
pub fn bindings(user: &str) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    if let Some(b) = parse(user) {
        out.push(b);
    }
    for a in ALWAYS {
        if let Some(b) = parse(a) {
            if !out.contains(&b) {
                out.push(b);
            }
        }
    }
    out
}

/// The chords registered for a window, each with the id it was registered under.
#[derive(Default)]
pub struct Registered(Vec<(i32, (u32, u32))>);

impl Registered {
    /// Brings the registrations in line with the user's binding. False while another
    /// app owns one of the chords: the caller tries again later.
    pub fn apply(&mut self, hwnd: HWND, user: &str) -> bool {
        let wanted = bindings(user);
        self.0.retain(|(id, chord)| {
            let keep = wanted.contains(chord);
            if !keep {
                let _ = unsafe { UnregisterHotKey(Some(hwnd), *id) };
            }
            keep
        });
        for chord in &wanted {
            if self.0.iter().any(|(_, have)| have == chord) {
                continue;
            }
            let id = (ID_BASE..).find(|id| self.0.iter().all(|(used, _)| used != id)).unwrap_or(ID_BASE);
            let (modifiers, key) = *chord;
            if unsafe { RegisterHotKey(Some(hwnd), id, HOT_KEY_MODIFIERS(modifiers), key) }.is_ok() {
                self.0.push((id, *chord));
            }
        }
        self.0.len() == wanted.len()
    }
}
