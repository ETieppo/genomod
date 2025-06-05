use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ConfigFocusProps {
    pub mod_name: String,
    pub plugin_files: Vec<PathBuf>,
}
