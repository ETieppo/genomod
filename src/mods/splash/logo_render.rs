use crate::core::theme;
use crate::mods::splash::gear::{GEAR_STROKE_WIDTH, gear_outline};
use eframe::egui::epaint::{PathShape, PathStroke};
use eframe::egui::{Color32, Painter, Pos2, Rect, TextureHandle};

const GEAR_ALPHA: f32 = 0.92;
const GEAR_RED: [f32; 6] = [5.719, -5.573, 6.983, 10.202, -8.169, -10.194];
const GEAR_GREEN: [f32; 6] = [68.562, -56.099, 36.591, 523.426, -195.776, -112.264];
const GEAR_BLUE: [f32; 6] = [154.759, -9.339, -8.907, 230.64, -59.117, -20.745];

pub fn paint_logo(
    painter: &Painter,
    rect: Rect,
    ribbon: &TextureHandle,
    gear_rotation: f32,
    opacity: f32,
) {
    let full_texture = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(
        ribbon.id(),
        rect,
        full_texture,
        Color32::WHITE.gamma_multiply(opacity),
    );
    let points = gear_outline(gear_rotation)
        .into_iter()
        .map(|point| rect.min + point.to_vec2() * rect.width())
        .collect();
    painter.add(PathShape::line(
        points,
        PathStroke::new_uv(GEAR_STROKE_WIDTH * rect.width(), move |_, position| {
            gear_color(rect, position, opacity)
        }),
    ));
}

fn gear_color(rect: Rect, position: Pos2, opacity: f32) -> Color32 {
    let unit = (position - rect.min) / rect.width();
    let terms = [
        1.0,
        unit.x,
        unit.y,
        unit.x * unit.x,
        unit.x * unit.y,
        unit.y * unit.y,
    ];
    let channel = |coefficients: [f32; 6]| {
        coefficients
            .iter()
            .zip(terms)
            .map(|(coefficient, term)| coefficient * term)
            .sum::<f32>()
            .clamp(0.0, 255.0) as u8
    };
    let fitted = Color32::from_rgb(channel(GEAR_RED), channel(GEAR_GREEN), channel(GEAR_BLUE));
    theme::BACKGROUND
        .lerp_to_gamma(fitted, GEAR_ALPHA)
        .gamma_multiply(opacity)
}
