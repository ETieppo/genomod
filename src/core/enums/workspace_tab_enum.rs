use egui_phosphor::regular as icon;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceTabEnum {
    #[default]
    Mods,
    Config,
    Profile,
}

impl WorkspaceTabEnum {
    pub const ALL: [WorkspaceTabEnum; 3] = [Self::Mods, Self::Config, Self::Profile];

    pub fn label(self) -> &'static str {
        match self {
            Self::Mods => "Mods",
            Self::Config => "Config",
            Self::Profile => "Profile",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Mods => icon::PUZZLE_PIECE,
            Self::Config => icon::SLIDERS_HORIZONTAL,
            Self::Profile => icon::GEAR,
        }
    }
}
