use crate::APP_NAME;
use crate::core::session::SessionProps;
use crate::core::theme;
use crate::mods::splash::service::{LOGO_PNG, decode_logo, frame_at, skipped_start};
use crate::mods::splash::splash_frame_props::SplashFrameProps;
use crate::mods::splash::state::SplashStateProps;
use eframe::egui::{
    self, Align2, Color32, FontId, Id, Order, Pos2, Rect, Sense, TextureOptions, Ui, Vec2,
};

const LOGO_SCREEN_FRACTION: f32 = 0.32;
const LOGO_MAX_SIZE: f32 = 260.0;
const TITLE_SIZE: f32 = 30.0;
const TITLE_GAP: f32 = 22.0;
const ACCENT_WIDTH: f32 = 180.0;
const ACCENT_HEIGHT: f32 = 3.0;
const ACCENT_GAP: f32 = 16.0;

pub fn render(ctx: &egui::Context, session: &mut SessionProps, state: &mut SplashStateProps) {
    if state.is_finished {
        return;
    }
    let now = ctx.input(|input| input.time);
    let started_at = *state.started_at.get_or_insert(now);
    if is_skip_requested(ctx) {
        state.started_at = Some(skipped_start(started_at, now));
    }
    let elapsed = (now - state.started_at.unwrap_or(now)) as f32;
    let Some(frame) = frame_at(elapsed) else {
        state.is_finished = true;
        state.logo = None;
        return;
    };
    if state.logo.is_none() {
        state.logo = session
            .report(decode_logo(LOGO_PNG))
            .map(|image| ctx.load_texture("splash_logo", image, TextureOptions::LINEAR));
    }
    let screen = ctx.content_rect();
    egui::Area::new(Id::unique("splash"))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .constrain(false)
        .show(ctx, |ui| {
            ui.allocate_rect(screen, Sense::click());
            paint_frame(ui, screen, state, &frame);
        });
    ctx.request_repaint();
}

fn is_skip_requested(ctx: &egui::Context) -> bool {
    ctx.input(|input| {
        input.pointer.any_click()
            || input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
    })
}

fn paint_frame(ui: &Ui, screen: Rect, state: &SplashStateProps, frame: &SplashFrameProps) {
    let painter = ui.painter();
    let fade = frame.overlay_opacity;
    painter.rect_filled(screen, 0.0, theme::BACKGROUND.gamma_multiply(fade));
    let logo_size = (screen.width().min(screen.height()) * LOGO_SCREEN_FRACTION).min(LOGO_MAX_SIZE);
    let logo_center = screen.center() - Vec2::Y * (TITLE_SIZE + TITLE_GAP) * 0.5;
    if let Some(logo) = &state.logo {
        let rect = Rect::from_center_size(logo_center, Vec2::splat(logo_size * frame.logo_scale));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(
            logo.id(),
            rect,
            uv,
            Color32::WHITE.gamma_multiply(frame.logo_opacity * fade),
        );
    }
    let title_top = logo_center.y + logo_size * 0.5 + TITLE_GAP + frame.title_offset;
    painter.text(
        Pos2::new(screen.center().x, title_top),
        Align2::CENTER_TOP,
        APP_NAME,
        FontId::proportional(TITLE_SIZE),
        theme::TEXT.gamma_multiply(frame.title_opacity * fade),
    );
    let accent_top = title_top + TITLE_SIZE + ACCENT_GAP;
    let accent_width = ACCENT_WIDTH * frame.accent_progress;
    painter.rect_filled(
        Rect::from_center_size(
            Pos2::new(screen.center().x, accent_top),
            Vec2::new(accent_width, ACCENT_HEIGHT),
        ),
        0.0,
        theme::ACCENT.gamma_multiply(fade),
    );
}
