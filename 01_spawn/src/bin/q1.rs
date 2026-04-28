//! q1 — concurrent tasks
//!
//! Three independent jobs each take ~500ms. Run sequentially the program
//! takes ~1500ms. Make them run concurrently so wall-clock drops to ~500ms.
//!
//! Goal:
//!   - Spawn each `slow_job` onto the runtime with `tokio::spawn`.
//!   - Await all three `JoinHandle`s and print their results.
//!
//! Run with:  `cargo run -p spawn-tasks --bin q1`

use std::time::{Duration, Instant};

async fn slow_job(id: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(500)).await;
    id * id
}

#[tokio::main]
async fn main() {
    let start = Instant::now();

    // TODO: replace this sequential code with three concurrent spawns.
    let a = slow_job(1).await;
    let b = slow_job(2).await;
    let c = slow_job(3).await;

    println!("results: {a}, {b}, {c}");
    println!("elapsed: {:?}", start.elapsed());
}
