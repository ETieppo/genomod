use crate::core::app_error::{AppErrorEnum, io_error};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const TEMPORARY_SUFFIX: &str = ".tmp";

pub fn entry_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn with_name_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.file_name().unwrap_or_default());
    name.push(suffix);
    path.with_file_name(name)
}

pub fn strip_suffix_ignore_case<'a>(text: &'a str, suffix: &str) -> Option<&'a str> {
    let split = text.len().checked_sub(suffix.len())?;
    (text.is_char_boundary(split) && text[split..].eq_ignore_ascii_case(suffix))
        .then(|| &text[..split])
}

pub fn without_name_suffix(path: &Path, suffix: &str) -> Option<PathBuf> {
    let name = entry_name(path);
    strip_suffix_ignore_case(&name, suffix)
        .filter(|stripped| !stripped.is_empty())
        .map(|stripped| path.with_file_name(stripped))
}

pub fn rename(from: &Path, to: &Path) -> Result<(), AppErrorEnum> {
    if to.exists() {
        return Err(AppErrorEnum::Conflict(entry_name(to)));
    }
    fs::rename(from, to).map_err(io_error("rename", from))
}

pub fn write_atomically(path: &Path, contents: &str) -> Result<(), AppErrorEnum> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_error("create", parent))?;
    }
    let temporary_path = with_name_suffix(path, TEMPORARY_SUFFIX);
    fs::write(&temporary_path, contents).map_err(io_error("write", &temporary_path))?;
    fs::rename(&temporary_path, path).map_err(io_error("replace", path))
}

pub fn modified_at(path: &Path) -> Option<SystemTime> {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

pub fn list_dir(dir: &Path) -> Result<Vec<PathBuf>, AppErrorEnum> {
    let mut paths = fs::read_dir(dir)
        .map_err(io_error("read", dir))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    paths.sort_by_key(|path| entry_name(path).to_lowercase());
    Ok(paths)
}
