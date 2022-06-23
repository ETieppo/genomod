use crate::core::theme;
use eframe::egui::{
    self, Align2, CornerRadius, Margin, Response, Stroke, StrokeKind, TextStyle, Ui,
};

pub fn text_input(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    font: TextStyle,
    width: f32,
) -> Response {
    let frame = egui::Frame::new()
        .fill(theme::BACKGROUND)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .inner_margin(Margin::symmetric(8, 0));
    let response = ui.add(
        egui::TextEdit::singleline(text)
            .hint_text(hint)
            .font(font)
            .frame(frame)
            .min_size(egui::vec2(0.0, theme::CONTROL_HEIGHT))
            .align(Align2::LEFT_CENTER)
            .desired_width(width),
    );
    if response.has_focus() || response.hovered() {
        ui.painter().rect_stroke(
            response.rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, theme::ACCENT),
            StrokeKind::Inside,
        );
    }
    response
}
