use crate::core::config_focus_props::ConfigFocusProps;
use crate::core::fs_ops::entry_name;
use crate::mods::configurator::config_file_props::ConfigFileProps;
use std::fs;
use std::path::Path;

const ATTRIBUTE_PROLOG: [u8; 2] = [0x01, 0x00];
const MAX_SINGLE_BYTE_LENGTH: usize = 0x7F;

pub fn find_config_index(files: &[ConfigFileProps], focus: &ConfigFocusProps) -> Option<usize> {
    let plugin_binaries = focus
        .plugin_files
        .iter()
        .filter_map(|path| fs::read(path).ok())
        .collect::<Vec<_>>();
    files
        .iter()
        .position(|file| {
            file.guid.as_deref().is_some_and(|guid| {
                plugin_binaries
                    .iter()
                    .any(|binary| declares_plugin_guid(binary, guid))
            })
        })
        .or_else(|| {
            files
                .iter()
                .position(|file| shares_name_with_plugin(&file.path, focus))
        })
}

fn declares_plugin_guid(binary: &[u8], guid: &str) -> bool {
    let guid_bytes = guid.as_bytes();
    if guid_bytes.is_empty() || guid_bytes.len() > MAX_SINGLE_BYTE_LENGTH {
        return false;
    }
    let mut attribute_blob = ATTRIBUTE_PROLOG.to_vec();
    attribute_blob.push(guid_bytes.len() as u8);
    attribute_blob.extend_from_slice(guid_bytes);
    binary
        .windows(attribute_blob.len())
        .any(|window| window == attribute_blob)
}

fn shares_name_with_plugin(config_path: &Path, focus: &ConfigFocusProps) -> bool {
    let Some(config_stem) = config_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
    else {
        return false;
    };
    let plugin_prefix = format!("{config_stem}.").to_ascii_lowercase();
    config_stem.eq_ignore_ascii_case(&focus.mod_name)
        || focus.plugin_files.iter().any(|plugin| {
            entry_name(plugin)
                .to_ascii_lowercase()
                .starts_with(&plugin_prefix)
        })
}
