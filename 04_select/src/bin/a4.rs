//! a4 — select! racing and structured cancellation (solution)

#![allow(dead_code)]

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
    tokio::select! {
        result = slow_query() => Outcome::Done(result),
        _ = tokio::time::sleep(Duration::from_millis(250)) => Outcome::TimedOut,
        _ = tokio::signal::ctrl_c() => Outcome::Cancelled,
    }
}

#[tokio::main]
async fn main() {
    for i in 0..5 {
        println!("attempt {i}: {:?}", query_with_budget().await);
    }
}
