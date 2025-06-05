use crate::core::app_error::AppErrorEnum;
use crate::core::config_focus_props::ConfigFocusProps;
use crate::core::enums::notice_action_enum::NoticeActionEnum;
use crate::core::enums::notice_level_enum::NoticeLevelEnum;
use crate::core::enums::workspace_tab_enum::WorkspaceTabEnum;
use crate::core::game_profile_props::{GameProfileProps, SILKSONG_APP_ID};
use crate::core::game_props::GameProps;
use crate::core::notice_props::NoticeProps;
use crate::core::settings::SettingsProps;
use std::time::Instant;

pub struct SessionProps {
    pub games: Vec<GameProps>,
    pub settings: SettingsProps,
    pub notices: Vec<NoticeProps>,
    pub mods_revision: u64,
    pub config_focus: Option<ConfigFocusProps>,
}

impl SessionProps {
    pub fn new() -> Self {
        let mut session = Self {
            games: Vec::new(),
            settings: SettingsProps::default(),
            notices: Vec::new(),
            mods_revision: 0,
            config_focus: None,
        };
        if let Some(settings) = session.report(SettingsProps::load()) {
            session.settings = settings;
        }
        session
    }

    pub fn set_games(&mut self, games: Vec<GameProps>) {
        self.games = games;
        let selection_is_valid = self
            .settings
            .selected_app_id
            .is_some_and(|app_id| self.games.iter().any(|game| game.app_id == app_id));
        if !selection_is_valid {
            let preferred = self
                .games
                .iter()
                .find(|game| game.app_id == SILKSONG_APP_ID)
                .or_else(|| self.games.first())
                .map(|game| game.app_id);
            self.settings.selected_app_id = preferred;
        }
        self.mark_mods_changed();
    }

    pub fn selected_game(&self) -> Option<&GameProps> {
        let app_id = self.settings.selected_app_id?;
        self.games.iter().find(|game| game.app_id == app_id)
    }

    pub fn selected_profile(&self) -> Option<GameProfileProps> {
        self.selected_game()
            .map(|game| self.settings.profile_for(game.app_id))
    }

    pub fn select_game(&mut self, app_id: u32) {
        if self.settings.selected_app_id == Some(app_id) {
            return;
        }
        self.settings.selected_app_id = Some(app_id);
        self.persist_settings();
        self.mark_mods_changed();
    }

    pub fn save_profile(&mut self, profile: GameProfileProps) {
        self.settings.upsert_profile(profile);
        self.persist_settings();
        self.mark_mods_changed();
    }

    pub fn mark_mods_changed(&mut self) {
        self.mods_revision += 1;
    }

    pub fn notify(&mut self, level: NoticeLevelEnum, message: impl Into<String>) {
        self.push_notice(level, message.into(), None);
    }

    pub fn notify_with_action(
        &mut self,
        level: NoticeLevelEnum,
        message: impl Into<String>,
        action: NoticeActionEnum,
    ) {
        self.push_notice(level, message.into(), Some(action));
    }

    pub fn active_tab(&self) -> WorkspaceTabEnum {
        self.settings.active_tab
    }

    pub fn set_active_tab(&mut self, tab: WorkspaceTabEnum) {
        if self.settings.active_tab == tab {
            return;
        }
        self.settings.active_tab = tab;
        self.persist_settings();
    }

    pub fn open_config_for(&mut self, focus: ConfigFocusProps) {
        self.config_focus = Some(focus);
        self.set_active_tab(WorkspaceTabEnum::Config);
    }

    fn push_notice(
        &mut self,
        level: NoticeLevelEnum,
        message: String,
        action: Option<NoticeActionEnum>,
    ) {
        self.notices.push(NoticeProps {
            level,
            message,
            action,
            created_at: Instant::now(),
        });
    }

    pub fn report<T>(&mut self, result: Result<T, AppErrorEnum>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.notify(NoticeLevelEnum::Error, error.to_string());
                None
            }
        }
    }

    fn persist_settings(&mut self) {
        let result = self.settings.save();
        self.report(result);
    }
}
