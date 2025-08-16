use crate::mods::mod_list::mod_entry_props::ModEntryProps;
use std::path::PathBuf;

#[derive(Default)]
pub struct ModListStateProps {
    pub entries: Vec<ModEntryProps>,
    pub loaded_from: Option<(PathBuf, u64)>,
    pub missing_dir: bool,
    pub filter: String,
    pub pending_removal: Option<PathBuf>,
}
