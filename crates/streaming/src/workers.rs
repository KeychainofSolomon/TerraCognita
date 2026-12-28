//! Background threads that make patches, most urgent first.

use std::collections::HashSet;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use tc_worldgen::{PatchData, PatchId, Planet};

pub struct Request {
    /// Lower comes first.
    pub urgency: f64,
    pub id: PatchId,
}

#[derive(Default)]
struct Queue {
    /// Least urgent first, so that taking from the end is cheap.
    waiting: Vec<Request>,
    /// Being made, or made and not yet collected.
    under_way: HashSet<PatchId>,
    stop: bool,
}

struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
}

impl Shared {
    fn lock(&self) -> std::sync::MutexGuard<'_, Queue> {
        // A worker that crashed leaves the queue itself intact.
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Workers {
    shared: Arc<Shared>,
    done: Receiver<PatchData>,
}

impl Workers {
    pub fn start(planet: Planet, count: usize, settle_in: fn()) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::default(),
            wake: Condvar::new(),
        });
        let (send, done) = channel();
        for i in 0..count.max(1) {
            let (shared, send, planet) = (shared.clone(), send.clone(), planet.clone());
            std::thread::Builder::new()
                .name(format!("worldgen {i}"))
                .spawn(move || {
                    settle_in();
                    work(planet, &shared, &send);
                })
                .expect("the system can start a thread");
        }
        Self { shared, done }
    }

    /// Replaces the whole waiting list. Whatever is no longer wanted is thereby
    /// cancelled, unless a worker already started on it. Returns how many
    /// patches are waiting or being made.
    pub fn replace_requests(&self, mut requests: Vec<Request>) -> usize {
        requests.sort_unstable_by(|a, b| {
            b.urgency
                .total_cmp(&a.urgency)
                .then_with(|| b.id.cmp(&a.id))
        });
        let mut q = self.shared.lock();
        requests.retain(|r| !q.under_way.contains(&r.id));
        q.waiting = requests;
        let total = q.waiting.len() + q.under_way.len();
        if !q.waiting.is_empty() {
            self.shared.wake.notify_all();
        }
        total
    }

    pub fn finished(&self, limit: usize) -> Vec<PatchData> {
        let done: Vec<PatchData> = self.done.try_iter().take(limit).collect();
        if !done.is_empty() {
            let mut q = self.shared.lock();
            for p in &done {
                q.under_way.remove(&p.id);
            }
        }
        done
    }
}

impl Drop for Workers {
    fn drop(&mut self) {
        let mut q = self.shared.lock();
        q.stop = true;
        q.waiting.clear();
        drop(q);
        self.shared.wake.notify_all();
    }
}

fn work(planet: Planet, shared: &Shared, send: &Sender<PatchData>) {
    loop {
        let id = {
            let mut q = shared.lock();
            loop {
                if q.stop {
                    return;
                }
                if let Some(r) = q.waiting.pop() {
                    q.under_way.insert(r.id);
                    break r.id;
                }
                q = shared.wake.wait(q).unwrap_or_else(PoisonError::into_inner);
            }
        };
        if send.send(PatchData::generate(&planet, id)).is_err() {
            return;
        }
    }
}
