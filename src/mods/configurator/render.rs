use crate::core::config_focus_props::ConfigFocusProps;
use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::enums::workspace_tab_enum::WorkspaceTabEnum;
use crate::core::fs_ops::entry_name;
use crate::core::session::SessionProps;
use crate::core::theme;
use crate::core::widgets::badge::badge;
use crate::core::widgets::empty_state::empty_state;
use crate::core::widgets::selectable_card::selectable_card;
use crate::core::widgets::text_input::text_input;
use crate::mods::configurator::config_file_props::ConfigFileProps;
use crate::mods::configurator::field_render::render_field;
use crate::mods::configurator::plugin_link::find_config_index;
use crate::mods::configurator::service::{load_config_file, load_config_files, save_config_file};
use crate::mods::configurator::state::ConfiguratorStateProps;
use crate::mods::configurator::text::humanize_identifier;
use eframe::egui::{self, Align, Layout, Margin, RichText, Ui};
use egui_phosphor::regular as icon;
use std::path::Path;

const FILE_LIST_WIDTH: f32 = 250.0;

pub fn render(ui: &mut Ui, session: &mut SessionProps, state: &mut ConfiguratorStateProps) {
    let (Some(game), Some(profile)) =
        (session.selected_game().cloned(), session.selected_profile())
    else {
        return;
    };
    let config_dir = profile.config_dir(&game);
    if state.loaded_from.as_deref() != Some(config_dir.as_path()) {
        reload_all(session, state, &config_dir, &profile.config_extension);
    }
    if let Some(focus) = session.config_focus.take() {
        focus_config(session, state, &focus);
    }
    if state.missing_dir || state.files.is_empty() {
        empty_state(
            ui,
            icon::GEAR,
            "No config files yet",
            &format!(
                "Run the game once with the mods enabled to generate them in {}",
                config_dir.display()
            ),
        );
        return;
    }
    egui::Panel::left("config_file_list")
        .resizable(false)
        .exact_size(FILE_LIST_WIDTH)
        .show_separator_line(false)
        .frame(egui::Frame::new().inner_margin(Margin {
            right: 12,
            ..Margin::ZERO
        }))
        .show(ui, |ui| {
            render_file_list(ui, session, state, &config_dir, &profile.config_extension)
        });
    egui::CentralPanel::no_frame().show(ui, |ui| {
        if let Some(file) = state.files.get_mut(state.selected_index) {
            render_file_editor(ui, session, file, &mut state.filter);
        }
    });
}

fn focus_config(
    session: &mut SessionProps,
    state: &mut ConfiguratorStateProps,
    focus: &ConfigFocusProps,
) {
    match find_config_index(&state.files, focus) {
        Some(index) => {
            state.selected_index = index;
            state.filter.clear();
        }
        None => {
            session.set_active_tab(WorkspaceTabEnum::Mods);
            session.notify(
                NoticeLevelEnum::Error,
                format!("{} has no config file yet", focus.mod_name),
            );
        }
    }
}

fn reload_all(
    session: &mut SessionProps,
    state: &mut ConfiguratorStateProps,
    config_dir: &Path,
    extension: &str,
) {
    state.loaded_from = Some(config_dir.to_path_buf());
    state.missing_dir = !config_dir.is_dir();
    state.files = if state.missing_dir {
        Vec::new()
    } else {
        session
            .report(load_config_files(config_dir, extension))
            .unwrap_or_default()
    };
    state.selected_index = state
        .selected_index
        .min(state.files.len().saturating_sub(1));
}

fn render_file_list(
    ui: &mut Ui,
    session: &mut SessionProps,
    state: &mut ConfiguratorStateProps,
    config_dir: &Path,
    extension: &str,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("CONFIG FILES")
                .small()
                .strong()
                .color(theme::TEXT_MUTED),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let has_unsaved = state.files.iter().any(|file| file.dirty_count() > 0);
            let hint = if has_unsaved {
                "Reload all from disk (discards unsaved changes)"
            } else {
                "Reload all from disk"
            };
            if ui
                .button(icon::ARROWS_CLOCKWISE)
                .on_hover_text(hint)
                .clicked()
            {
                reload_all(session, state, config_dir, extension);
            }
        });
    });
    let mut clicked_index = None;
    egui::ScrollArea::vertical()
        .id_salt("config_files_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            for (index, file) in state.files.iter().enumerate() {
                if file_card(ui, file, index == state.selected_index) {
                    clicked_index = Some(index);
                }
            }
        });
    if let Some(index) = clicked_index {
        state.selected_index = index;
    }
}

fn file_card(ui: &mut Ui, file: &ConfigFileProps, is_selected: bool) -> bool {
    let (subtitle, color) = match file.dirty_count() {
        0 => (format!("{} settings", file.fields.len()), theme::TEXT_MUTED),
        dirty => (
            format!("{} settings · {dirty} unsaved", file.fields.len()),
            theme::WARNING,
        ),
    };
    selectable_card(ui, is_selected, &file.title, &subtitle, color)
}

fn render_file_editor(
    ui: &mut Ui,
    session: &mut SessionProps,
    file: &mut ConfigFileProps,
    filter: &mut String,
) {
    let dirty_count = file.dirty_count();
    let save_shortcut =
        ui.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.heading(RichText::new(&file.title).strong());
            let subtitle = file.guid.clone().unwrap_or_else(|| entry_name(&file.path));
            ui.label(RichText::new(subtitle).monospace().color(theme::TEXT_MUTED));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let save_label = if dirty_count > 0 {
                format!("Save {dirty_count} change(s)")
            } else {
                "Saved".to_owned()
            };
            let save_text = theme::icon_label(icon::FLOPPY_DISK, &save_label);
            let save_button = if dirty_count > 0 {
                theme::highlighted_button(save_text)
            } else {
                theme::muted_button(save_text)
            };
            if ui
                .add_enabled(dirty_count > 0, save_button)
                .on_hover_text("⌘/Ctrl + S")
                .clicked()
                || (save_shortcut && dirty_count > 0)
            {
                save(session, file);
            }
            if ui
                .add_enabled(dirty_count > 0, egui::Button::new("Revert"))
                .clicked()
            {
                file.revert();
            }
            if ui
                .button("Reload")
                .on_hover_text("Read this file from disk again")
                .clicked()
                && let Some(reloaded) = session.report(load_config_file(&file.path))
            {
                *file = reloaded;
            }
        });
    });
    ui.add_space(theme::SPACING / 2.0);
    text_input(
        ui,
        filter,
        &theme::icon_label(icon::MAGNIFYING_GLASS, "Filter settings"),
        egui::TextStyle::Body,
        f32::INFINITY,
    );
    ui.add_space(theme::SPACING / 2.0);
    let needle = filter.to_lowercase();
    egui::ScrollArea::vertical()
        .id_salt("config_fields_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            let mut current_section: Option<String> = None;
            for (index, field) in file.fields.iter_mut().enumerate() {
                let haystack = format!(
                    "{} {} {} {}",
                    field.key,
                    humanize_identifier(&field.key),
                    field.description,
                    field.section
                )
                .to_lowercase();
                if !haystack.contains(&needle) {
                    continue;
                }
                if current_section.as_deref() != Some(field.section.as_str()) {
                    ui.add_space(theme::SPACING / 2.0);
                    ui.horizontal(|ui| {
                        badge(ui, &field.section.to_uppercase(), theme::TEXT_MUTED);
                    });
                    current_section = Some(field.section.clone());
                }
                render_field(ui, index, field);
            }
        });
}

fn save(session: &mut SessionProps, file: &mut ConfigFileProps) {
    if session.report(save_config_file(file)).is_some() {
        session.notify(
            NoticeLevelEnum::Success,
            format!("Saved {}", entry_name(&file.path)),
        );
    }
}
