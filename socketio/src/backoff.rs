use std::time::Duration;

const GROWTH: f64 = 1.5;
const JITTER: f64 = 0.5;

/// The waits between reconnect attempts: each about half as long again as the one before, from the
/// shortest up to the longest, spread by up to half either way so clients that lost the same server
/// do not all come back at once. It never runs out, however long the server stays away.
#[derive(Debug, Clone)]
pub(crate) struct Backoff {
    current: Duration,
    longest: Duration,
}

impl Backoff {
    /// Waits from `shortest` to `longest`, both in milliseconds.
    pub(crate) fn new(shortest: u64, longest: u64) -> Self {
        Self {
            current: Duration::from_millis(shortest),
            longest: Duration::from_millis(longest),
        }
    }

    /// The next wait, spread by `spread`, from 0 for the least to 1 for the most.
    fn spread_by(&mut self, spread: f64) -> Duration {
        let wait = self
            .current
            .mul_f64(1.0 - JITTER + 2.0 * JITTER * spread.clamp(0.0, 1.0));
        self.current = self.current.mul_f64(GROWTH).min(self.longest);
        wait
    }

    /// The wait before the next attempt.
    pub(crate) fn next_wait(&mut self) -> Duration {
        self.spread_by(rand::random())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_grow_from_the_shortest_to_the_longest() {
        let mut backoff = Backoff::new(1000, 2000);
        let waits: Vec<_> = (0..4).map(|_| backoff.spread_by(0.5).as_millis()).collect();
        assert_eq!(waits, [1000, 1500, 2000, 2000]);
    }

    #[test]
    fn a_wait_is_spread_by_half_either_way() {
        assert_eq!(Backoff::new(1000, 1000).spread_by(0.0).as_millis(), 500);
        assert_eq!(Backoff::new(1000, 1000).spread_by(1.0).as_millis(), 1500);
    }

    /// The waits ended after 15 minutes without a connection, and the client then retried with no
    /// wait at all until the server came back.
    #[test]
    fn regression_the_waits_never_run_out() {
        let mut backoff = Backoff::new(1000, 5000);
        let mut waited = Duration::ZERO;
        while waited < Duration::from_secs(24 * 60 * 60) {
            let wait = backoff.next_wait();
            assert!(wait >= Duration::from_millis(500), "waited only {wait:?}");
            waited += wait;
        }
    }
}
