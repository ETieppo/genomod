use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::game_props::GameProps;
use crate::core::poll::is_due;
use crate::core::session::SessionProps;
use crate::core::theme;
use crate::mods::launcher::enums::launch_action_enum::LaunchActionEnum;
use crate::mods::launcher::enums::launch_phase_enum::LaunchPhaseEnum;
use crate::mods::launcher::service::{
    POLL_INTERVAL, create_system, find_game_processes, launch, next_phase, stop,
};
use crate::mods::launcher::state::LauncherStateProps;
use eframe::egui::{self, Ui};
use egui_phosphor::regular as icon;
use std::time::Instant;
use sysinfo::Signal;

pub fn watch(ctx: &egui::Context, session: &mut SessionProps, state: &mut LauncherStateProps) {
    let Some(game) = session.selected_game().cloned() else {
        return;
    };
    if state.app_id != Some(game.app_id) {
        state.app_id = Some(game.app_id);
        state.phase = LaunchPhaseEnum::Idle;
        state.last_checked_at = None;
    }
    if state.is_detection_unavailable {
        return;
    }
    ctx.request_repaint_after(POLL_INTERVAL);
    if !is_due(state.last_checked_at, POLL_INTERVAL) {
        return;
    }
    if state.system.is_none() {
        state.system = session.report(create_system());
        state.is_detection_unavailable = state.system.is_none();
    }
    let Some(system) = state.system.as_mut() else {
        return;
    };
    let now = Instant::now();
    state.last_checked_at = Some(now);
    state.running_pids = find_game_processes(system, &game.install_dir);
    let (phase, action) = next_phase(state.phase, !state.running_pids.is_empty(), now);
    state.phase = phase;
    match action {
        LaunchActionEnum::Wait => {}
        LaunchActionEnum::Launch => {
            let result = launch(game.app_id);
            session.report(result);
        }
        LaunchActionEnum::ForceStop => {
            let result = stop(system, &state.running_pids, Signal::Kill, &game.name);
            session.report(result);
        }
        LaunchActionEnum::ReportLaunchTimeout => session.notify(
            NoticeLevelEnum::Error,
            format!("{} did not start; check Steam", game.name),
        ),
    }
}

pub fn render_buttons(ui: &mut Ui, session: &mut SessionProps, state: &mut LauncherStateProps) {
    let Some(game) = session.selected_game().cloned() else {
        return;
    };
    let busy_label = match state.phase {
        LaunchPhaseEnum::Idle => {
            if ui
                .add(theme::highlighted_button(theme::icon_label(
                    icon::PLAY,
                    "Run",
                )))
                .on_hover_text(format!("Start {} through Steam", game.name))
                .clicked()
            {
                start(session, state, &game);
            }
            return;
        }
        LaunchPhaseEnum::Running => {
            if ui
                .add(theme::danger_button(theme::icon_label(icon::STOP, "Stop")))
                .clicked()
            {
                request_stop(
                    session,
                    state,
                    &game,
                    LaunchPhaseEnum::Stopping(Instant::now()),
                );
            }
            if ui
                .add(theme::highlighted_button(theme::icon_label(
                    icon::ARROW_CLOCKWISE,
                    "Rerun",
                )))
                .on_hover_text(format!("Close {} and start it again", game.name))
                .clicked()
            {
                request_stop(
                    session,
                    state,
                    &game,
                    LaunchPhaseEnum::Restarting(Instant::now()),
                );
            }
            return;
        }
        LaunchPhaseEnum::Starting { .. } => "Starting",
        LaunchPhaseEnum::Stopping(_) => "Stopping",
        LaunchPhaseEnum::Restarting(_) => "Restarting",
    };
    ui.add_enabled(
        false,
        theme::muted_button(theme::icon_label(icon::HOURGLASS, busy_label)),
    );
}

fn start(session: &mut SessionProps, state: &mut LauncherStateProps, game: &GameProps) {
    if session.report(launch(game.app_id)).is_some() {
        let now = Instant::now();
        state.phase = LaunchPhaseEnum::Starting {
            requested_at: now,
            attempted_at: now,
        };
        state.last_checked_at = None;
    }
}

fn request_stop(
    session: &mut SessionProps,
    state: &mut LauncherStateProps,
    game: &GameProps,
    phase: LaunchPhaseEnum,
) {
    let Some(system) = state.system.as_ref() else {
        return;
    };
    let result = stop(system, &state.running_pids, Signal::Term, &game.name);
    if session.report(result).is_some() {
        state.phase = phase;
        state.last_checked_at = None;
    }
}
