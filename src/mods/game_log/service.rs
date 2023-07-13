use crate::mods::game_log::state::GameLogStateProps;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

pub const POLL_INTERVAL: Duration = Duration::from_secs(2);

pub fn is_poll_due(state: &GameLogStateProps) -> bool {
    state
        .last_checked_at
        .is_none_or(|checked_at| checked_at.elapsed() >= POLL_INTERVAL)
}

pub fn detect_new_run(state: &mut GameLogStateProps, log_file: &Path) -> bool {
    let length = fs::metadata(log_file).map(|metadata| metadata.len()).ok();
    let previous = state.last_length;
    let is_same_file = state.watched.as_deref() == Some(log_file);
    state.watched = Some(log_file.to_path_buf());
    state.last_length = length;
    state.last_checked_at = Some(Instant::now());
    if !is_same_file {
        return false;
    }
    match (previous, length) {
        (None, Some(_)) => true,
        (Some(previous), Some(current)) => current < previous,
        _ => false,
    }
}
