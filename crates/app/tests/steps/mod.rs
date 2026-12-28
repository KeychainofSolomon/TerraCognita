//! For tests that draw: each says what it is at.

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// When the first step was told.
static BEGAN: OnceLock<Instant> = OnceLock::new();
/// What the test is at, and since when.
static AT: Mutex<Option<(String, Instant)>> = Mutex::new(None);

/// Says what comes next. Nothing here may last for longer than ten minutes:
/// whoever waited for a card that never answers would wait for ever, and
/// nobody would learn for what.
pub fn next(what: impl Into<String>) {
    let what = what.into();
    let began = *BEGAN.get_or_init(Instant::now);
    eprintln!("{:>5.0} s, next: {what}", began.elapsed().as_secs_f64());
    let first = AT.lock().unwrap().replace((what, Instant::now())).is_none();
    if first {
        std::thread::spawn(|| {
            loop {
                std::thread::sleep(Duration::from_secs(5));
                if let Some((what, since)) = &*AT.lock().unwrap()
                    && since.elapsed() > Duration::from_secs(300)
                {
                    eprintln!("STUCK for ten minutes at: {what}");
                    std::process::exit(101);
                }
            }
        });
    }
}
