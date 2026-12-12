#[cfg(unix)]
use std::ffi::OsString;
use std::path::PathBuf;

#[cfg(unix)]
const XDG_CONFIG_HOME_VAR: &str = "XDG_CONFIG_HOME";
#[cfg(unix)]
const DEFAULT_CONFIG_DIR_NAME: &str = ".config";

#[cfg(unix)]
pub fn config_root() -> Option<PathBuf> {
    xdg_config_home(std::env::var_os(XDG_CONFIG_HOME_VAR), dirs::home_dir())
}

#[cfg(windows)]
pub fn config_root() -> Option<PathBuf> {
    dirs::config_dir()
}

#[cfg(unix)]
pub fn xdg_config_home(
    xdg_config_home: Option<OsString>,
    home_dir: Option<PathBuf>,
) -> Option<PathBuf> {
    xdg_config_home
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home_dir.map(|home| home.join(DEFAULT_CONFIG_DIR_NAME)))
}
