use crate::mods::splash::service::smoothstep;
use eframe::egui::{Pos2, Vec2, pos2};
use std::f32::consts::TAU;

pub const GEAR_STROKE_WIDTH: f32 = 0.028_125;
const GEAR_CENTER: Pos2 = pos2(0.334_375, 0.312_5);
const ROOT_RADIUS: f32 = 0.221_875;
const TIP_RADIUS: f32 = 0.278_906;
const TOOTH_COUNT: usize = 8;
const TOOTH_TIP_HALF_ANGLE: f32 = 0.139_626;
const TOOTH_ROOT_HALF_ANGLE: f32 = 0.235_619;
const RING_START_ANGLE: f32 = 1.178_097;
const RING_END_ANGLE: f32 = 6.614_797;
const TAPER_START: f32 = 0.235_619;
const TAPER_LENGTH: f32 = 0.104_720;
const ARC_STEP: f32 = 0.008_727;
const ERASE_START_ANGLE: f32 = 1.204_277;
const ERASE_END_ANGLE: f32 = 6.579_891;
const ERASE_INNER_RADIUS: f32 = 0.196_875;
const ERASE_OUTER_RADIUS: f32 = 0.306_25;

pub fn gear_outline(rotation: f32) -> Vec<Pos2> {
    let mut corners = vec![(RING_START_ANGLE, ROOT_RADIUS)];
    for center in tooth_centers(rotation) {
        let height = smoothstep((distance_to_ring_end(center) - TAPER_START) / TAPER_LENGTH);
        if height <= 0.0 {
            continue;
        }
        let tip_radius = ROOT_RADIUS + (TIP_RADIUS - ROOT_RADIUS) * height;
        corners.extend([
            (center - TOOTH_ROOT_HALF_ANGLE, ROOT_RADIUS),
            (center - TOOTH_TIP_HALF_ANGLE, tip_radius),
            (center + TOOTH_TIP_HALF_ANGLE, tip_radius),
            (center + TOOTH_ROOT_HALF_ANGLE, ROOT_RADIUS),
        ]);
    }
    corners.push((RING_END_ANGLE, ROOT_RADIUS));
    let clamped = corners
        .into_iter()
        .map(|(angle, radius)| (angle.clamp(RING_START_ANGLE, RING_END_ANGLE), radius))
        .collect::<Vec<_>>();
    let mut points = Vec::new();
    for pair in clamped.windows(2) {
        let [(start_angle, start_radius), (end_angle, end_radius)] = [pair[0], pair[1]];
        if start_radius == end_radius {
            let steps = ((end_angle - start_angle) / ARC_STEP).ceil().max(1.0) as usize;
            points.extend((0..steps).map(|step| {
                let angle = start_angle + (end_angle - start_angle) * step as f32 / steps as f32;
                polar(angle, start_radius)
            }));
        } else {
            points.push(polar(start_angle, start_radius));
        }
    }
    if let Some(&(angle, radius)) = clamped.last() {
        points.push(polar(angle, radius));
    }
    points
}

pub fn is_in_erased_ring(position: Pos2) -> bool {
    let offset = position - GEAR_CENTER;
    let radius = offset.length();
    let angle = offset.angle().rem_euclid(TAU);
    let unwrapped = if angle < ERASE_START_ANGLE {
        angle + TAU
    } else {
        angle
    };
    (ERASE_INNER_RADIUS..=ERASE_OUTER_RADIUS).contains(&radius)
        && (ERASE_START_ANGLE..=ERASE_END_ANGLE).contains(&unwrapped)
}

fn tooth_centers(rotation: f32) -> Vec<f32> {
    let step = TAU / TOOTH_COUNT as f32;
    let mut centers = (0..TOOTH_COUNT)
        .map(|tooth| {
            let angle = (rotation + step * tooth as f32).rem_euclid(TAU);
            if angle < RING_START_ANGLE {
                angle + TAU
            } else {
                angle
            }
        })
        .collect::<Vec<_>>();
    centers.sort_by(f32::total_cmp);
    centers
}

fn distance_to_ring_end(angle: f32) -> f32 {
    (angle - RING_START_ANGLE).min(RING_END_ANGLE - angle)
}

fn polar(angle: f32, radius: f32) -> Pos2 {
    GEAR_CENTER + Vec2::angled(angle) * radius
}
