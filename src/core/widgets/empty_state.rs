use eframe::egui::RichText;
use eframe::egui::Ui;

use crate::core::theme;

pub fn empty_state(ui: &mut Ui, glyph: &str, title: &str, hint: &str) {
	ui.vertical_centered(|ui| {
		ui.add_space(48.0);
		ui.label(RichText::new(glyph).size(40.0).color(theme::TEXT_MUTED));
		ui.add_space(6.0);
		ui.label(RichText::new(title).size(17.0).strong());
		ui.label(RichText::new(hint).color(theme::TEXT_MUTED));
	});
}
