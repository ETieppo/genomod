use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoticeActionEnum {
    OpenFile { label: &'static str, path: PathBuf },
}
