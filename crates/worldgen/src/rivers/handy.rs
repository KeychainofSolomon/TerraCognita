//! Things worked out once and kept at hand, but never more than so many.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// What was worked out, by what it was asked with. Full, it is emptied and
/// begins anew: what is asked for again is worked out again, and comes out
/// the same.
pub(crate) struct Handy<K, V> {
    kept: RwLock<HashMap<K, V>>,
    most: usize,
    /// What each thread used lately, as copies of its own.
    ///
    /// Every point of ground asks here some ten times. Were all threads to
    /// read the one list, and count up and down who holds what of it, they
    /// would pass the same few bytes of memory round between them without
    /// end: with eleven threads that cost more than the ground itself.
    own: [Mutex<Own<K, V>>; HANDS],
}

type Own<K, V> = HashMap<K, Arc<V>>;

/// Threads that have a list to themselves; more of them share.
const HANDS: usize = 32;
/// How many a thread keeps.
const LATELY: usize = 64;

/// Which list is this thread's.
fn hand() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    thread_local! {
        static MINE: usize = NEXT.fetch_add(1, Ordering::Relaxed) % HANDS;
    }
    MINE.with(|m| *m)
}

impl<K: Eq + Hash + Copy, V: Clone> Handy<K, V> {
    pub fn of(most: usize) -> Self {
        Self {
            kept: RwLock::default(),
            most,
            own: std::array::from_fn(|_| Mutex::default()),
        }
    }

    /// What is kept for this, or else what `make` gives, which is then kept.
    /// Nothing is held while it is made: two may make the same.
    pub fn get_or(&self, of: K, make: impl FnOnce() -> V) -> Arc<V> {
        let mine = &self.own[hand()];
        let lock = || mine.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(own) = lock().get(&of) {
            return own.clone();
        }
        let known = self
            .kept
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(&of)
            .cloned();
        let own = known.unwrap_or_else(|| {
            let own = make();
            let mut kept = self.kept.write().unwrap_or_else(|e| e.into_inner());
            if kept.len() >= self.most {
                kept.clear();
            }
            kept.insert(of, own.clone());
            own
        });
        let own = Arc::new(own);
        let mut lately = lock();
        if lately.len() >= LATELY {
            lately.clear();
        }
        lately.insert(of, own.clone());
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
            assert_eq!(*handy.get_or(k % 37, || (k % 37) * 3), (k % 37) * 3);
            assert!(handy.len() <= 10);
        }
    }
}
