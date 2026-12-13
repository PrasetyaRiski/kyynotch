#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod theme;

use app::KyynotchApp;

fn main() -> eframe::Result {
    // winit cannot keep a native Wayland surface always-on-top or pin it to
    // the top edge. XWayland supports both, so default to X11 on Linux.
    // Set KYYNOTCH_WAYLAND=1 to test the native Wayland path.
    #[cfg(target_os = "linux")]
    if std::env::var_os("KYYNOTCH_WAYLAND").is_none() {
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::remove_var("WAYLAND_SOCKET");
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Kyynotch")
            .with_inner_size([260.0, 34.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_taskbar(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_active(true),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Kyynotch",
        options,
        Box::new(|cc| Ok(Box::new(KyynotchApp::new(cc)))),
    )
}
