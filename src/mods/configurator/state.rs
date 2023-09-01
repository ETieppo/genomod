use crate::mods::configurator::config_file_props::ConfigFileProps;
use std::path::PathBuf;

#[derive(Default)]
pub struct ConfiguratorStateProps {
    pub files: Vec<ConfigFileProps>,
    pub selected_index: usize,
    pub loaded_from: Option<PathBuf>,
    pub missing_dir: bool,
    pub filter: String,
}
