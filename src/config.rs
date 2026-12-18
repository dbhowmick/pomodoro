use std::time::Duration;

pub const SECONDS_PER_MINUTE: u64 = 60;
pub const SESSIONS_PER_CYCLE: u32 = 4;
pub const DEFAULT_FOCUS_MINUTES: u32 = 25;
pub const DEFAULT_SHORT_BREAK_MINUTES: u32 = 5;
pub const DEFAULT_LONG_BREAK_MINUTES: u32 = 15;

pub const TICK_INTERVAL: Duration = Duration::from_millis(250);
