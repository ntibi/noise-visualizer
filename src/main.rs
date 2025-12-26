#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

#[cfg(not(target_arch = "wasm32"))]
mod app;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    use app::NoiseApp;
    use eframe::egui;

    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1024.0, 768.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Noise Visualizer",
        options,
        Box::new(|_cc| Ok(Box::new(NoiseApp::default()))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}
