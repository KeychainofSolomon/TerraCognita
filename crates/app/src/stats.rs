//! Recent frame times.

use std::collections::VecDeque;

pub struct History {
    values: VecDeque<f32>,
    capacity: usize,
}

impl History {
    pub fn new(capacity: usize) -> Self {
        Self {
            values: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, ms: f32) {
        if self.values.len() == self.capacity {
            self.values.pop_front();
        }
        self.values.push_back(ms);
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = f32> + '_ {
        self.values.iter().copied()
    }

    pub fn summary(&self) -> Option<Summary> {
        Summary::of(self.iter().collect())
    }
}

/// Times in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub mean: f32,
    pub median: f32,
    /// 99 out of 100 frames were at least this quick.
    pub slowest_1_percent: f32,
}

impl Summary {
    pub fn of(mut v: Vec<f32>) -> Option<Self> {
        if v.is_empty() {
            return None;
        }
        v.sort_by(f32::total_cmp);
        let at = |q: f32| v[((v.len() - 1) as f32 * q).round() as usize];
        Some(Self {
            mean: v.iter().sum::<f32>() / v.len() as f32,
            median: at(0.5),
            slowest_1_percent: at(0.99),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_and_window() {
        assert_eq!(History::new(3).summary(), None);
        let mut h = History::new(101);
        for i in 0..200 {
            h.push(i as f32);
        }
        let s = h.summary().unwrap(); // holds 99..=199
        assert_eq!(
            (s.mean, s.median, s.slowest_1_percent),
            (149.0, 149.0, 198.0)
        );
    }
}
