//! q6 — locks across .await
//!
//! `Cache` is shared between many concurrent tasks. Each one looks up a key
//! and on miss populates it from the async `slow_load`.
//!
//! The implementation below does not compile, and the error tells you why:
//!
//!     future cannot be sent between threads safely
//!     ...the trait `Send` is not implemented for
//!     `std::sync::MutexGuard<'_, HashMap<u64, String>>`
//!     ...future is not `Send` as this value is used across an await
//!
//! `tokio::spawn` requires its task future to be `Send`. The std
//! `MutexGuard` is intentionally `!Send` (POSIX requires the locking thread
//! to unlock). Because the guard is alive *across an .await*, the future
//! borrows it across a possible thread hop, which the compiler refuses.
//!
//! On a `current_thread` runtime + `spawn_local`, the same code would
//! compile but then deadlock: while the holder sleeps in `slow_load`, the
//! next task to call `lock()` parks the only runtime thread, and nothing
//! ever wakes the sleeper. Compile error and runtime deadlock are two
//! faces of the same rule: do not hold a `Mutex` guard across `.await`.
//!
//! Goal:
//!   - Restructure `Cache::get` so the guard is dropped before any `.await`.
//!   - On a miss, run the load with no lock held, then re-acquire to insert.
//!   - `entry(...).or_insert_with` keeps the second critical section
//!     race-tolerant if two tasks raced on the same missing key.
//!   - After the fix the program compiles and prints 20 cached values.
//!
//! Run with:  `cargo run -p async-locks --bin q6`

#![allow(unused)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

async fn slow_load(key: u64) -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    format!("value-for-{key}")
}

#[derive(Clone)]
struct Cache {
    inner: Arc<Mutex<HashMap<u64, String>>>,
}

impl Cache {
    fn new() -> Self {
        Self { inner: Arc::new(Mutex::new(HashMap::new())) }
    }

    async fn get(&self, key: u64) -> String {
        let mut guard = self.inner.lock().unwrap();
        if let Some(v) = guard.get(&key) {
            return v.clone();
        }
        // BUG: `guard` is alive across this .await.
        let v = slow_load(key).await;
        guard.insert(key, v.clone());
        v
    }
}

#[tokio::main]
async fn main() {
    let cache = Cache::new();
    let mut handles = Vec::new();
    for i in 0..20u64 {
        let c = cache.clone();
        handles.push(tokio::spawn(async move { c.get(i % 5).await }));
    }
    for h in handles {
        println!("{}", h.await.unwrap());
    }
}
