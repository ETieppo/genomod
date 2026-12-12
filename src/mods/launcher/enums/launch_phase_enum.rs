use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LaunchPhaseEnum {
    #[default]
    Idle,
    Starting {
        requested_at: Instant,
        attempted_at: Instant,
    },
    Running,
    Stopping(Instant),
    Restarting(Instant),
}
