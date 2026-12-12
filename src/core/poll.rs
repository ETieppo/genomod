use std::time::{Duration, Instant};

pub fn is_due(last_checked_at: Option<Instant>, interval: Duration) -> bool {
    last_checked_at.is_none_or(|checked_at| checked_at.elapsed() >= interval)
}
