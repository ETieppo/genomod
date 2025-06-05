use crate::core::app_error::AppErrorEnum;
use std::path::Path;

pub fn open_in_default_app(path: &Path) -> Result<(), AppErrorEnum> {
    opener::open(path).map_err(|source| AppErrorEnum::Open {
        path: path.to_path_buf(),
        source,
    })
}
