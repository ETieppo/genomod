use crate::core::enums::notice_action_enum::NoticeActionEnum;
use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::notice_props::NoticeProps;
use crate::core::session::SessionProps;
use crate::core::system_open::open_in_default_app;
use crate::core::theme;
use eframe::egui::{self, Align2, Margin, RichText, Stroke};
use egui_phosphor::regular as icon;
use std::time::Duration;

const NOTICE_LIFETIME: Duration = Duration::from_secs(5);
const ACTION_NOTICE_LIFETIME: Duration = Duration::from_secs(12);
const MAX_VISIBLE_NOTICES: usize = 4;
const TOAST_WIDTH: f32 = 380.0;

pub fn render(ctx: &egui::Context, session: &mut SessionProps) {
    session
        .notices
        .retain(|notice| notice.created_at.elapsed() < lifetime_of(notice));
    if session.notices.is_empty() {
        return;
    }
    let visible_from = session.notices.len().saturating_sub(MAX_VISIBLE_NOTICES);
    let mut triggered = None;
    egui::Area::new(egui::Id::unique("toasts"))
        .anchor(Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -20.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_max_width(TOAST_WIDTH);
            for notice in &session.notices[visible_from..] {
                if let Some(action) = render_notice(ui, notice) {
                    triggered = Some(action);
                }
            }
        });
    if let Some(NoticeActionEnum::OpenFile { path, .. }) = triggered {
        let result = open_in_default_app(&path);
        session.report(result);
    }
    ctx.request_repaint_after(Duration::from_millis(250));
}

fn render_notice(ui: &mut egui::Ui, notice: &NoticeProps) -> Option<NoticeActionEnum> {
    let (glyph, color) = match notice.level {
        NoticeLevelEnum::Success => (icon::CHECK_CIRCLE, theme::ACCENT),
        NoticeLevelEnum::Error => (icon::WARNING_CIRCLE, theme::DANGER),
    };
    egui::Frame::new()
        .fill(theme::SURFACE_RAISED)
        .stroke(Stroke::new(1.0, color))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(TOAST_WIDTH);
            egui::Sides::new()
                .shrink_left()
                .wrap()
                .show(
                    ui,
                    |ui| {
                        ui.label(RichText::new(glyph).size(16.0).color(color));
                        ui.label(&notice.message);
                    },
                    |ui| {
                        let NoticeActionEnum::OpenFile { label, .. } = notice.action.as_ref()?;
                        let button = theme::highlighted_button(theme::icon_label(
                            icon::ARROW_SQUARE_OUT,
                            label,
                        ));
                        ui.add(button)
                            .clicked()
                            .then(|| notice.action.clone())
                            .flatten()
                    },
                )
                .1
        })
        .inner
}

fn lifetime_of(notice: &NoticeProps) -> Duration {
    if notice.action.is_some() {
        ACTION_NOTICE_LIFETIME
    } else {
        NOTICE_LIFETIME
    }
}
