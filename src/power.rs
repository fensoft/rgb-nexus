//! Shared, opt-in idle policy. Only the Bridge samples system activity.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    pub dim_minutes: u16,
    pub off_minutes: u16,
    pub dim_percent: u8,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            dim_minutes: 0,
            off_minutes: 0,
            dim_percent: 25,
        }
    }
}

impl Policy {
    pub fn enabled(&self) -> bool {
        self.dim_minutes != 0 || self.off_minutes != 0
    }

    pub fn valid(&self) -> bool {
        self.dim_minutes <= 1440
            && self.off_minutes <= 1440
            && (self.off_minutes == 0 || self.dim_minutes < self.off_minutes)
            && (1..=99).contains(&self.dim_percent)
    }

    pub fn level(&self, idle_seconds: u64) -> u8 {
        let reached = |minutes: u16| minutes != 0 && idle_seconds >= 60 * u64::from(minutes);
        if !self.valid() {
            100
        } else if reached(self.off_minutes) {
            0
        } else if reached(self.dim_minutes) {
            self.dim_percent
        } else {
            100
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_thresholds_are_inclusive_and_zero_disables_each_independently() {
        let mut policy = Policy::default();
        assert_eq!(policy.level(u64::MAX), 100);
        policy.dim_minutes = 2;
        assert_eq!(policy.level(119), 100);
        assert_eq!(policy.level(120), 25);
        assert_eq!(policy.level(u64::MAX), 25);
        policy.off_minutes = 4;
        assert_eq!(policy.level(239), 25);
        assert_eq!(policy.level(240), 0);
        assert_eq!(policy.level(0), 100);
        policy.dim_minutes = 0;
        assert_eq!(policy.level(239), 100);
        assert_eq!(policy.level(240), 0);
    }

    #[test]
    fn malformed_limits_never_dim_or_black_out_the_session() {
        for (dim_minutes, off_minutes, dim_percent) in [
            (2, 2, 50),
            (3, 1, 50),
            (1441, 0, 50),
            (0, 1441, 50),
            (1, 2, 0),
            (1, 2, 100),
        ] {
            let policy = Policy {
                dim_minutes,
                off_minutes,
                dim_percent,
            };
            assert!(!policy.valid());
            assert_eq!(policy.level(u64::MAX), 100);
        }
        let longest = Policy {
            dim_minutes: 1,
            off_minutes: 1440,
            dim_percent: 99,
        };
        assert_eq!(longest.level(86_399), 99);
        assert_eq!(longest.level(86_400), 0);
    }
}
