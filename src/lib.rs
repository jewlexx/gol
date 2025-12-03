use std::time::{Duration, SystemTime};

pub mod colour;
pub mod fonts;
pub mod gui;
pub mod rendering;
pub mod vector;
pub mod window;
pub mod world;

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 720;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Config {
    pub tick_interval: f32,
    pub game_paused: bool,
    pub should_update: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            tick_interval: 1.0,
            game_paused: false,
            should_update: false,
        }
    }
}

pub struct Timer {
    last: SystemTime,
    current_delay: Duration,
    delay: Option<Duration>,
}

impl Timer {
    pub fn new(delay: Duration) -> Self {
        Self {
            last: SystemTime::now(),
            current_delay: delay,
            delay: Some(delay),
        }
    }

    pub fn set_interval(&mut self, delay: f32) {
        if delay == 0.0 {
            self.delay = None;
        }

        let millis_delay = self
            .delay
            .map(|delay| delay.as_millis() as f32 / 1000.0)
            .unwrap_or_default();

        if millis_delay != delay {
            let delay = Duration::from_millis((delay * 1000.0) as u64);
            self.delay = Some(delay);
        }
    }

    pub fn tick(&mut self) -> bool {
        if let Some(delay) = self.delay {
            let now = SystemTime::now();
            let last = self.last;
            self.last = now;

            let since_last = now.duration_since(last).unwrap();

            if self.current_delay.checked_sub(since_last).is_some() {
                self.current_delay -= since_last;
                false
            } else {
                let rem = since_last - self.current_delay;
                self.current_delay = Duration::from_millis(
                    ((rem.as_millis() % delay.as_millis()) + delay.as_millis()) as u64,
                );

                true
            }
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timer() {
        const DELAY: Duration = Duration::from_secs(1);
        let mut timer = Timer::new(DELAY);

        assert!(!timer.tick(), "Should not immediately tick");

        std::thread::sleep(DELAY);

        assert!(
            timer.tick(),
            "Should tick after {} milliseconds",
            DELAY.as_millis()
        );

        assert!(!timer.tick(), "Should only tick once");

        std::thread::sleep(DELAY);

        assert!(
            timer.tick(),
            "Should tick again after after {} milliseconds",
            DELAY.as_millis()
        );

        assert!(!timer.tick(), "Should only tick once");
    }
}
