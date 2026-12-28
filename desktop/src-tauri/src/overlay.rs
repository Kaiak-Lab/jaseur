//! The bubble at the bottom right of the screen. It must never take the focus:
//! the text is pasted into whatever window the person was typing in.
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow};

const WIDTH: f64 = 460.0; // same as the "overlay" window in tauri.conf.json
const HEIGHT: f64 = 150.0;
const MARGIN: f64 = 8.0;

/// Bottom right of the screen the mouse is on, above the taskbar.
fn place(window: &WebviewWindow) {
    let monitor = window
        .cursor_position()
        .ok()
        .and_then(|p| window.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| window.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else { return };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let x = area.position.x + area.size.width as i32 - ((WIDTH + MARGIN) * scale) as i32;
    let y = area.position.y + area.size.height as i32 - ((HEIGHT + MARGIN) * scale) as i32;
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

/// Tauri's `show()` activates the window on Windows, so ask Windows directly.
#[cfg(windows)]
fn set_visible(window: &WebviewWindow, visible: bool) {
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(window: *mut std::ffi::c_void, command: i32) -> i32;
    }
    const SW_HIDE: i32 = 0;
    const SW_SHOWNOACTIVATE: i32 = 4;
    if let Ok(handle) = window.hwnd() {
        unsafe { ShowWindow(handle.0 as _, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
    }
}

#[cfg(not(windows))]
fn set_visible(window: &WebviewWindow, visible: bool) {
    let _ = if visible { window.show() } else { window.hide() };
}

/// Clicks go through the bubble to whatever is behind it.
pub fn setup(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.set_ignore_cursor_events(true);
    }
}

pub fn show(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window("overlay") {
            place(&window);
            set_visible(&window, true);
        }
    });
}

pub fn hide(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window("overlay") {
            set_visible(&window, false);
        }
    });
}
