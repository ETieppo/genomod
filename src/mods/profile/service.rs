use crate::core::app_error::AppErrorEnum;
use crate::core::game_profile_props::GameProfileProps;
use std::path::{Component, Path};

pub fn validate(profile: &GameProfileProps) -> Result<(), AppErrorEnum> {
    validate_relative_dir("Mods folder", &profile.mods_relative_dir)?;
    validate_relative_dir("Config folder", &profile.config_relative_dir)?;
    validate_relative_dir("Log file", &profile.log_relative_path)?;
    validate_extension("Plugin extension", &profile.plugin_extension)?;
    validate_extension("Config extension", &profile.config_extension)?;
    let suffix = &profile.disabled_suffix;
    if suffix.len() < 2 || !suffix.starts_with('.') || suffix.contains(['/', '\\']) {
        return Err(AppErrorEnum::Validation(
            "Disabled suffix must look like \".disabled\"".to_owned(),
        ));
    }
    Ok(())
}

fn validate_relative_dir(label: &str, dir: &str) -> Result<(), AppErrorEnum> {
    let path = Path::new(dir);
    let is_inside_game = !dir.trim().is_empty()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_) | Component::CurDir));
    if is_inside_game {
        return Ok(());
    }
    Err(AppErrorEnum::Validation(format!(
        "{label} must be a relative path inside the game folder"
    )))
}

fn validate_extension(label: &str, extension: &str) -> Result<(), AppErrorEnum> {
    if !extension.is_empty()
        && extension
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
    {
        return Ok(());
    }
    Err(AppErrorEnum::Validation(format!(
        "{label} must be letters or digits only, without the dot"
    )))
}
