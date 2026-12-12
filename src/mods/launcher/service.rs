use crate::core::app_error::AppErrorEnum;
use crate::core::system_open::open_in_default_app;
use crate::mods::launcher::enums::launch_action_enum::LaunchActionEnum;
use crate::mods::launcher::enums::launch_phase_enum::LaunchPhaseEnum;
use std::path::Path;
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

pub const POLL_INTERVAL: Duration = Duration::from_secs(1);
const STEAM_RUN_URL_PREFIX: &str = "steam://rungameid/";
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(60);
const LAUNCH_RETRY_INTERVAL: Duration = Duration::from_secs(6);
const STOP_TIMEOUT: Duration = Duration::from_secs(5);

pub fn launch(app_id: u32) -> Result<(), AppErrorEnum> {
    open_in_default_app(format!("{STEAM_RUN_URL_PREFIX}{app_id}"))
}

pub fn create_system() -> Result<System, AppErrorEnum> {
    System::new().map_err(|error| AppErrorEnum::Processes(error.to_string()))
}

pub fn find_game_processes(system: &mut System, install_dir: &Path) -> Vec<Pid> {
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    let own_pid = sysinfo::get_current_pid().ok();
    system
        .processes()
        .iter()
        .filter(|(pid, process)| {
            Some(**pid) != own_pid && is_game_process(process.exe(), install_dir)
        })
        .map(|(pid, _)| *pid)
        .collect()
}

pub fn is_game_process(executable: Option<&Path>, install_dir: &Path) -> bool {
    executable.is_some_and(|path| path.starts_with(install_dir))
}

pub fn stop(
    system: &System,
    pids: &[Pid],
    signal: Signal,
    game_name: &str,
) -> Result<(), AppErrorEnum> {
    let all_signaled = pids
        .iter()
        .filter_map(|pid| system.process(*pid))
        .all(|process| process.kill_with(signal).unwrap_or_else(|| process.kill()));
    if all_signaled {
        return Ok(());
    }
    Err(AppErrorEnum::Stop(game_name.to_owned()))
}

pub fn next_phase(
    phase: LaunchPhaseEnum,
    is_running: bool,
    now: Instant,
) -> (LaunchPhaseEnum, LaunchActionEnum) {
    let waited = |since: Instant, limit: Duration| now.duration_since(since) >= limit;
    match phase {
        LaunchPhaseEnum::Idle | LaunchPhaseEnum::Running if is_running => {
            (LaunchPhaseEnum::Running, LaunchActionEnum::Wait)
        }
        LaunchPhaseEnum::Idle | LaunchPhaseEnum::Running => {
            (LaunchPhaseEnum::Idle, LaunchActionEnum::Wait)
        }
        LaunchPhaseEnum::Starting { .. } if is_running => {
            (LaunchPhaseEnum::Running, LaunchActionEnum::Wait)
        }
        LaunchPhaseEnum::Starting { requested_at, .. } if waited(requested_at, LAUNCH_TIMEOUT) => {
            (LaunchPhaseEnum::Idle, LaunchActionEnum::ReportLaunchTimeout)
        }
        LaunchPhaseEnum::Starting {
            requested_at,
            attempted_at,
        } if waited(attempted_at, LAUNCH_RETRY_INTERVAL) => (
            LaunchPhaseEnum::Starting {
                requested_at,
                attempted_at: now,
            },
            LaunchActionEnum::Launch,
        ),
        LaunchPhaseEnum::Stopping(_) if !is_running => {
            (LaunchPhaseEnum::Idle, LaunchActionEnum::Wait)
        }
        LaunchPhaseEnum::Restarting(_) if !is_running => (
            LaunchPhaseEnum::Starting {
                requested_at: now,
                attempted_at: now,
            },
            LaunchActionEnum::Launch,
        ),
        LaunchPhaseEnum::Stopping(since) | LaunchPhaseEnum::Restarting(since)
            if waited(since, STOP_TIMEOUT) =>
        {
            (phase, LaunchActionEnum::ForceStop)
        }
        _ => (phase, LaunchActionEnum::Wait),
    }
}
