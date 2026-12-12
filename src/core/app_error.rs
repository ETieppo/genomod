use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum AppErrorEnum {
    #[error("Could not {action} {}: {source}", .path.display())]
    Io {
        action: &'static str,
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("Steam library not found: {0}")]
    Steam(#[from] steamlocate::Error),
    #[error("Invalid archive {}: {source}", .path.display())]
    Archive {
        path: PathBuf,
        source: zip::result::ZipError,
    },
    #[error("Could not move {} to the trash: {source}", .path.display())]
    Trash { path: PathBuf, source: trash::Error },
    #[error("Could not open {}: {source}", .path.display())]
    Open {
        path: PathBuf,
        source: opener::OpenError,
    },
    #[error("\"{0}\" already exists in the mods folder")]
    Conflict(String),
    #[error("Invalid settings file: {0}")]
    Settings(String),
    #[error("Invalid image: {0}")]
    Image(#[from] image::ImageError),
    #[error("{0}")]
    Validation(String),
}

pub fn io_error(action: &'static str, path: &Path) -> impl FnOnce(std::io::Error) -> AppErrorEnum {
    let path = path.to_path_buf();
    move |source| AppErrorEnum::Io {
        action,
        path,
        source,
    }
}
