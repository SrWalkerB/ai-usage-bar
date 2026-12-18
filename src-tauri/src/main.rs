// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Wayland doesn't let apps position their own windows; under XWayland the
    // popup can be placed under the tray icon in GNOME's top bar.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GDK_BACKEND").is_none() {
        // SAFETY: single-threaded at this point, before Tauri starts.
        unsafe { std::env::set_var("GDK_BACKEND", "x11") };
    }
    ai_usage_lib::run()
}
