use crate::mods::splash::service::FADE_OUT_START;
use crate::mods::splash::service::LOGO_PNG;
use crate::mods::splash::service::TOTAL_DURATION;
use crate::mods::splash::service::decode_logo;
use crate::mods::splash::service::ease_out_cubic;
use crate::mods::splash::service::frame_at;
use crate::mods::splash::service::phase_progress;
use crate::mods::splash::service::skipped_start;

#[test]
fn starts_hidden_and_small() {
	let frame = frame_at(0.0).unwrap();
	assert_eq!(frame.logo_opacity, 0.0);
	assert!(frame.logo_scale < 1.0);
	assert_eq!(frame.title_opacity, 0.0);
	assert_eq!(frame.overlay_opacity, 1.0);
}

#[test]
fn is_fully_shown_before_fading_out() {
	let frame = frame_at(FADE_OUT_START).unwrap();
	assert_eq!(frame.logo_opacity, 1.0);
	assert_eq!(frame.logo_scale, 1.0);
	assert_eq!(frame.title_opacity, 1.0);
	assert_eq!(frame.title_offset, 0.0);
	assert_eq!(frame.overlay_opacity, 1.0);
}

#[test]
fn fades_out_then_finishes() {
	let fading = frame_at((FADE_OUT_START + TOTAL_DURATION) / 2.0).unwrap();
	assert!(fading.overlay_opacity > 0.0 && fading.overlay_opacity < 1.0);
	assert!(frame_at(TOTAL_DURATION).is_none());
}

#[test]
fn overlay_never_brightens_while_fading() {
	let samples = (0..=100)
		.map(|step| {
			FADE_OUT_START + (TOTAL_DURATION - FADE_OUT_START) * step as f32 / 101.0
		})
		.filter_map(frame_at)
		.map(|frame| frame.overlay_opacity)
		.collect::<Vec<_>>();
	assert!(samples.windows(2).all(|pair| pair[1] <= pair[0]));
}

#[test]
fn skipping_jumps_to_the_fade_out() {
	assert_eq!(skipped_start(10.0, 10.5), 10.5 - f64::from(FADE_OUT_START));
}

#[test]
fn skipping_during_the_fade_out_keeps_the_timeline() {
	let started_at = 10.0;
	let now = started_at + f64::from(FADE_OUT_START) + 0.2;
	assert_eq!(skipped_start(started_at, now), started_at);
}

#[test]
fn phase_progress_is_clamped() {
	assert_eq!(phase_progress(0.0, 1.0, 2.0), 0.0);
	assert_eq!(phase_progress(2.0, 1.0, 2.0), 0.5);
	assert_eq!(phase_progress(5.0, 1.0, 2.0), 1.0);
}

#[test]
fn ease_out_cubic_keeps_the_endpoints() {
	assert_eq!(ease_out_cubic(0.0), 0.0);
	assert_eq!(ease_out_cubic(1.0), 1.0);
	assert!(ease_out_cubic(0.5) > 0.5);
}

#[test]
fn decodes_the_bundled_logo() {
	let image = decode_logo(LOGO_PNG).unwrap();
	assert_eq!(image.resolution(), [640, 640]);
	assert!(image.pixels().iter().any(|pixel| pixel.a() == 0));
	assert!(image.pixels().iter().any(|pixel| pixel.a() == 255));
}

#[test]
fn rejects_invalid_logo_bytes() {
	assert!(decode_logo(b"not a png").is_err());
}
