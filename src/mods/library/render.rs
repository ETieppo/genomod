use crate::core::session::SessionProps;
use crate::core::theme;
use crate::core::widgets::selectable_card::selectable_card;
use crate::mods::library::service::discover_games;
use eframe::egui::{self, RichText, Ui};
use egui_phosphor::regular as icon;

pub fn load(session: &mut SessionProps) {
    if let Some(games) = session.report(discover_games()) {
        session.set_games(games);
    }
}

pub fn render(ui: &mut Ui, session: &mut SessionProps) {
    egui::Sides::new().height(theme::CONTROL_HEIGHT).show(
        ui,
        |ui| {
            ui.label(
                RichText::new("LIBRARY")
                    .small()
                    .strong()
                    .color(theme::TEXT_MUTED),
            );
        },
        |ui| {
            if ui
                .button(icon::ARROWS_CLOCKWISE)
                .on_hover_text("Rescan Steam libraries")
                .clicked()
            {
                load(session);
            }
        },
    );
    ui.add_space(4.0);
    if session.games.is_empty() {
        ui.label(RichText::new("No installed Steam games found.").color(theme::TEXT_MUTED));
        return;
    }
    let selected_app_id = session.settings.selected_app_id;
    let mut clicked_app_id = None;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            for game in &session.games {
                let is_selected = selected_app_id == Some(game.app_id);
                let has_profile = session.settings.has_custom_profile(game.app_id);
                if game_card(ui, &game.name, game.app_id, is_selected, has_profile) {
                    clicked_app_id = Some(game.app_id);
                }
            }
        });
    if let Some(app_id) = clicked_app_id {
        session.select_game(app_id);
    }
}

fn game_card(ui: &mut Ui, name: &str, app_id: u32, is_selected: bool, has_profile: bool) -> bool {
    let detail = if has_profile {
        format!("{app_id} · custom profile")
    } else {
        app_id.to_string()
    };
    selectable_card(ui, is_selected, name, &detail, theme::TEXT_MUTED)
}
