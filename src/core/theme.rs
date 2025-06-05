use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, TextStyle};

pub const BACKGROUND: Color32 = Color32::from_rgb(14, 15, 19);
pub const SURFACE: Color32 = Color32::from_rgb(21, 23, 29);
pub const SURFACE_RAISED: Color32 = Color32::from_rgb(29, 32, 40);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(38, 42, 52);
pub const BORDER: Color32 = Color32::from_rgb(44, 48, 60);
pub const TEXT: Color32 = Color32::from_rgb(232, 236, 242);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(136, 144, 160);
pub const ACCENT: Color32 = Color32::from_rgb(45, 212, 191);
pub const WARNING: Color32 = Color32::from_rgb(242, 186, 82);
pub const DANGER: Color32 = Color32::from_rgb(239, 94, 94);
pub const CONTROL_HEIGHT: f32 = 30.0;
pub const SPACING: f32 = 12.0;
pub const LINE_GAP: f32 = 2.0;

pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(22.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(14.5, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(14.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(11.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(12.5, FontFamily::Monospace),
            ),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = CONTROL_HEIGHT;
        style.interaction.selectable_labels = false;
        let visuals = &mut style.visuals;
        visuals.dark_mode = true;
        visuals.override_text_color = Some(TEXT);
        visuals.panel_fill = BACKGROUND;
        visuals.window_fill = SURFACE;
        visuals.window_stroke = Stroke::new(1.0, BORDER);
        visuals.window_corner_radius = CornerRadius::ZERO;
        visuals.menu_corner_radius = CornerRadius::ZERO;
        visuals.extreme_bg_color = BACKGROUND;
        visuals.faint_bg_color = SURFACE;
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.hyperlink_color = ACCENT;
        visuals.text_cursor.stroke = Stroke::new(2.0, ACCENT);
        for (widget, fill) in [
            (&mut visuals.widgets.noninteractive, SURFACE),
            (&mut visuals.widgets.inactive, SURFACE_RAISED),
            (&mut visuals.widgets.hovered, SURFACE_HOVER),
            (&mut visuals.widgets.active, SURFACE_HOVER),
            (&mut visuals.widgets.open, SURFACE_HOVER),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.corner_radius = CornerRadius::ZERO;
            widget.expansion = 0.0;
            widget.fg_stroke = Stroke::new(1.0, TEXT);
        }
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_MUTED);
    });
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .inner_margin(Margin::symmetric(16, 12))
}

pub fn selectable_frame(is_selected: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(if is_selected { SURFACE_RAISED } else { SURFACE })
        .stroke(Stroke::new(1.0, if is_selected { ACCENT } else { BORDER }))
        .inner_margin(Margin::symmetric(12, 10))
}

pub fn panel_frame(fill: Color32) -> egui::Frame {
    egui::Frame::new().fill(fill).inner_margin(Margin::same(16))
}

pub fn icon_label(icon: &str, text: &str) -> String {
    format!("{icon}  {text}")
}

pub fn highlighted_button(text: impl Into<String>) -> egui::Button<'static> {
    solid_button(text.into(), ACCENT)
}

pub fn danger_button(text: impl Into<String>) -> egui::Button<'static> {
    solid_button(text.into(), DANGER)
}

pub fn muted_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.into()).strong().color(TEXT_MUTED))
}

fn solid_button(text: String, fill: Color32) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).strong().color(Color32::WHITE))
        .fill(fill)
        .stroke(Stroke::new(1.0, fill))
}
