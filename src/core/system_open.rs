use crate::core::app_error::AppErrorEnum;
use std::ffi::OsStr;

pub fn open_in_default_app(target: impl AsRef<OsStr>) -> Result<(), AppErrorEnum> {
    let target = target.as_ref();
    opener::open(target).map_err(|source| AppErrorEnum::Open {
        target: target.to_string_lossy().into_owned(),
        source,
    })
}
