//! The tray's context menu, drawn in the app's own palette.
//!
//! Win32's `TrackPopupMenu` paints the system's light menu whatever the app looks
//! like (issue #5: a white menu beside the dark studio). This borderless popup
//! paints the look the studio draws with instead: the background from
//! `Palette.card_bg` over the theme ground, the palette's text colours and font,
//! and the hovered row filled with the accent. The resident stub owns the one
//! tray icon, so it also owns this menu.

#![allow(unsafe_op_in_unsafe_fn)]

use std::cell::RefCell;
use std::mem::size_of;

use crate::gpui::Hsla;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateRoundRectRgn, CreateSolidBrush, DeleteObject, DrawTextW,
    EndPaint, FillRect, FillRgn, FrameRgn, GetDC, GetMonitorInfoW, GetTextExtentPoint32W,
    InvalidateRect, MonitorFromPoint, ReleaseDC, SelectObject, SetBkMode, SetTextColor,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_END_ELLIPSIS,
    DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForSystem, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_DOWN, VK_END,
    VK_ESCAPE, VK_HOME, VK_LBUTTON, VK_RETURN, VK_RBUTTON, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, PeekMessageW, RegisterClassW,
    SetForegroundWindow, SetWindowPos, ShowWindow, TranslateMessage, CS_DROPSHADOW, HWND_TOPMOST,
    MSG, PM_REMOVE, SW_SHOWNORMAL, SWP_NOACTIVATE, WA_INACTIVE, WM_ACTIVATE, WM_DESTROY,
    WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONDOWN, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const CLASS_NAME: &str = "RustyWallpaperTrayMenu";
/// `WM_MOUSELEAVE`, absent from the windows-rs metadata for user32 messages.
const WM_MOUSELEAVE: u32 = 0x02A3;

/// One menu row or a separator between groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Item {
        id: u32,
        label: String,
        shortcut: String,
        enabled: bool,
    },
    Separator,
}

impl Entry {
    pub fn item(id: u32, label: &str, shortcut: &str) -> Self {
        Entry::Item {
            id,
            label: label.to_string(),
            shortcut: shortcut.to_string(),
            enabled: true,
        }
    }
}

/// The colours and type the menu is drawn with, resolved from the app's palette.
#[derive(Clone, Debug)]
pub struct Style {
    pub bg: u32,
    pub border: u32,
    pub text: u32,
    pub text_secondary: u32,
    pub disabled: u32,
    pub accent: u32,
    pub accent_text: u32,
    pub divider: u32,
    pub font_family: String,
    pub text_px: f32,
}

/// `c` over an opaque `base`, as 0xRRGGBB. The palette's surfaces are washes; the
/// popup paints on top of the desktop, so every colour is resolved opaque first.
fn over(c: Hsla, base: u32) -> u32 {
    let rgb = c.to_rgb();
    let a = rgb.a.clamp(0.0, 1.0);
    let ch = |src: f32, shift: u32| -> u32 {
        let dst = ((base >> shift) & 0xFF) as f32;
        ((src * 255.0 * a + dst * (1.0 - a)).round().clamp(0.0, 255.0) as u32) << shift
    };
    ch(rgb.r, 16) | ch(rgb.g, 8) | ch(rgb.b, 0)
}

/// The resolved look as the menu paints it.
pub fn style_from(r: &crate::look_file::Resolved) -> Style {
    let p = &r.palette;
    let ground = if p.dark { 0x202020 } else { 0xF3F3F3 };
    let under = over(p.window_bg, ground);
    let bg = over(p.card_bg, under);
    let accent = over(p.accent, bg);
    let build = litewall_win::session::windows_build();
    let family = r
        .font_family
        .clone()
        .filter(|f| !f.trim().is_empty())
        .unwrap_or_else(|| {
            if build >= 22621 {
                "Segoe UI Variable Text".to_string()
            } else {
                "Segoe UI".to_string()
            }
        });
    Style {
        bg,
        border: over(p.border, bg),
        text: over(p.text, bg),
        text_secondary: over(p.text_secondary, bg),
        disabled: over(p.text_tertiary, bg),
        accent,
        accent_text: over(p.accent_text, accent),
        divider: over(p.divider, bg),
        font_family: family,
        text_px: 13.0 * (f32::from(r.text_percent.unwrap_or(100)) / 100.0),
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn colorref(c: u32) -> COLORREF {
    COLORREF(((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF))
}

struct Row {
    top: i32,
    bottom: i32,
    label_left: i32,
    label_right: i32,
    shortcut_left: i32,
    shortcut_right: i32,
}

#[derive(Default)]
struct MenuState {
    style: Option<Style>,
    entries: Vec<Entry>,
    rows: Vec<Row>,
    width: i32,
    font: isize,
    dpi: u32,
    hover: Option<usize>,
    result: Option<u32>,
    finished: bool,
    activated: bool,
    leave_tracked: bool,
}

thread_local! {
    static STATE: RefCell<MenuState> = RefCell::new(MenuState::default());
}

fn scale(dpi: u32, px: f32) -> i32 {
    (px * dpi as f32 / 96.0).round() as i32
}

/// Shows the menu at the cursor and returns the chosen item's id, or `None` when
/// dismissed (Esc, click outside, focus lost). Blocks until the popup closes.
pub fn show(style: Style, entries: Vec<Entry>) -> Option<u32> {
    unsafe { show_inner(style, entries) }
}

unsafe fn show_inner(style: Style, entries: Vec<Entry>) -> Option<u32> {
    if entries.is_empty() {
        return None;
    }
    let hinstance: HINSTANCE = GetModuleHandleW(None)
        .map(|m| HINSTANCE(m.0))
        .unwrap_or_default();
    let class = wide(CLASS_NAME);
    let wc = WNDCLASSW {
        style: CS_DROPSHADOW,
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class.as_ptr()),
        ..Default::default()
    };
    // RegisterClassW failing with ERROR_CLASS_ALREADY_EXISTS is the second menu.
    let _ = RegisterClassW(&wc);

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
    let mut dpi_x = 0u32;
    let mut dpi_y = 0u32;
    let dpi = match GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) {
        Ok(()) if dpi_x >= 96 => dpi_x,
        _ => GetDpiForSystem().max(96),
    };

    let s = |px: f32| -> i32 { scale(dpi, px) };
    let pad_x = s(10.0);
    let pad_y = s(6.0);
    let row_h = s(32.0);
    let sep_h = s(9.0);
    let text_inset = s(11.0);
    let shortcut_gap = s(22.0);

    let font_px = (style.text_px * dpi as f32 / 96.0).round().max(9.0) as i32;
    let face = wide(&style.font_family);
    let font = CreateFontW(
        -font_px,
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        u32::from(DEFAULT_PITCH.0),
        PCWSTR(face.as_ptr()),
    );
    if font.0.is_null() {
        return None;
    }

    // Measure with the menu font on the screen DC.
    let measure_dc = GetDC(None);
    let old = SelectObject(measure_dc, windows::Win32::Graphics::Gdi::HGDIOBJ(font.0));
    let text_width = |text: &str| -> i32 {
        if text.is_empty() {
            return 0;
        }
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        let _ = GetTextExtentPoint32W(measure_dc, &units, &mut size);
        size.cx
    };
    let mut shortcut_w = 0i32;
    let mut item_w = 0i32;
    for entry in &entries {
        if let Entry::Item {
            label, shortcut, ..
        } = entry
        {
            let sw = text_width(shortcut);
            shortcut_w = shortcut_w.max(sw);
            item_w = item_w.max(text_width(label) + if sw > 0 { sw + shortcut_gap } else { 0 });
        }
    }
    let _ = SelectObject(measure_dc, old);
    let _ = ReleaseDC(None, measure_dc);

    let width = (item_w + 2 * (text_inset + pad_x)).max(s(220.0));
    let mut rows: Vec<Row> = Vec::with_capacity(entries.len());
    let mut y = pad_y;
    for entry in &entries {
        match entry {
            Entry::Item { shortcut, .. } => {
                let has_shortcut = !shortcut.is_empty();
                rows.push(Row {
                    top: y,
                    bottom: y + row_h,
                    label_left: text_inset,
                    label_right: width - text_inset - if has_shortcut { shortcut_w + shortcut_gap } else { 0 },
                    shortcut_left: width - text_inset - shortcut_w,
                    shortcut_right: width - text_inset,
                });
                y += row_h;
            }
            Entry::Separator => {
                rows.push(Row {
                    top: y,
                    bottom: y + sep_h,
                    label_left: 0,
                    label_right: 0,
                    shortcut_left: 0,
                    shortcut_right: 0,
                });
                y += sep_h;
            }
        }
    }
    let height = y + pad_y;

    let hwnd = match CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        PCWSTR(class.as_ptr()),
        PCWSTR(class.as_ptr()),
        WS_POPUP,
        0,
        0,
        width,
        height,
        None,
        None,
        Some(hinstance),
        None,
    ) {
        Ok(h) => h,
        Err(_) => {
            let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(font.0));
            return None;
        }
    };

    // Bottom-right corner at the cursor, kept inside the monitor's work area.
    let mut x = pt.x - width;
    let mut y_pos = pt.y - height;
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(monitor, &mut mi).as_bool() {
        let work = mi.rcWork;
        x = x.clamp(work.left, (work.right - width).max(work.left));
        y_pos = y_pos.clamp(work.top, (work.bottom - height).max(work.top));
    }

    STATE.with(|cell| {
        *cell.borrow_mut() = MenuState {
            style: Some(style),
            entries,
            rows,
            width,
            font: font.0 as isize,
            dpi,
            hover: None,
            result: None,
            finished: false,
            activated: false,
            leave_tracked: false,
        };
    });

    let _ = SetWindowPos(
        hwnd,
        Some(HWND_TOPMOST),
        x,
        y_pos,
        width,
        height,
        SWP_NOACTIVATE,
    );
    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
    // Take the foreground so keys/Enter/Esc reach the popup; a tray click's
    // message-only owner is not the foreground window, so lend our input queue
    // to whoever is (the AttachThreadInput trick TrackPopupMenu users need too).
    let fg = GetForegroundWindow();
    let fg_thread = if fg.0.is_null() {
        0
    } else {
        GetWindowThreadProcessId(fg, None)
    };
    let me = GetCurrentThreadId();
    let attached = fg_thread != 0
        && fg_thread != me
        && AttachThreadInput(me, fg_thread, true).as_bool();
    let _ = SetForegroundWindow(hwnd);
    let _ = SetFocus(Some(hwnd));
    if attached {
        let _ = AttachThreadInput(me, fg_thread, false);
    }

    // Message pump: a popup can miss focus (another app holds the foreground
    // lock), so a poll also watches the mouse buttons and Esc globally and
    // dismisses on a click outside the menu or on Esc either way.
    let mut prev_left = button_down(VK_LBUTTON.0);
    let mut prev_right = button_down(VK_RBUTTON.0);
    let mut prev_esc = button_down(VK_ESCAPE.0);
    let mut msg = MSG::default();
    loop {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if STATE.with(|c| c.borrow().finished) {
            break;
        }
        let left = button_down(VK_LBUTTON.0);
        let right = button_down(VK_RBUTTON.0);
        let esc = button_down(VK_ESCAPE.0);
        let click_new = (left && !prev_left) || (right && !prev_right);
        prev_left = left;
        prev_right = right;
        let escape_new = esc && !prev_esc;
        prev_esc = esc;
        if escape_new {
            finish(hwnd, None);
            continue;
        }
        if click_new && !cursor_in_window(hwnd) {
            finish(hwnd, None);
            continue;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }

    let (result, font) = STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        let result = st.result;
        st.result = None;
        st.finished = false;
        st.style = None;
        st.entries.clear();
        st.rows.clear();
        (result, st.font)
    });
    STATE.with(|cell| cell.borrow_mut().font = 0);
    if font != 0 {
        let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(font as *mut core::ffi::c_void));
    }
    result
}

fn button_down(vk: u16) -> bool {
    (unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000) != 0
}

unsafe fn cursor_in_window(hwnd: HWND) -> bool {
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let mut rc = RECT::default();
    let _ = GetWindowRect(hwnd, &mut rc);
    pt.x >= rc.left && pt.x < rc.right && pt.y >= rc.top && pt.y < rc.bottom
}

unsafe fn finish(hwnd: HWND, result: Option<u32>) {
    let already = STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if st.finished {
            return true;
        }
        st.result = result;
        st.finished = true;
        false
    });
    if !already {
        let _ = DestroyWindow(hwnd);
    }
}

fn row_at(state: &MenuState, y: i32) -> Option<usize> {
    state
        .rows
        .iter()
        .position(|row| y >= row.top && y < row.bottom)
        .filter(|index| matches!(state.entries.get(*index), Some(Entry::Item { .. })))
}

fn choose(state: &MenuState, index: Option<usize>) -> Option<u32> {
    let index = index?;
    match state.entries.get(index) {
        Some(Entry::Item { id, enabled: true, .. }) => Some(*id),
        _ => None,
    }
}

fn move_hover(state: &MenuState, delta: i32) -> Option<usize> {
    let count = state.entries.len() as i32;
    if count == 0 {
        return None;
    }
    let start = state.hover.map_or(if delta > 0 { -1 } else { count }, |i| i as i32);
    let mut at = start;
    for _ in 0..count {
        at = (at + delta).rem_euclid(count);
        if matches!(
            state.entries.get(at as usize),
            Some(Entry::Item { enabled: true, .. })
        ) {
            return Some(at as usize);
        }
    }
    None
}

fn edge_hover(state: &MenuState, from_start: bool) -> Option<usize> {
    let count = state.entries.len();
    let indexes: Box<dyn Iterator<Item = usize>> = if from_start {
        Box::new(0..count)
    } else {
        Box::new((0..count).rev())
    };
    indexes.into_iter().find(|index| {
        matches!(
            state.entries.get(*index),
            Some(Entry::Item { enabled: true, .. })
        )
    })
}

unsafe fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    STATE.with(|cell| {
        let st = cell.borrow();
        let Some(style) = st.style.as_ref() else {
            return;
        };
        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);
        let bg_brush = CreateSolidBrush(colorref(style.bg));
        FillRect(hdc, &client, bg_brush);
        let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(bg_brush.0));

        // Rounded outline, 1px inside the edge.
        let radius = scale(st.dpi, 8.0);
        let border_rgn = CreateRoundRectRgn(
            client.left + 1,
            client.top + 1,
            client.right,
            client.bottom,
            radius * 2,
            radius * 2,
        );
        let border_brush = CreateSolidBrush(colorref(style.border));
        let _ = FrameRgn(hdc, border_rgn, border_brush, 1, 1);
        let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(border_rgn.0));
        let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(border_brush.0));

        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SelectObject(hdc, windows::Win32::Graphics::Gdi::HGDIOBJ(st.font as *mut core::ffi::c_void));
        let pad_x = scale(st.dpi, 4.0);
        for (index, entry) in st.entries.iter().enumerate() {
            let Some(row) = st.rows.get(index) else {
                continue;
            };
            match entry {
                Entry::Separator => {
                    let line_y = (row.top + row.bottom) / 2;
                    let line = RECT {
                        left: scale(st.dpi, 10.0),
                        top: line_y,
                        right: st.width - scale(st.dpi, 10.0),
                        bottom: line_y + 1,
                    };
                    let brush = CreateSolidBrush(colorref(style.divider));
                    FillRect(hdc, &line, brush);
                    let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(brush.0));
                }
                Entry::Item {
                    label,
                    shortcut,
                    enabled,
                    ..
                } => {
                    let hovered = st.hover == Some(index) && *enabled;
                    let (fg, shortcut_fg) = if hovered {
                        let pill = CreateRoundRectRgn(
                            client.left + pad_x,
                            row.top + scale(st.dpi, 2.0),
                            st.width - pad_x,
                            row.bottom - scale(st.dpi, 2.0),
                            radius * 2,
                            radius * 2,
                        );
                        let brush = CreateSolidBrush(colorref(style.accent));
                        let _ = FillRgn(hdc, pill, brush);
                        let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(pill.0));
                        let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(brush.0));
                        (style.accent_text, style.accent_text)
                    } else if *enabled {
                        (style.text, style.text_secondary)
                    } else {
                        (style.disabled, style.disabled)
                    };
                    let _ = SetTextColor(hdc, colorref(fg));
                    let mut label_rect = RECT {
                        left: row.label_left,
                        top: row.top,
                        right: row.label_right,
                        bottom: row.bottom,
                    };
                    let mut label_units: Vec<u16> = label.encode_utf16().collect();
                    DrawTextW(
                        hdc,
                        &mut label_units,
                        &mut label_rect,
                        DT_SINGLELINE | DT_VCENTER | DT_LEFT | DT_NOPREFIX | DT_END_ELLIPSIS,
                    );
                    if !shortcut.is_empty() {
                        let _ = SetTextColor(hdc, colorref(shortcut_fg));
                        let mut shortcut_rect = RECT {
                            left: row.shortcut_left,
                            top: row.top,
                            right: row.shortcut_right,
                            bottom: row.bottom,
                        };
                        let mut shortcut_units: Vec<u16> = shortcut.encode_utf16().collect();
                        let _ = windows::Win32::Graphics::Gdi::DrawTextW(
                            hdc,
                            &mut shortcut_units,
                            &mut shortcut_rect,
                            DT_SINGLELINE | DT_VCENTER | DT_RIGHT | DT_NOPREFIX,
                        );
                    }
                }
            }
        }
    });
    let _ = EndPaint(hwnd, &ps);
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let active = (wparam.0 as u32 & 0xFFFF) != WA_INACTIVE;
            let dismiss = STATE.with(|cell| {
                let mut st = cell.borrow_mut();
                if active {
                    st.activated = true;
                    false
                } else {
                    st.activated
                }
            });
            if dismiss {
                finish(hwnd, None);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let (changed, track) = STATE.with(|cell| {
                let mut st = cell.borrow_mut();
                if !st.leave_tracked {
                    st.leave_tracked = true;
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut t);
                }
                let hit = row_at(&st, y);
                let changed = hit != st.hover;
                st.hover = hit;
                (changed, st.leave_tracked)
            });
            let _ = track;
            if changed {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            let changed = STATE.with(|cell| {
                let mut st = cell.borrow_mut();
                st.leave_tracked = false;
                let changed = st.hover.is_some();
                st.hover = None;
                changed
            });
            if changed {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let index = STATE.with(|cell| row_at(&cell.borrow(), ((lparam.0 >> 16) & 0xFFFF) as i16 as i32));
            let chosen = STATE.with(|cell| choose(&cell.borrow(), index));
            if let Some(id) = chosen {
                finish(hwnd, Some(id));
            }
            LRESULT(0)
        }
        WM_RBUTTONDOWN => {
            if !cursor_in_window(hwnd) {
                finish(hwnd, None);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let key = wparam.0 as u32;
            match key {
                k if k == u32::from(VK_ESCAPE.0) => {
                    finish(hwnd, None);
                }
                k if k == u32::from(VK_RETURN.0) => {
                    let chosen = STATE.with(|cell| {
                        let st = cell.borrow();
                        choose(&st, st.hover)
                    });
                    if chosen.is_some() {
                        finish(hwnd, chosen);
                    }
                }
                k if k == u32::from(VK_DOWN.0) => {
                    let next = STATE.with(|cell| {
                        let mut st = cell.borrow_mut();
                        st.hover = move_hover(&st, 1);
                        st.hover
                    });
                    let _ = next;
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                k if k == u32::from(VK_UP.0) => {
                    let _ = STATE.with(|cell| {
                        let mut st = cell.borrow_mut();
                        st.hover = move_hover(&st, -1);
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                k if k == u32::from(VK_HOME.0) => {
                    let _ = STATE.with(|cell| {
                        let mut st = cell.borrow_mut();
                        st.hover = edge_hover(&st, true);
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                k if k == u32::from(VK_END.0) => {
                    let _ = STATE.with(|cell| {
                        let mut st = cell.borrow_mut();
                        st.hover = edge_hover(&st, false);
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            STATE.with(|cell| {
                let mut st = cell.borrow_mut();
                st.finished = true;
            });
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
