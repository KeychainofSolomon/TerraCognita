//! Starting up: what is done, how long it takes, and what to tell meanwhile.
//!
//! Every stage is timed and told in the log, on every computer, so that a slow
//! start on another machine can be read there and need not be guessed at.

use std::sync::Mutex;
use std::time::Instant;

/// The stage begun last, for whoever waits before the window.
static NOW: Mutex<&'static str> = Mutex::new("");

/// What is being done.
pub fn doing() -> &'static str {
    *NOW.lock().unwrap_or_else(|e| e.into_inner())
}

/// Does one stage of the start, and tells how long it took.
pub fn stage<T>(name: &'static str, work: impl FnOnce() -> T) -> T {
    *NOW.lock().unwrap_or_else(|e| e.into_inner()) = name;
    let began = Instant::now();
    let done = work();
    tracing::info!(
        "start: {name}, {:.0} ms",
        began.elapsed().as_secs_f64() * 1000.0
    );
    done
}
