use crate::core::app_error::{AppErrorEnum, io_error};
use crate::core::fs_ops::{
    entry_name, list_dir, modified_at, strip_suffix_ignore_case, write_atomically,
};
use crate::mods::configurator::config_file_props::ConfigFileProps;
use crate::mods::configurator::parser::parse_config;
use std::fs;
use std::path::Path;

pub fn load_config_files(
    config_dir: &Path,
    extension: &str,
) -> Result<Vec<ConfigFileProps>, AppErrorEnum> {
    let suffix = format!(".{extension}");
    let mut files = Vec::new();
    for path in list_dir(config_dir)? {
        if path.is_file() && strip_suffix_ignore_case(&entry_name(&path), &suffix).is_some() {
            files.push(load_config_file(&path)?);
        }
    }
    files.sort_by_key(|file| file.title.to_lowercase());
    Ok(files)
}

pub fn load_config_file(path: &Path) -> Result<ConfigFileProps, AppErrorEnum> {
    let content = fs::read_to_string(path).map_err(io_error("read", path))?;
    Ok(parse_config(path, &content, modified_at(path)))
}

pub fn save_config_file(file: &mut ConfigFileProps) -> Result<(), AppErrorEnum> {
    if modified_at(&file.path) != file.loaded_modified_at {
        return Err(AppErrorEnum::Validation(format!(
            "{} changed on disk since it was opened; reload it before saving",
            entry_name(&file.path)
        )));
    }
    for field in file.fields.iter().filter(|field| field.is_dirty()) {
        file.lines[field.line_index] = field.serialized_line();
    }
    let mut content = file.lines.join(file.line_ending);
    if file.trailing_newline {
        content.push_str(file.line_ending);
    }
    write_atomically(&file.path, &content)?;
    file.loaded_modified_at = modified_at(&file.path);
    for field in &mut file.fields {
        field.original = field.current.clone();
    }
    Ok(())
}
