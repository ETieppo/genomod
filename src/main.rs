mod app;
mod core;
mod mods;

use app::GenoModApp;
use eframe::egui;

const APP_NAME: &str = "Geno Mod";

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_app_id("genmod")
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([920.0, 600.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|creation_context| Ok(Box::new(GenoModApp::new(&creation_context.egui_ctx)))),
    )
}
