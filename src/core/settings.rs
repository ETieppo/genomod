use crate::core::app_error::{AppErrorEnum, io_error};
use crate::core::config_dir::config_root;
use crate::core::enums::workspace_tab_enum::WorkspaceTabEnum;
use crate::core::fs_ops::write_atomically;
use crate::core::game_profile_props::GameProfileProps;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const SETTINGS_DIR_NAME: &str = "mod_toggler";
const SETTINGS_FILE_NAME: &str = "settings.toml";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SettingsProps {
    pub selected_app_id: Option<u32>,
    #[serde(default)]
    pub active_tab: WorkspaceTabEnum,
    #[serde(default)]
    pub profiles: Vec<GameProfileProps>,
}

impl SettingsProps {
    pub fn load() -> Result<Self, AppErrorEnum> {
        let path = settings_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = fs::read_to_string(&path).map_err(io_error("read", &path))?;
        toml::from_str(&contents).map_err(|error| AppErrorEnum::Settings(error.to_string()))
    }

    pub fn save(&self) -> Result<(), AppErrorEnum> {
        let contents = toml::to_string_pretty(self)
            .map_err(|error| AppErrorEnum::Settings(error.to_string()))?;
        write_atomically(&settings_path()?, &contents)
    }

    pub fn profile_for(&self, app_id: u32) -> GameProfileProps {
        self.profiles
            .iter()
            .find(|profile| profile.app_id == app_id)
            .cloned()
            .unwrap_or_else(|| GameProfileProps::bepinex(app_id))
    }

    pub fn upsert_profile(&mut self, profile: GameProfileProps) {
        match self
            .profiles
            .iter_mut()
            .find(|stored| stored.app_id == profile.app_id)
        {
            Some(stored) => *stored = profile,
            None => self.profiles.push(profile),
        }
    }

    pub fn has_custom_profile(&self, app_id: u32) -> bool {
        self.profiles.iter().any(|profile| profile.app_id == app_id)
    }
}

fn settings_path() -> Result<PathBuf, AppErrorEnum> {
    config_root()
        .map(|dir| dir.join(SETTINGS_DIR_NAME).join(SETTINGS_FILE_NAME))
        .ok_or_else(|| {
            AppErrorEnum::Settings("no configuration directory on this system".to_owned())
        })
}
