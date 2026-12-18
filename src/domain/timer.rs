use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerEvent {
    None,
    Completed,
}

#[derive(Debug, Clone)]
pub struct Timer {
    duration: Duration,
    deadline: Option<Instant>,
    remaining: Duration,
}

impl Timer {
    pub fn new(duration: Duration) -> Self {
        Self {
            duration,
            deadline: None,
            remaining: duration,
        }
    }

    pub fn is_running(&self) -> bool {
        self.deadline.is_some()
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        match self.deadline {
            Some(deadline) => deadline.saturating_duration_since(now),
            None => self.remaining,
        }
    }

    pub fn start(&mut self, now: Instant) {
        if self.deadline.is_none() && !self.remaining.is_zero() {
            self.deadline = Some(now + self.remaining);
        }
    }

    pub fn pause(&mut self, now: Instant) {
        if let Some(deadline) = self.deadline.take() {
            self.remaining = deadline.saturating_duration_since(now);
        }
    }

    pub fn reset(&mut self) {
        self.deadline = None;
        self.remaining = self.duration;
    }

    pub fn set_duration(&mut self, duration: Duration) {
        self.duration = duration;
        self.reset();
    }

    pub fn tick(&mut self, now: Instant) -> TimerEvent {
        if self.is_running() && self.remaining(now).is_zero() {
            self.deadline = None;
            self.remaining = Duration::ZERO;
            TimerEvent::Completed
        } else {
            TimerEvent::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEN_SECONDS: Duration = Duration::from_secs(10);

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn a_new_timer_is_stopped_with_all_its_time_left() {
        let timer = Timer::new(TEN_SECONDS);
        assert!(!timer.is_running());
        assert_eq!(timer.remaining(Instant::now()), TEN_SECONDS);
    }

    #[test]
    fn a_running_timer_counts_down_with_the_clock() {
        let t0 = Instant::now();
        let mut timer = Timer::new(TEN_SECONDS);
        timer.start(t0);
        assert!(timer.is_running());
        assert_eq!(timer.remaining(t0 + secs(3)), secs(7))
    }

    #[test]
    fn pausing_freezes_the_time_and_resuming_continues_from_there() {
        let t0 = Instant::now();
        let mut timer = Timer::new(TEN_SECONDS);
        timer.start(t0);
        timer.pause(t0 + secs(4));
        assert!(!timer.is_running());
        assert_eq!(timer.remaining(t0 + secs(100)), secs(6));
        timer.start(t0 + secs(100));
        assert_eq!(timer.remaining(t0 + secs(102)), secs(4));
    }

    #[test]
    fn starting_twice_does_not_move_the_deadline() {
        let t0 = Instant::now();
        let mut timer = Timer::new(TEN_SECONDS);
        timer.start(t0);
        timer.start(t0 + secs(5));
        assert_eq!(timer.remaining(t0 + secs(5)), secs(5));
    }

    #[test]
    fn completion_is_reported_exactly_once() {
        let t0 = Instant::now();
        let mut timer = Timer::new(TEN_SECONDS);
        timer.start(t0);
        assert_eq!(timer.tick(t0 + secs(9)), TimerEvent::None);
        assert_eq!(timer.tick(t0 + secs(10)), TimerEvent::Completed);
        assert_eq!(timer.tick(t0 + secs(11)), TimerEvent::None);
        assert!(!timer.is_running());
        assert_eq!(timer.remaining(t0 + secs(11)), Duration::ZERO);
    }
}
