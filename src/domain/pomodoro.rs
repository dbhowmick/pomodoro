use super::timer::{Timer, TimerEvent};
use std::time::{Duration, Instant};

use crate::config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    min: u32,
    max: u32,
    step: u32,
}

impl Phase {
    fn limits(self) -> Limits {
        match self {
            Phase::Focus => Limits {
                min: 5,
                max: 90,
                step: 5,
            },

            Phase::ShortBreak => Limits {
                min: 1,
                max: 15,
                step: 1,
            },

            Phase::LongBreak => Limits {
                min: 5,
                max: 60,
                step: 5,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            focus_minutes: config::DEFAULT_FOCUS_MINUTES,
            short_break_minutes: config::DEFAULT_SHORT_BREAK_MINUTES,
            long_break_minutes: config::DEFAULT_LONG_BREAK_MINUTES,
        }
    }
}

impl Settings {
    pub fn minutes(&self, phase: Phase) -> u32 {
        match phase {
            Phase::Focus => self.focus_minutes,
            Phase::ShortBreak => self.short_break_minutes,
            Phase::LongBreak => self.long_break_minutes,
        }
    }

    fn set_minutes(&mut self, phase: Phase, minutes: u32) {
        match phase {
            Phase::Focus => self.focus_minutes = minutes,
            Phase::ShortBreak => self.short_break_minutes = minutes,
            Phase::LongBreak => self.long_break_minutes = minutes,
        }
    }

    pub fn duration(&self, phase: Phase) -> Duration {
        Duration::from_secs(self.minutes(phase) as u64 * config::SECONDS_PER_MINUTE)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseChange {
    pub finished: Phase,
    pub next: Phase,
}

pub struct Pomodoro {
    settings: Settings,
    sessions_per_cycle: u32,
    phase: Phase,
    timer: Timer,
    completed: u32,
}

impl Pomodoro {
    pub fn new(settings: Settings, sessions_per_cycle: u32) -> Self {
        Self {
            settings,
            sessions_per_cycle,
            phase: Phase::Focus,
            timer: Timer::new(settings.duration(Phase::Focus)),
            completed: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn minutes(&self, phase: Phase) -> u32 {
        self.settings.minutes(phase)
    }

    pub fn completed(&self) -> u32 {
        self.completed
    }

    pub fn sessions_per_cycle(&self) -> u32 {
        self.sessions_per_cycle
    }

    pub fn is_running(&self) -> bool {
        self.timer.is_running()
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        self.timer.remaining(now)
    }

    pub fn start(&mut self, now: Instant) {
        self.timer.start(now);
    }

    pub fn pause(&mut self, now: Instant) {
        self.timer.pause(now);
    }

    pub fn reset(&mut self) {
        self.timer.reset();
    }

    pub fn tick(&mut self, now: Instant) -> Option<PhaseChange> {
        if self.timer.tick(now) != TimerEvent::Completed {
            return None;
        }

        let finished = self.phase;
        let next = match finished {
            Phase::Focus => {
                self.completed += 1;
                if self.completed >= self.sessions_per_cycle {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak => Phase::Focus,
            Phase::LongBreak => {
                self.completed = 0;
                Phase::Focus
            }
        };

        self.phase = next;
        self.timer = Timer::new(self.settings.duration(next));
        Some(PhaseChange { finished, next })
    }

    pub fn adjust_minutes(&mut self, phase: Phase, steps: i32) {
        if self.timer.is_running() {
            return;
        }

        let limits = phase.limits();
        let wanted = self.settings.minutes(phase) as i32 + steps * limits.step as i32;
        let minutes = wanted.clamp(limits.min as i32, limits.max as i32) as u32;

        self.settings.set_minutes(phase, minutes);
        if phase == self.phase {
            self.timer.set_duration(self.settings.duration(phase));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: Settings = Settings {
        focus_minutes: 25,
        short_break_minutes: 5,
        long_break_minutes: 15,
    };

    fn mins(n: u64) -> Duration {
        Duration::from_secs(n * 60)
    }

    /// Starts the current phase, runs it to the end and returns what `tick` reports.
    fn finish_phase(pomodoro: &mut Pomodoro, now: Instant) -> Option<PhaseChange> {
        pomodoro.start(now);
        pomodoro.tick(now + pomodoro.remaining(now))
    }

    #[test]
    fn default_settings_use_the_configured_minutes() {
        let settings = Settings::default();
        assert_eq!(settings.focus_minutes, config::DEFAULT_FOCUS_MINUTES);
        assert_eq!(
            settings.short_break_minutes,
            config::DEFAULT_SHORT_BREAK_MINUTES
        );
        assert_eq!(
            settings.long_break_minutes,
            config::DEFAULT_LONG_BREAK_MINUTES
        );
    }

    #[test]
    fn a_new_pomodoro_waits_on_a_full_focus_session() {
        let pomodoro = Pomodoro::new(SETTINGS, 2);
        assert_eq!(pomodoro.phase(), Phase::Focus);
        assert!(!pomodoro.is_running());
        assert_eq!(pomodoro.remaining(Instant::now()), mins(25));
        assert_eq!(pomodoro.completed(), 0);
    }

    #[test]
    fn nothing_changes_while_the_phase_has_time_left() {
        let t0 = Instant::now();
        let mut pomodoro = Pomodoro::new(SETTINGS, 2);
        pomodoro.start(t0);
        assert_eq!(pomodoro.tick(t0 + mins(24)), None);
        assert_eq!(pomodoro.phase(), Phase::Focus);
        assert_eq!(pomodoro.completed(), 0);
    }

    #[test]
    fn a_finished_focus_session_loads_a_short_break_without_starting_it() {
        let t0 = Instant::now();
        let mut pomodoro = Pomodoro::new(SETTINGS, 2);
        assert_eq!(
            finish_phase(&mut pomodoro, t0),
            Some(PhaseChange {
                finished: Phase::Focus,
                next: Phase::ShortBreak
            })
        );
        assert_eq!(pomodoro.completed(), 1);
        assert!(!pomodoro.is_running());
        assert_eq!(pomodoro.remaining(t0), mins(5));
    }

    #[test]
    fn the_last_focus_session_of_a_cycle_earns_a_long_break_then_the_cycle_restarts() {
        let t0 = Instant::now();
        let mut pomodoro = Pomodoro::new(SETTINGS, 2);
        finish_phase(&mut pomodoro, t0); // focus 1 -> short break
        assert_eq!(
            finish_phase(&mut pomodoro, t0),
            Some(PhaseChange {
                finished: Phase::ShortBreak,
                next: Phase::Focus
            })
        );

        assert_eq!(
            finish_phase(&mut pomodoro, t0),
            Some(PhaseChange {
                finished: Phase::Focus,
                next: Phase::LongBreak
            })
        );
        assert_eq!(pomodoro.completed(), 2);
        assert_eq!(pomodoro.remaining(t0), mins(15));

        assert_eq!(
            finish_phase(&mut pomodoro, t0),
            Some(PhaseChange {
                finished: Phase::LongBreak,
                next: Phase::Focus
            })
        );
        assert_eq!(pomodoro.completed(), 0);
    }

    #[test]
    fn adjusting_minutes_moves_in_steps_and_stays_within_limits() {
        let mut pomodoro = Pomodoro::new(SETTINGS, 2);
        pomodoro.adjust_minutes(Phase::Focus, 1);
        assert_eq!(pomodoro.minutes(Phase::Focus), 30);
        pomodoro.adjust_minutes(Phase::Focus, 100);
        assert_eq!(pomodoro.minutes(Phase::Focus), 90);
        pomodoro.adjust_minutes(Phase::Focus, -100);
        assert_eq!(pomodoro.minutes(Phase::Focus), 5);
    }

    #[test]
    fn adjusting_the_current_phase_resets_its_timer_to_the_new_length() {
        let t0 = Instant::now();
        let mut pomodoro = Pomodoro::new(SETTINGS, 2);
        pomodoro.start(t0);
        pomodoro.pause(t0 + mins(10));
        pomodoro.adjust_minutes(Phase::Focus, 1);
        assert_eq!(pomodoro.remaining(t0), mins(30));
    }

    #[test]
    fn adjusting_another_phase_leaves_the_current_timer_alone() {
        let t0 = Instant::now();
        let mut pomodoro = Pomodoro::new(SETTINGS, 2);
        pomodoro.start(t0);
        pomodoro.pause(t0 + mins(10));
        pomodoro.adjust_minutes(Phase::ShortBreak, 1);
        assert_eq!(pomodoro.minutes(Phase::ShortBreak), 6);
        assert_eq!(pomodoro.remaining(t0), mins(15));
    }

    #[test]
    fn minutes_cannot_be_changed_while_the_timer_runs() {
        let t0 = Instant::now();
        let mut pomodoro = Pomodoro::new(SETTINGS, 2);
        pomodoro.start(t0);
        pomodoro.adjust_minutes(Phase::Focus, 1);
        assert_eq!(pomodoro.minutes(Phase::Focus), 25);
        assert_eq!(pomodoro.remaining(t0), mins(25));
    }
}
