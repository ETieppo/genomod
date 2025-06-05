use crate::core::game_props::GameProps;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SILKSONG_APP_ID: u32 = 1_030_300;
const BEPINEX_PLUGINS_DIR: &str = "BepInEx/plugins";
const BEPINEX_CONFIG_DIR: &str = "BepInEx/config";
const BEPINEX_PLUGIN_EXTENSION: &str = "dll";
const BEPINEX_CONFIG_EXTENSION: &str = "cfg";
const DEFAULT_DISABLED_SUFFIX: &str = ".disabled";
const BEPINEX_LOG_FILE: &str = "BepInEx/LogOutput.log";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameProfileProps {
    pub app_id: u32,
    pub mods_relative_dir: String,
    pub plugin_extension: String,
    pub disabled_suffix: String,
    pub config_relative_dir: String,
    pub config_extension: String,
    #[serde(default = "bepinex_log_file")]
    pub log_relative_path: String,
}

impl GameProfileProps {
    pub fn bepinex(app_id: u32) -> Self {
        Self {
            app_id,
            mods_relative_dir: BEPINEX_PLUGINS_DIR.to_owned(),
            plugin_extension: BEPINEX_PLUGIN_EXTENSION.to_owned(),
            disabled_suffix: DEFAULT_DISABLED_SUFFIX.to_owned(),
            config_relative_dir: BEPINEX_CONFIG_DIR.to_owned(),
            config_extension: BEPINEX_CONFIG_EXTENSION.to_owned(),
            log_relative_path: bepinex_log_file(),
        }
    }

    pub fn mods_dir(&self, game: &GameProps) -> PathBuf {
        game.install_dir.join(&self.mods_relative_dir)
    }

    pub fn config_dir(&self, game: &GameProps) -> PathBuf {
        game.install_dir.join(&self.config_relative_dir)
    }

    pub fn plugin_suffix(&self) -> String {
        format!(".{}", self.plugin_extension)
    }

    pub fn log_file(&self, game: &GameProps) -> PathBuf {
        game.install_dir.join(&self.log_relative_path)
    }
}

fn bepinex_log_file() -> String {
    BEPINEX_LOG_FILE.to_owned()
}
