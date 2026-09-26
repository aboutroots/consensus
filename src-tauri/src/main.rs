// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // GNOME's overlay scrollbars hide until scrolling and ignore the app's scrollbar styling; this
    // app wants a permanently visible scrollbar. Must be set before GTK starts. A value the user
    // set explicitly is left alone.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GTK_OVERLAY_SCROLLING").is_none() {
        std::env::set_var("GTK_OVERLAY_SCROLLING", "0");
    }
    consensus_lib::run()
}
