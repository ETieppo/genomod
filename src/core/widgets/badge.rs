use eframe::egui::Color32;
use eframe::egui::Margin;
use eframe::egui::RichText;
use eframe::egui::Ui;
use eframe::egui::{
	self,
};

const BADGE_FILL_OPACITY: f32 = 0.16;

pub fn badge(ui: &mut Ui, text: &str, color: Color32) {
	egui::Frame::new()
		.fill(color.gamma_multiply(BADGE_FILL_OPACITY))
		.inner_margin(Margin::symmetric(7, 2))
		.show(ui, |ui| {
			ui.label(RichText::new(text).small().strong().color(color));
		});
}
