use crate::core::config_focus_props::ConfigFocusProps;
use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::fs_ops::entry_name;
use crate::core::game_profile_props::GameProfileProps;
use crate::core::session::SessionProps;
use crate::core::theme;
use crate::core::widgets::badge::badge;
use crate::core::widgets::centered_row::{centered_row, text_stack_height};
use crate::core::widgets::empty_state::empty_state;
use crate::core::widgets::text_input::text_input;
use crate::core::widgets::toggle_switch::toggle_switch;
use crate::mods::mod_list::enums::mod_action_enum::ModActionEnum;
use crate::mods::mod_list::enums::mod_kind_enum::ModKindEnum;
use crate::mods::mod_list::enums::mod_state_enum::ModStateEnum;
use crate::mods::mod_list::mod_entry_props::ModEntryProps;
use crate::mods::mod_list::service::{move_to_trash, scan_mods, set_enabled};
use crate::mods::mod_list::state::ModListStateProps;
use eframe::egui::{self, FontId, RichText, Sense, Stroke, Ui, UiBuilder};
use egui_phosphor::regular as icon;
use std::path::Path;

const MOD_NAME_SIZE: f32 = 15.5;

pub fn render(ui: &mut Ui, session: &mut SessionProps, state: &mut ModListStateProps) {
    let (Some(game), Some(profile)) =
        (session.selected_game().cloned(), session.selected_profile())
    else {
        return;
    };
    let mods_dir = profile.mods_dir(&game);
    refresh_if_stale(session, state, &mods_dir, &profile);
    if state.missing_dir {
        empty_state(
            ui,
            icon::FOLDER_DASHED,
            "Mods folder not found",
            &format!(
                "{} does not exist yet. Drop a mod above to create it.",
                mods_dir.display()
            ),
        );
        return;
    }
    let mut actions = Vec::new();
    render_toolbar(ui, state, &mut actions);
    ui.add_space(theme::SPACING / 2.0);
    let filter = state.filter.to_lowercase();
    let visible = state
        .entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.display_name.to_lowercase().contains(&filter))
        .collect::<Vec<_>>();
    if visible.is_empty() {
        let hint = if state.entries.is_empty() {
            "Drop a plugin, folder or .zip above."
        } else {
            "No mod matches the filter."
        };
        empty_state(ui, icon::PACKAGE, "No mods here", hint);
    }
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            for (index, entry) in visible {
                let awaiting_confirmation =
                    state.pending_removal.as_deref() == Some(entry.path.as_path());
                render_mod_card(ui, index, entry, awaiting_confirmation, &mut actions);
            }
        });
    for action in actions {
        apply_action(session, state, &profile, action);
    }
}

fn refresh_if_stale(
    session: &mut SessionProps,
    state: &mut ModListStateProps,
    mods_dir: &Path,
    profile: &GameProfileProps,
) {
    let key = (mods_dir.to_path_buf(), session.mods_revision);
    if state.loaded_from.as_ref() == Some(&key) {
        return;
    }
    state.loaded_from = Some(key);
    state.missing_dir = !mods_dir.is_dir();
    state.entries = if state.missing_dir {
        Vec::new()
    } else {
        session
            .report(scan_mods(mods_dir, profile))
            .unwrap_or_default()
    };
}

fn render_toolbar(ui: &mut Ui, state: &mut ModListStateProps, actions: &mut Vec<ModActionEnum>) {
    let enabled = count_in_state(&state.entries, ModStateEnum::Enabled);
    let disabled = count_in_state(&state.entries, ModStateEnum::Disabled);
    egui::Sides::new()
        .height(theme::CONTROL_HEIGHT)
        .shrink_left()
        .show(
            ui,
            |ui| {
                badge(ui, &format!("{enabled} ENABLED"), theme::ACCENT);
                badge(ui, &format!("{disabled} DISABLED"), theme::TEXT_MUTED);
                text_input(
                    ui,
                    &mut state.filter,
                    &theme::icon_label(icon::MAGNIFYING_GLASS, "Filter mods"),
                    egui::TextStyle::Body,
                    f32::INFINITY,
                );
            },
            |ui| {
                if ui
                    .button(theme::icon_label(icon::TOGGLE_LEFT, "Disable all"))
                    .clicked()
                {
                    actions.push(ModActionEnum::SetAllEnabled(false));
                }
                if ui
                    .button(theme::icon_label(icon::TOGGLE_RIGHT, "Enable all"))
                    .clicked()
                {
                    actions.push(ModActionEnum::SetAllEnabled(true));
                }
            },
        );
}

fn render_mod_card(
    ui: &mut Ui,
    index: usize,
    entry: &ModEntryProps,
    awaiting_confirmation: bool,
    actions: &mut Vec<ModActionEnum>,
) {
    let card = ui.scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
        let outline = if ui.response().hovered() {
            theme::ACCENT
        } else {
            theme::BORDER
        };
        theme::card_frame()
            .stroke(Stroke::new(1.0, outline))
            .show(ui, |ui| {
                let row_height = text_stack_height(
                    ui,
                    &[
                        FontId::proportional(MOD_NAME_SIZE),
                        egui::TextStyle::Small.resolve(ui.style()),
                    ],
                    theme::LINE_GAP,
                )
                .max(theme::CONTROL_HEIGHT);
                let (toggle_action, removal_action) = centered_row(
                    ui,
                    row_height,
                    |ui| render_removal_controls(ui, index, entry, awaiting_confirmation),
                    |ui| render_mod_summary(ui, index, entry),
                );
                actions.extend(toggle_action);
                actions.extend(removal_action);
            });
    });
    let card_response = card
        .response
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if card_response.clicked() {
        actions.push(ModActionEnum::OpenConfig(index));
    }
}

fn render_mod_summary(ui: &mut Ui, index: usize, entry: &ModEntryProps) -> Option<ModActionEnum> {
    let mut enabled = entry.state == ModStateEnum::Enabled;
    let switch = ui
        .add_enabled_ui(entry.state != ModStateEnum::Empty, |ui| {
            toggle_switch(ui, &mut enabled)
        })
        .inner;
    ui.add_space(4.0);
    ui.label(
        RichText::new(entry.kind.icon())
            .size(20.0)
            .color(theme::TEXT_MUTED),
    );
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = theme::LINE_GAP;
        let name_color = if entry.state == ModStateEnum::Enabled {
            theme::TEXT
        } else {
            theme::TEXT_MUTED
        };
        ui.add(
            egui::Label::new(
                RichText::new(&entry.display_name)
                    .strong()
                    .size(MOD_NAME_SIZE)
                    .color(name_color),
            )
            .truncate(),
        );
        let subtitle_color = if entry.state == ModStateEnum::Empty {
            theme::WARNING
        } else {
            theme::TEXT_MUTED
        };
        ui.add(
            egui::Label::new(
                RichText::new(entry_subtitle(entry))
                    .small()
                    .color(subtitle_color),
            )
            .truncate(),
        );
    });
    switch
        .changed()
        .then_some(ModActionEnum::SetEnabled(index, enabled))
}

fn render_removal_controls(
    ui: &mut Ui,
    index: usize,
    entry: &ModEntryProps,
    awaiting_confirmation: bool,
) -> Option<ModActionEnum> {
    if !awaiting_confirmation {
        let trash = ui.button(icon::TRASH).on_hover_text("Move to trash");
        return trash
            .clicked()
            .then(|| ModActionEnum::RequestRemoval(entry.path.clone()));
    }
    if ui.button("Cancel").clicked() {
        return Some(ModActionEnum::CancelRemoval);
    }
    let confirm = theme::danger_button(theme::icon_label(icon::TRASH, "Move to trash"));
    ui.add(confirm)
        .clicked()
        .then_some(ModActionEnum::ConfirmRemoval(index))
}

fn entry_subtitle(entry: &ModEntryProps) -> String {
    let name = entry_name(&entry.path);
    match entry.kind {
        ModKindEnum::Plugin => name,
        ModKindEnum::Folder => match entry.plugin_files.len() {
            0 => format!("{name}/ · no plugins found"),
            1 => format!("{name}/ · 1 plugin"),
            count => format!("{name}/ · {count} plugins"),
        },
    }
}

fn apply_action(
    session: &mut SessionProps,
    state: &mut ModListStateProps,
    profile: &GameProfileProps,
    action: ModActionEnum,
) {
    match action {
        ModActionEnum::OpenConfig(index) => {
            let entry = &state.entries[index];
            session.open_config_for(ConfigFocusProps {
                mod_name: entry.display_name.clone(),
                plugin_files: entry.plugin_files.clone(),
            });
        }
        ModActionEnum::SetEnabled(index, enabled) => {
            let entry = &state.entries[index];
            if session
                .report(set_enabled(entry, enabled, profile))
                .is_some()
            {
                session.notify(
                    NoticeLevelEnum::Success,
                    format!("{} {}", enabled_verb(enabled), entry.display_name),
                );
            }
            session.mark_mods_changed();
        }
        ModActionEnum::SetAllEnabled(enabled) => {
            let mut all_succeeded = true;
            for entry in state
                .entries
                .iter()
                .filter(|entry| entry.state != ModStateEnum::Empty)
            {
                all_succeeded &= session
                    .report(set_enabled(entry, enabled, profile))
                    .is_some();
            }
            if all_succeeded {
                session.notify(
                    NoticeLevelEnum::Success,
                    format!("{} all mods", enabled_verb(enabled)),
                );
            }
            session.mark_mods_changed();
        }
        ModActionEnum::RequestRemoval(path) => state.pending_removal = Some(path),
        ModActionEnum::CancelRemoval => state.pending_removal = None,
        ModActionEnum::ConfirmRemoval(index) => {
            state.pending_removal = None;
            let entry = &state.entries[index];
            if session.report(move_to_trash(entry)).is_some() {
                session.notify(
                    NoticeLevelEnum::Success,
                    format!("Moved {} to the trash", entry.display_name),
                );
            }
            session.mark_mods_changed();
        }
    }
}

fn count_in_state(entries: &[ModEntryProps], state: ModStateEnum) -> usize {
    entries.iter().filter(|entry| entry.state == state).count()
}

fn enabled_verb(enabled: bool) -> &'static str {
    if enabled { "Enabled" } else { "Disabled" }
}
