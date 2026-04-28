//! a1 — concurrent tasks (solution)

use std::time::{Duration, Instant};

async fn slow_job(id: u32) -> u32 {
    tokio::time::sleep(Duration::from_millis(500)).await;
    id * id
}

#[tokio::main]
async fn main() {
    let start = Instant::now();

    let h1 = tokio::spawn(slow_job(1));
    let h2 = tokio::spawn(slow_job(2));
    let h3 = tokio::spawn(slow_job(3));

    let a = h1.await.unwrap();
    let b = h2.await.unwrap();
    let c = h3.await.unwrap();

    println!("results: {a}, {b}, {c}");
    println!("elapsed: {:?}", start.elapsed());
}
