use eframe::egui::{self, Align, FontId, Layout, Ui};

pub fn text_stack_height(ui: &Ui, fonts: &[FontId], line_gap: f32) -> f32 {
    let lines_height = ui.ctx().fonts_mut(|font_view| {
        fonts
            .iter()
            .map(|font| font_view.row_height(font))
            .sum::<f32>()
    });
    lines_height + line_gap * fonts.len().saturating_sub(1) as f32
}

pub fn centered_row<LeftResult, RightResult>(
    ui: &mut Ui,
    height: f32,
    add_right: impl FnOnce(&mut Ui) -> RightResult,
    add_left: impl FnOnce(&mut Ui) -> LeftResult,
) -> (LeftResult, RightResult) {
    let row_size = egui::vec2(ui.available_width(), height);
    ui.allocate_ui_with_layout(row_size, Layout::right_to_left(Align::Center), |ui| {
        let right = add_right(ui);
        let left = ui
            .with_layout(Layout::left_to_right(Align::Center), add_left)
            .inner;
        (left, right)
    })
    .inner
}
