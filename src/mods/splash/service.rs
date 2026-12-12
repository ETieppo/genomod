use crate::core::app_error::AppErrorEnum;
use crate::mods::splash::gear::is_in_erased_ring;
use crate::mods::splash::splash_frame_props::SplashFrameProps;
use eframe::egui::{Color32, ColorImage, pos2};

pub const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo.png");

const LOGO_START: f32 = 0.0;
const LOGO_DURATION: f32 = 0.9;
const LOGO_START_SCALE: f32 = 0.82;
const GEAR_SPEED: f32 = 1.0;
const TITLE_START: f32 = 0.45;
const TITLE_DURATION: f32 = 0.6;
const TITLE_RISE: f32 = 14.0;
pub const FADE_OUT_START: f32 = 1.8;
const FADE_OUT_DURATION: f32 = 0.5;
pub const TOTAL_DURATION: f32 = FADE_OUT_START + FADE_OUT_DURATION;

pub fn frame_at(elapsed: f32) -> Option<SplashFrameProps> {
    if elapsed >= TOTAL_DURATION {
        return None;
    }
    let logo = ease_out_cubic(phase_progress(elapsed, LOGO_START, LOGO_DURATION));
    let title = ease_out_cubic(phase_progress(elapsed, TITLE_START, TITLE_DURATION));
    let fade_out = phase_progress(elapsed, FADE_OUT_START, FADE_OUT_DURATION);
    Some(SplashFrameProps {
        logo_opacity: logo,
        logo_scale: LOGO_START_SCALE + (1.0 - LOGO_START_SCALE) * logo,
        gear_angle: -GEAR_SPEED * elapsed,
        title_opacity: title,
        title_offset: TITLE_RISE * (1.0 - title),
        overlay_opacity: 1.0 - ease_out_cubic(fade_out),
    })
}

pub fn skipped_start(started_at: f64, now: f64) -> f64 {
    started_at.min(now - f64::from(FADE_OUT_START))
}

pub fn phase_progress(elapsed: f32, start: f32, duration: f32) -> f32 {
    ((elapsed - start) / duration).clamp(0.0, 1.0)
}

pub fn ease_out_cubic(progress: f32) -> f32 {
    1.0 - (1.0 - progress).powi(3)
}

pub fn smoothstep(progress: f32) -> f32 {
    let clamped = progress.clamp(0.0, 1.0);
    clamped * clamped * (3.0 - 2.0 * clamped)
}

pub fn decode_logo(png_bytes: &[u8]) -> Result<ColorImage, AppErrorEnum> {
    let rgba = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png)?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

pub fn erase_gear_ring(image: &mut ColorImage) {
    let [width, height] = image.resolution();
    for (index, pixel) in image.pixels_mut().iter_mut().enumerate() {
        let position = pos2(
            ((index % width) as f32 + 0.5) / width as f32,
            ((index / width) as f32 + 0.5) / height as f32,
        );
        if is_in_erased_ring(position) {
            *pixel = Color32::TRANSPARENT;
        }
    }
}
