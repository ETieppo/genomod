use eframe::egui::Align2;
use eframe::egui::FontId;
use eframe::egui::Id;
use eframe::egui::Order;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::TextureOptions;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::{self};

use crate::APP_NAME;
use crate::core::session::SessionProps;
use crate::core::theme;
use crate::mods::splash::logo_render::paint_logo;
use crate::mods::splash::service::LOGO_PNG;
use crate::mods::splash::service::decode_logo;
use crate::mods::splash::service::erase_gear_ring;
use crate::mods::splash::service::frame_at;
use crate::mods::splash::service::skipped_start;
use crate::mods::splash::splash_frame_props::SplashFrameProps;
use crate::mods::splash::state::SplashStateProps;

const LOGO_SCREEN_FRACTION: f32 = 0.32;
const LOGO_MAX_SIZE: f32 = 260.0;
const TITLE_SIZE: f32 = 30.0;
const TITLE_GAP: f32 = 22.0;

pub fn render(
	ctx: &egui::Context,
	session: &mut SessionProps,
	state: &mut SplashStateProps,
) {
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
		state.logo = session.report(decode_logo(LOGO_PNG)).map(|mut image| {
			erase_gear_ring(&mut image);
			ctx.load_texture("splash_logo", image, TextureOptions::LINEAR)
		});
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

fn paint_frame(
	ui: &Ui,
	screen: Rect,
	state: &SplashStateProps,
	frame: &SplashFrameProps,
) {
	let painter = ui.painter();
	let fade = frame.overlay_opacity;
	painter.rect_filled(screen, 0.0, theme::BACKGROUND.gamma_multiply(fade));
	let logo_size = (screen.width().min(screen.height()) * LOGO_SCREEN_FRACTION)
		.min(LOGO_MAX_SIZE);
	let logo_center = screen.center() - Vec2::Y * (TITLE_SIZE + TITLE_GAP) * 0.5;
	if let Some(logo) = &state.logo {
		paint_logo(
			painter,
			Rect::from_center_size(
				logo_center,
				Vec2::splat(logo_size * frame.logo_scale),
			),
			logo,
			frame.gear_angle,
			frame.logo_opacity * fade,
		);
	}
	let title_top =
		logo_center.y + logo_size * 0.5 + TITLE_GAP + frame.title_offset;
	painter.text(
		Pos2::new(screen.center().x, title_top),
		Align2::CENTER_TOP,
		APP_NAME,
		FontId::proportional(TITLE_SIZE),
		theme::TEXT.gamma_multiply(frame.title_opacity * fade),
	);
}
