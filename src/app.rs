use crate::core::enums::workspace_tab_enum::WorkspaceTabEnum;
use crate::core::session::SessionProps;
use crate::core::widgets::empty_state::empty_state;
use crate::core::{theme, toast};
use crate::mods::configurator::state::ConfiguratorStateProps;
use crate::mods::game_log::state::GameLogStateProps;
use crate::mods::mod_list::state::ModListStateProps;
use crate::mods::profile::state::ProfileStateProps;
use crate::mods::splash::state::SplashStateProps;
use crate::mods::{configurator, game_log, library, mod_list, profile, splash, upload};
use eframe::egui::{self, Margin, RichText, Ui};
use egui_phosphor::regular as icon;

const LIBRARY_WIDTH: f32 = 270.0;

pub struct ModTogglerApp {
    session: SessionProps,
    mod_list: ModListStateProps,
    configurator: ConfiguratorStateProps,
    profile: ProfileStateProps,
    game_log: GameLogStateProps,
    splash: SplashStateProps,
}

impl ModTogglerApp {
    pub fn new(ctx: &egui::Context) -> Self {
        theme::apply(ctx);
        let mut session = SessionProps::new();
        library::render::load(&mut session);
        Self {
            session,
            mod_list: ModListStateProps::default(),
            configurator: ConfiguratorStateProps::default(),
            profile: ProfileStateProps::default(),
            game_log: GameLogStateProps::default(),
            splash: SplashStateProps::default(),
        }
    }

    fn render_header(&mut self, ui: &mut Ui) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for tab in WorkspaceTabEnum::ALL.iter().rev() {
                let is_active = self.session.active_tab() == *tab;
                let label = theme::icon_label(tab.icon(), tab.label());
                let button = if is_active {
                    theme::highlighted_button(label)
                } else {
                    theme::muted_button(label)
                };
                if ui.add(button).clicked() {
                    self.session.set_active_tab(*tab);
                }
            }
        });
    }

    fn render_workspace(&mut self, ui: &mut Ui) {
        let Some(game) = self.session.selected_game().cloned() else {
            empty_state(
                ui,
                icon::GAME_CONTROLLER,
                "No game selected",
                "Pick a game from your Steam library on the left.",
            );
            return;
        };
        egui::Sides::new().height(theme::CONTROL_HEIGHT).show(
            ui,
            |ui| {
                ui.label(RichText::new(&game.name).size(26.0).strong());
            },
            |ui| game_log::render::render_button(ui, &mut self.session),
        );
        ui.add_space(theme::SPACING);
        match self.session.active_tab() {
            WorkspaceTabEnum::Mods => {
                upload::render::render(ui, &mut self.session);
                ui.add_space(theme::SPACING);
                mod_list::render::render(ui, &mut self.session, &mut self.mod_list);
            }
            WorkspaceTabEnum::Config => {
                configurator::render::render(ui, &mut self.session, &mut self.configurator)
            }
            WorkspaceTabEnum::Profile => {
                profile::render::render(ui, &mut self.session, &mut self.profile)
            }
        }
    }
}

impl eframe::App for ModTogglerApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        upload::render::accept_dropped_files(&ctx, &mut self.session);
        game_log::render::watch(&ctx, &mut self.session, &mut self.game_log);
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(theme::SURFACE)
                    .inner_margin(Margin::symmetric(18, 12)),
            )
            .show_separator_line(false)
            .show(ui, |ui| self.render_header(ui));
        egui::Panel::left("library")
            .resizable(false)
            .exact_size(LIBRARY_WIDTH)
            .frame(theme::panel_frame(theme::SURFACE))
            .show_separator_line(false)
            .show(ui, |ui| library::render::render(ui, &mut self.session));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BACKGROUND)
                    .inner_margin(Margin::symmetric(26, 20)),
            )
            .show(ui, |ui| self.render_workspace(ui));
        toast::render(&ctx, &mut self.session);
        splash::render::render(&ctx, &mut self.session, &mut self.splash);
    }
}
