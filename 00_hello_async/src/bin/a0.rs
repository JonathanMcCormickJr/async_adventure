//! a0 — hello, async (solution)

use std::time::Duration;

async fn slow_greet(name: &str) -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    format!("hello, {name}")
}

#[tokio::main]
async fn main() {
    let msg = slow_greet("world").await;
    println!("{msg}");
}
