#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchActionEnum {
    Wait,
    Launch,
    ForceStop,
    ReportLaunchTimeout,
}
