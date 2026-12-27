//! Things worked out once and kept at hand, but never more than so many.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::RwLock;

/// What was worked out, by what it was asked with. Full, it is emptied and
/// begins anew: what is asked for again is worked out again, and comes out
/// the same.
pub(crate) struct Handy<K, V> {
    kept: RwLock<HashMap<K, V>>,
    most: usize,
}

impl<K: Eq + Hash + Copy, V: Clone> Handy<K, V> {
    pub fn of(most: usize) -> Self {
        Self {
            kept: RwLock::default(),
            most,
        }
    }

    /// What is kept for this, or else what `make` gives, which is then kept.
    /// Nothing is held while it is made: two may make the same.
    pub fn get_or(&self, of: K, make: impl FnOnce() -> V) -> V {
        let known = self
            .kept
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(&of)
            .cloned();
        if let Some(own) = known {
            return own;
        }
        let own = make();
        let mut kept = self.kept.write().unwrap_or_else(|e| e.into_inner());
        if kept.len() >= self.most {
            kept.clear();
        }
        kept.insert(of, own.clone());
        own
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.kept.read().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_never_holds_more_than_it_may_and_answers_alike() {
        let handy: Handy<u32, u32> = Handy::of(10);
        for k in 0..1000 {
            assert_eq!(handy.get_or(k % 37, || (k % 37) * 3), (k % 37) * 3);
            assert!(handy.len() <= 10);
        }
    }
}
