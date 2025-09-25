use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::session::SessionProps;
use crate::core::theme;
use crate::core::widgets::centered_row::{centered_row, text_stack_height};
use crate::mods::upload::service::{ARCHIVE_EXTENSION, install};
use eframe::egui::{self, FontId, RichText, Stroke, Ui};
use egui_phosphor::regular as icon;
use std::path::PathBuf;

const TITLE_SIZE: f32 = 15.5;

pub fn accept_dropped_files(ctx: &egui::Context, session: &mut SessionProps) {
    let dropped = ctx.input(|input| {
        input
            .raw
            .dropped_files
            .iter()
            .map(|file| file.path().to_path_buf())
            .collect::<Vec<_>>()
    });
    if !dropped.is_empty() {
        install_all(session, dropped);
    }
}

pub fn render(ui: &mut Ui, session: &mut SessionProps) {
    let Some(profile) = session.selected_profile() else {
        return;
    };
    let is_hovering = ui.ctx().input(|input| !input.raw.hovered_files.is_empty());
    let (fill, stroke) = if is_hovering {
        (theme::SURFACE_RAISED, Stroke::new(1.5, theme::ACCENT))
    } else {
        (theme::SURFACE, Stroke::new(1.0, theme::BORDER))
    };
    let mut picked = Vec::new();
    theme::card_frame()
        .fill(fill)
        .stroke(stroke)
        .show(ui, |ui| {
            let row_height = text_stack_height(
                ui,
                &[
                    FontId::proportional(TITLE_SIZE),
                    egui::TextStyle::Body.resolve(ui.style()),
                ],
                theme::LINE_GAP,
            )
            .max(theme::CONTROL_HEIGHT);
            centered_row(
                ui,
                row_height,
                |ui| {
                    if ui
                        .button(theme::icon_label(icon::FOLDER_PLUS, "Add folder"))
                        .clicked()
                    {
                        picked.extend(rfd::FileDialog::new().pick_folders().unwrap_or_default());
                    }
                    if ui
                        .button(theme::icon_label(icon::FILE_PLUS, "Add files"))
                        .clicked()
                    {
                        let extensions = [profile.plugin_extension.as_str(), ARCHIVE_EXTENSION];
                        picked.extend(
                            rfd::FileDialog::new()
                                .add_filter("Mods", &extensions)
                                .pick_files()
                                .unwrap_or_default(),
                        );
                    }
                },
                |ui| {
                    ui.label(
                        RichText::new(icon::DOWNLOAD_SIMPLE)
                            .size(26.0)
                            .color(theme::ACCENT),
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = theme::LINE_GAP;
                        let title = if is_hovering {
                            "Release to install"
                        } else {
                            "Drop mods anywhere in the window"
                        };
                        ui.add(
                            egui::Label::new(RichText::new(title).strong().size(TITLE_SIZE))
                                .truncate(),
                        );
                        let hint = format!(
                            ".{} plugins, mod folders or .{ARCHIVE_EXTENSION} archives",
                            profile.plugin_extension
                        );
                        ui.add(
                            egui::Label::new(RichText::new(hint).color(theme::TEXT_MUTED))
                                .truncate(),
                        );
                    });
                },
            );
        });
    if !picked.is_empty() {
        install_all(session, picked);
    }
}

fn install_all(session: &mut SessionProps, sources: Vec<PathBuf>) {
    let (Some(game), Some(profile)) =
        (session.selected_game().cloned(), session.selected_profile())
    else {
        session.notify(NoticeLevelEnum::Error, "Select a game before adding mods");
        return;
    };
    let mods_dir = profile.mods_dir(&game);
    for source in sources {
        if let Some(name) = session.report(install(&source, &mods_dir, &profile)) {
            session.notify(NoticeLevelEnum::Success, format!("Installed {name}"));
        }
    }
    session.mark_mods_changed();
}
