use std::path::PathBuf;
use std::time::Instant;

#[derive(Default)]
pub struct GameLogStateProps {
	pub watched:         Option<PathBuf>,
	pub last_length:     Option<u64>,
	pub last_checked_at: Option<Instant>,
}
