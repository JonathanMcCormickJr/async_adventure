//! q4 — select! racing and structured cancellation
//!
//! `slow_query` represents a backend call of unpredictable latency. The
//! caller will give it at most 250ms. If the user hits Ctrl+C at any point,
//! the whole operation must abort immediately and return early.
//!
//! Goal:
//!   - Implement `query_with_budget` so it concurrently races:
//!       * the work itself (`slow_query`)
//!       * a 250ms timeout (`tokio::time::sleep`)
//!       * a Ctrl+C signal (`tokio::signal::ctrl_c`)
//!     and returns the matching `Outcome` for whichever fires first.
//!   - The losing branches are dropped, which cancels them — that is the
//!     whole point of `tokio::select!`.
//!
//! Run with:  `cargo run -p select-race --bin q4`
//! While running, try pressing Ctrl+C mid-loop.

#![allow(unused)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[derive(Debug)]
enum Outcome {
    Done(String),
    TimedOut,
    Cancelled,
}

static COUNT: AtomicUsize = AtomicUsize::new(0);

async fn slow_query() -> String {
    let pattern = [50u64, 150, 220, 350, 100];
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    let jitter = pattern[n % pattern.len()];
    tokio::time::sleep(Duration::from_millis(jitter)).await;
    format!("ok in {jitter}ms")
}

async fn query_with_budget() -> Outcome {
    todo!("race slow_query against a 250ms timer and ctrl_c using tokio::select!")
}

#[tokio::main]
async fn main() {
    for i in 0..5 {
        println!("attempt {i}: {:?}", query_with_budget().await);
    }
}
