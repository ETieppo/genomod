use crate::core::theme;
use eframe::egui::{self, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui};

const SWITCH_WIDTH: f32 = 44.0;
const SWITCH_HEIGHT: f32 = 22.0;
const KNOB_INSET: f32 = 4.0;

pub fn toggle_switch(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) =
        ui.allocate_exact_size(egui::vec2(SWITCH_WIDTH, SWITCH_HEIGHT), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let progress = ui.ctx().animate_bool_responsive(response.id, *on);
        let track_color = theme::SURFACE_HOVER.lerp_to_gamma(theme::ACCENT, progress);
        let knob_color = theme::TEXT_MUTED.lerp_to_gamma(theme::BACKGROUND, progress);
        let outline = if response.hovered() {
            theme::ACCENT
        } else {
            theme::BORDER
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::ZERO,
            track_color,
            Stroke::new(1.0, outline),
            StrokeKind::Inside,
        );
        let knob_size = rect.height() - KNOB_INSET * 2.0;
        let knob_left = egui::lerp(
            (rect.left() + KNOB_INSET)..=(rect.right() - KNOB_INSET - knob_size),
            progress,
        );
        let knob = egui::Rect::from_min_size(
            egui::pos2(knob_left, rect.top() + KNOB_INSET),
            egui::vec2(knob_size, knob_size),
        );
        painter.rect_filled(knob, CornerRadius::ZERO, knob_color);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
