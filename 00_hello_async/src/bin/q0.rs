//! q0 — hello, async
//!
//! The first rung. `slow_greet` is synchronous and the runtime is missing.
//!
//! Goals:
//!   1. Turn `slow_greet` into an `async fn` that uses `tokio::time::sleep`
//!      instead of `std::thread::sleep`.
//!   2. Turn `main` into a tokio entry point and `.await` the future.
//!
//! Run with:  `cargo run -p hello-async --bin q0`

#![allow(unused)]

use std::time::Duration;

fn slow_greet(name: &str) -> String {
    std::thread::sleep(Duration::from_millis(100));
    format!("hello, {name}")
}

fn main() {
    let msg = slow_greet("world");
    println!("{msg}");
}
