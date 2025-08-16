use crate::core::app_error::AppErrorEnum;
use crate::core::fs_ops::{
    entry_name, list_dir, rename, strip_suffix_ignore_case, with_name_suffix, without_name_suffix,
};
use crate::core::game_profile_props::GameProfileProps;
use crate::mods::mod_list::enums::mod_kind_enum::ModKindEnum;
use crate::mods::mod_list::enums::mod_state_enum::ModStateEnum;
use crate::mods::mod_list::mod_entry_props::ModEntryProps;
use std::path::{Path, PathBuf};

pub fn scan_mods(
    mods_dir: &Path,
    profile: &GameProfileProps,
) -> Result<Vec<ModEntryProps>, AppErrorEnum> {
    let mut entries = Vec::new();
    for path in list_dir(mods_dir)? {
        if path.is_dir() {
            entries.push(folder_entry(path, profile)?);
        } else if let Some(enabled) = plugin_file_state(&path, profile) {
            entries.push(plugin_entry(path, enabled, profile));
        }
    }
    Ok(entries)
}

pub fn set_enabled(
    entry: &ModEntryProps,
    enabled: bool,
    profile: &GameProfileProps,
) -> Result<(), AppErrorEnum> {
    let plugin_files = match entry.kind {
        ModKindEnum::Plugin => vec![entry.path.clone()],
        ModKindEnum::Folder => collect_plugin_files(&entry.path, profile)?,
    };
    for path in plugin_files {
        let target = match (plugin_file_state(&path, profile), enabled) {
            (Some(false), true) => without_name_suffix(&path, &profile.disabled_suffix),
            (Some(true), false) => Some(with_name_suffix(&path, &profile.disabled_suffix)),
            _ => None,
        };
        if let Some(target) = target {
            rename(&path, &target)?;
        }
    }
    Ok(())
}

pub fn move_to_trash(entry: &ModEntryProps) -> Result<(), AppErrorEnum> {
    trash::delete(&entry.path).map_err(|source| AppErrorEnum::Trash {
        path: entry.path.clone(),
        source,
    })
}

fn plugin_file_state(path: &Path, profile: &GameProfileProps) -> Option<bool> {
    let name = entry_name(path);
    let plugin_suffix = profile.plugin_suffix();
    match strip_suffix_ignore_case(&name, &profile.disabled_suffix) {
        Some(stripped) => strip_suffix_ignore_case(stripped, &plugin_suffix).map(|_| false),
        None => strip_suffix_ignore_case(&name, &plugin_suffix).map(|_| true),
    }
}

fn collect_plugin_files(
    dir: &Path,
    profile: &GameProfileProps,
) -> Result<Vec<PathBuf>, AppErrorEnum> {
    let mut files = Vec::new();
    for path in list_dir(dir)? {
        if path.is_dir() {
            files.extend(collect_plugin_files(&path, profile)?);
        } else if plugin_file_state(&path, profile).is_some() {
            files.push(path);
        }
    }
    Ok(files)
}

fn folder_entry(path: PathBuf, profile: &GameProfileProps) -> Result<ModEntryProps, AppErrorEnum> {
    let plugin_files = collect_plugin_files(&path, profile)?;
    let states = plugin_files
        .iter()
        .filter_map(|file| plugin_file_state(file, profile))
        .collect::<Vec<_>>();
    let state = if states.iter().any(|enabled| *enabled) {
        ModStateEnum::Enabled
    } else if states.is_empty() {
        ModStateEnum::Empty
    } else {
        ModStateEnum::Disabled
    };
    Ok(ModEntryProps {
        display_name: entry_name(&path),
        path,
        kind: ModKindEnum::Folder,
        state,
        plugin_files,
    })
}

fn plugin_entry(path: PathBuf, enabled: bool, profile: &GameProfileProps) -> ModEntryProps {
    let name = entry_name(&path);
    let without_disabled =
        strip_suffix_ignore_case(&name, &profile.disabled_suffix).unwrap_or(&name);
    let display_name = strip_suffix_ignore_case(without_disabled, &profile.plugin_suffix())
        .unwrap_or(without_disabled)
        .to_owned();
    ModEntryProps {
        display_name,
        plugin_files: vec![path.clone()],
        path,
        kind: ModKindEnum::Plugin,
        state: if enabled {
            ModStateEnum::Enabled
        } else {
            ModStateEnum::Disabled
        },
    }
}
