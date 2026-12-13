use eframe::egui::Color32;
use eframe::egui::RichText;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::{self};

use crate::core::theme;

pub fn selectable_card(
	ui: &mut Ui,
	is_selected: bool,
	title: &str,
	subtitle: &str,
	subtitle_color: Color32,
) -> bool {
	theme::selectable_frame(is_selected)
		.show(ui, |ui| {
			ui.set_width(ui.available_width());
			ui.spacing_mut().item_spacing.y = theme::LINE_GAP;
			ui.add(egui::Label::new(RichText::new(title).strong()).truncate());
			ui.add(
				egui::Label::new(RichText::new(subtitle).small().color(subtitle_color))
					.truncate(),
			);
		})
		.response
		.interact(Sense::click())
		.on_hover_cursor(egui::CursorIcon::PointingHand)
		.clicked()
}
