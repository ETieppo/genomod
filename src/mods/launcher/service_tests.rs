use crate::mods::launcher::enums::launch_action_enum::LaunchActionEnum;
use crate::mods::launcher::enums::launch_phase_enum::LaunchPhaseEnum;
use crate::mods::launcher::service::{is_game_process, next_phase};
use std::path::Path;
use std::time::{Duration, Instant};

const INSTALL_DIR: &str = "/steam/common/Game";

#[test]
fn matches_an_executable_inside_the_install_dir() {
    let executable = Path::new("/steam/common/Game/Game.app/Contents/MacOS/Game");
    assert!(is_game_process(Some(executable), Path::new(INSTALL_DIR)));
}

#[test]
fn ignores_executables_outside_the_install_dir() {
    let executable = Path::new("/usr/bin/nvim");
    assert!(!is_game_process(Some(executable), Path::new(INSTALL_DIR)));
}

#[test]
fn ignores_a_sibling_folder_with_the_same_prefix() {
    let executable = Path::new("/steam/common/Game Two/Game");
    assert!(!is_game_process(Some(executable), Path::new(INSTALL_DIR)));
}

#[test]
fn ignores_processes_without_a_known_executable() {
    assert!(!is_game_process(None, Path::new(INSTALL_DIR)));
}

#[test]
fn idle_follows_the_running_state() {
    let now = Instant::now();
    assert_eq!(
        next_phase(LaunchPhaseEnum::Idle, true, now),
        (LaunchPhaseEnum::Running, LaunchActionEnum::Wait)
    );
    assert_eq!(
        next_phase(LaunchPhaseEnum::Running, false, now),
        (LaunchPhaseEnum::Idle, LaunchActionEnum::Wait)
    );
}

#[test]
fn starting_becomes_running_once_the_game_appears() {
    let now = Instant::now();
    let starting = LaunchPhaseEnum::Starting {
        requested_at: now,
        attempted_at: now,
    };
    assert_eq!(
        next_phase(starting, true, now),
        (LaunchPhaseEnum::Running, LaunchActionEnum::Wait)
    );
    assert_eq!(
        next_phase(starting, false, now),
        (starting, LaunchActionEnum::Wait)
    );
}

#[test]
fn starting_asks_steam_again_while_it_still_tracks_the_old_process() {
    let requested_at = Instant::now();
    let now = requested_at + Duration::from_secs(7);
    let starting = LaunchPhaseEnum::Starting {
        requested_at,
        attempted_at: requested_at,
    };
    assert_eq!(
        next_phase(starting, false, now),
        (
            LaunchPhaseEnum::Starting {
                requested_at,
                attempted_at: now,
            },
            LaunchActionEnum::Launch
        )
    );
}

#[test]
fn starting_gives_up_after_the_timeout() {
    let requested_at = Instant::now();
    let starting = LaunchPhaseEnum::Starting {
        requested_at,
        attempted_at: requested_at + Duration::from_secs(55),
    };
    assert_eq!(
        next_phase(starting, false, requested_at + Duration::from_secs(61)),
        (LaunchPhaseEnum::Idle, LaunchActionEnum::ReportLaunchTimeout)
    );
}

#[test]
fn restarting_launches_once_the_game_is_gone() {
    let since = Instant::now();
    let now = since + Duration::from_secs(1);
    assert_eq!(
        next_phase(LaunchPhaseEnum::Restarting(since), false, now),
        (
            LaunchPhaseEnum::Starting {
                requested_at: now,
                attempted_at: now,
            },
            LaunchActionEnum::Launch
        )
    );
}

#[test]
fn stopping_finishes_once_the_game_is_gone() {
    let since = Instant::now();
    assert_eq!(
        next_phase(LaunchPhaseEnum::Stopping(since), false, since),
        (LaunchPhaseEnum::Idle, LaunchActionEnum::Wait)
    );
}

#[test]
fn a_game_that_ignores_the_stop_request_is_forced() {
    let since = Instant::now();
    let later = since + Duration::from_secs(6);
    for phase in [
        LaunchPhaseEnum::Stopping(since),
        LaunchPhaseEnum::Restarting(since),
    ] {
        assert_eq!(
            next_phase(phase, true, later),
            (phase, LaunchActionEnum::ForceStop)
        );
    }
}
