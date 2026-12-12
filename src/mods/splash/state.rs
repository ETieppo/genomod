use eframe::egui::TextureHandle;

#[derive(Default)]
pub struct SplashStateProps {
    pub started_at: Option<f64>,
    pub logo: Option<TextureHandle>,
    pub is_finished: bool,
}
