use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum ModActionEnum {
    OpenConfig(usize),
    SetEnabled(usize, bool),
    SetAllEnabled(bool),
    RequestRemoval(PathBuf),
    ConfirmRemoval(usize),
    CancelRemoval,
}
