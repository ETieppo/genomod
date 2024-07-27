use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::game_profile_props::GameProfileProps;
use crate::core::session::SessionProps;
use crate::core::theme;
use crate::core::widgets::text_input::text_input;
use crate::mods::profile::service::validate;
use crate::mods::profile::state::ProfileStateProps;
use eframe::egui::{self, RichText, Ui};
use egui_phosphor::regular as icon;

const LABEL_WIDTH: f32 = 170.0;

pub fn render(ui: &mut Ui, session: &mut SessionProps, state: &mut ProfileStateProps) {
    let (Some(game), Some(stored)) = (session.selected_game().cloned(), session.selected_profile())
    else {
        return;
    };
    let draft = match &mut state.draft {
        Some(draft) if draft.app_id == stored.app_id => draft,
        slot => slot.insert(stored.clone()),
    };
    ui.label(
        RichText::new(
            "Where this game keeps its mods and configs. Paths are relative to the game folder.",
        )
        .color(theme::TEXT_MUTED),
    );
    ui.add_space(theme::SPACING);
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Grid::new("profile_grid")
            .num_columns(2)
            .spacing([16.0, 12.0])
            .show(ui, |ui| {
                profile_field(ui, "Mods folder", &mut draft.mods_relative_dir);
                profile_field(ui, "Plugin extension", &mut draft.plugin_extension);
                profile_field(ui, "Disabled suffix", &mut draft.disabled_suffix);
                profile_field(ui, "Config folder", &mut draft.config_relative_dir);
                profile_field(ui, "Config extension", &mut draft.config_extension);
                profile_field(ui, "Log file", &mut draft.log_relative_path);
            });
    });
    ui.add_space(theme::SPACING);
    let is_dirty = *draft != stored;
    let mut to_save = None;
    ui.horizontal(|ui| {
        if ui.add_enabled(is_dirty, save_button(is_dirty)).clicked() {
            to_save = Some(draft.clone());
        }
        if ui
            .add_enabled(is_dirty, egui::Button::new("Discard"))
            .clicked()
        {
            *draft = stored.clone();
        }
        if ui.button("Reset to BepInEx defaults").clicked() {
            *draft = GameProfileProps::bepinex(stored.app_id);
        }
    });
    let Some(profile) = to_save else { return };
    if session.report(validate(&profile)).is_some() {
        session.save_profile(profile);
        session.notify(
            NoticeLevelEnum::Success,
            format!("Saved profile for {}", game.name),
        );
    }
}

fn profile_field(ui: &mut Ui, label: &str, value: &mut String) {
    ui.allocate_ui_with_layout(
        egui::vec2(LABEL_WIDTH, theme::CONTROL_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| ui.label(RichText::new(label).strong()),
    );
    text_input(ui, value, "", egui::TextStyle::Monospace, f32::INFINITY);
    ui.end_row();
}

fn save_button(is_dirty: bool) -> egui::Button<'static> {
    let label = theme::icon_label(icon::FLOPPY_DISK, "Save profile");
    if is_dirty {
        theme::highlighted_button(label)
    } else {
        theme::muted_button(label)
    }
}
