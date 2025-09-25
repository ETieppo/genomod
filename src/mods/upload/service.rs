use crate::core::app_error::{AppErrorEnum, io_error};
use crate::core::fs_ops::{entry_name, list_dir, strip_suffix_ignore_case, with_name_suffix};
use crate::core::game_profile_props::GameProfileProps;
use std::fs;
use std::path::Path;

pub const ARCHIVE_EXTENSION: &str = "zip";

pub fn install(
    source: &Path,
    mods_dir: &Path,
    profile: &GameProfileProps,
) -> Result<String, AppErrorEnum> {
    let source_name = entry_name(source);
    let archive_stem = strip_suffix_ignore_case(&source_name, &format!(".{ARCHIVE_EXTENSION}"))
        .filter(|_| source.is_file())
        .map(str::to_owned);
    let is_plugin = source.is_file()
        && strip_suffix_ignore_case(&source_name, &profile.plugin_suffix()).is_some();
    if !source.is_dir() && archive_stem.is_none() && !is_plugin {
        return Err(AppErrorEnum::Validation(format!(
            "\"{source_name}\" is not a .{} plugin, a folder or a .{ARCHIVE_EXTENSION} archive",
            profile.plugin_extension
        )));
    }
    let target_name = archive_stem.clone().unwrap_or(source_name);
    let target = mods_dir.join(&target_name);
    if target.exists() || with_name_suffix(&target, &profile.disabled_suffix).exists() {
        return Err(AppErrorEnum::Conflict(target_name));
    }
    fs::create_dir_all(mods_dir).map_err(io_error("create", mods_dir))?;
    if source.is_dir() {
        copy_dir_recursive(source, &target)?;
    } else if archive_stem.is_some() {
        extract_archive(source, &target)?;
    } else {
        fs::copy(source, &target).map_err(io_error("copy", source))?;
    }
    Ok(target_name)
}

fn copy_dir_recursive(from: &Path, to: &Path) -> Result<(), AppErrorEnum> {
    fs::create_dir_all(to).map_err(io_error("create", to))?;
    for path in list_dir(from)? {
        let target = to.join(entry_name(&path));
        if path.is_dir() {
            copy_dir_recursive(&path, &target)?;
        } else {
            fs::copy(&path, &target).map_err(io_error("copy", &path))?;
        }
    }
    Ok(())
}

fn extract_archive(archive_path: &Path, target: &Path) -> Result<(), AppErrorEnum> {
    let archive_error = |source| AppErrorEnum::Archive {
        path: archive_path.to_path_buf(),
        source,
    };
    let file = fs::File::open(archive_path).map_err(io_error("open", archive_path))?;
    let mut archive = zip::ZipArchive::new(file).map_err(archive_error)?;
    fs::create_dir_all(target).map_err(io_error("create", target))?;
    archive.extract(target).map_err(archive_error)
}
