use crate::core::app_error::AppErrorEnum;
use crate::mods::splash::splash_frame_props::SplashFrameProps;
use eframe::egui::ColorImage;

pub const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo.png");

const LOGO_START: f32 = 0.0;
const LOGO_DURATION: f32 = 0.9;
const LOGO_START_SCALE: f32 = 0.82;
const TITLE_START: f32 = 0.45;
const TITLE_DURATION: f32 = 0.6;
const TITLE_RISE: f32 = 14.0;
const ACCENT_START: f32 = 0.7;
const ACCENT_DURATION: f32 = 0.8;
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
        title_opacity: title,
        title_offset: TITLE_RISE * (1.0 - title),
        accent_progress: ease_out_cubic(phase_progress(elapsed, ACCENT_START, ACCENT_DURATION)),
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

pub fn decode_logo(png_bytes: &[u8]) -> Result<ColorImage, AppErrorEnum> {
    let rgba = image::load_from_memory_with_format(png_bytes, image::ImageFormat::Png)?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}
