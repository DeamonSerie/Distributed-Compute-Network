//! The monotonic millisecond clock.
//!
//! The Zig implementation used `CLOCK_MONOTONIC` on unix and
//! `QueryPerformanceCounter` on windows. A single `Instant` origin gives the
//! same monotonic, process-local millisecond count.

use std::fmt;
use std::time::Instant;

use dcn_base::measures::IntervalMillis;
use dcn_base::measures::TimestampMillis;

/// Monotonic clock anchored at the moment the process started using it.
pub struct MonotonicClock {
    pub origin: Instant,
}

impl MonotonicClock {
    pub fn start() -> MonotonicClock {
        MonotonicClock {
            origin: Instant::now(),
        }
    }

    /// Milliseconds since the origin.
    pub fn now(&self) -> TimestampMillis {
        let elapsed = self.origin.elapsed();
        TimestampMillis::new(elapsed.as_millis() as i64)
    }

    /// Blocks the calling thread for `interval`.
    pub fn sleep(&self, interval: IntervalMillis) {
        std::thread::sleep(interval.as_duration());
    }
}

impl fmt::Debug for MonotonicClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MonotonicClock")
            .field("elapsed_ms", &self.origin.elapsed().as_millis())
            .finish()
    }
}

impl Clone for MonotonicClock {
    fn clone(&self) -> Self {
        MonotonicClock {
            origin: self.origin,
        }
    }
}

impl Copy for MonotonicClock {}

impl PartialEq for MonotonicClock {
    fn eq(&self, other: &Self) -> bool {
        self.origin == other.origin
    }
}

impl Eq for MonotonicClock {}

impl std::hash::Hash for MonotonicClock {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.origin.hash(state);
    }
}

impl Default for MonotonicClock {
    fn default() -> Self {
        MonotonicClock::start()
    }
}

#[cfg(test)]
mod tests {
    use super::MonotonicClock;
    use dcn_base::measures::IntervalMillis;
    use dcn_base::measures::TimestampMillis;

    #[test]
    fn clock_advances_monotonically() {
        let clock = MonotonicClock::start();
        let first = clock.now();
        clock.sleep(IntervalMillis::new(5));
        let second = clock.now();
        assert!(second >= first);
        assert!(first.elapsed_until(second).as_i64() >= 4);
    }

    #[test]
    fn zero_is_the_origin() {
        let clock = MonotonicClock::start();
        assert!(clock.now() >= TimestampMillis::ZERO);
    }
}
