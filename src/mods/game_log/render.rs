use crate::core::enums::notice_action_enum::NoticeActionEnum;
use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::session::SessionProps;
use crate::core::system_open::open_in_default_app;
use crate::core::theme;
use crate::mods::game_log::service::{POLL_INTERVAL, detect_new_run, is_poll_due};
use crate::mods::game_log::state::GameLogStateProps;
use eframe::egui::{self, Ui};
use egui_phosphor::regular as icon;

const OPEN_LOG_LABEL: &str = "Open log";

pub fn watch(ctx: &egui::Context, session: &mut SessionProps, state: &mut GameLogStateProps) {
    let (Some(game), Some(profile)) =
        (session.selected_game().cloned(), session.selected_profile())
    else {
        return;
    };
    ctx.request_repaint_after(POLL_INTERVAL);
    if !is_poll_due(state) {
        return;
    }
    let log_file = profile.log_file(&game);
    if detect_new_run(state, &log_file) {
        session.notify_with_action(
            NoticeLevelEnum::Success,
            format!("{} wrote a new log", game.name),
            NoticeActionEnum::OpenFile {
                label: OPEN_LOG_LABEL,
                path: log_file,
            },
        );
    }
}

pub fn render_button(ui: &mut Ui, session: &mut SessionProps) {
    let (Some(game), Some(profile)) =
        (session.selected_game().cloned(), session.selected_profile())
    else {
        return;
    };
    let log_file = profile.log_file(&game);
    if !log_file.is_file() {
        return;
    }
    let button = ui
        .button(theme::icon_label(icon::FILE_TEXT, OPEN_LOG_LABEL))
        .on_hover_text(log_file.display().to_string());
    if button.clicked() {
        let result = open_in_default_app(&log_file);
        session.report(result);
    }
}
