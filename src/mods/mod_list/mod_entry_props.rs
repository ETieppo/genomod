use crate::mods::mod_list::enums::mod_kind_enum::ModKindEnum;
use crate::mods::mod_list::enums::mod_state_enum::ModStateEnum;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ModEntryProps {
    pub display_name: String,
    pub path: PathBuf,
    pub kind: ModKindEnum,
    pub state: ModStateEnum,
    pub plugin_files: Vec<PathBuf>,
}
