//! q3 — producer / consumer over mpsc
//!
//! A producer task generates values 0..100. A consumer task aggregates the
//! sum. They communicate over a bounded mpsc channel of capacity 8 so that
//! backpressure shows up naturally if the consumer falls behind.
//!
//! Goal:
//!   - Build the channel with `tokio::sync::mpsc::channel(8)`.
//!   - Implement `producer` to send 0..100, returning early if the receiver
//!     is dropped.
//!   - Implement `consumer` to drain values until the channel closes and
//!     return the running sum.
//!   - Wire them up in `main`, spawn both, and print the final sum.
//!
//! Run with:  `cargo run -p channels --bin q3`

#![allow(unused)]

use tokio::sync::mpsc;

async fn producer(_tx: mpsc::Sender<u64>) {
    todo!("send 0..100 across `tx`; bail out if the receiver is gone")
}

async fn consumer(_rx: mpsc::Receiver<u64>) -> u64 {
    todo!("recv from `rx` until the channel closes; return the running sum")
}

#[tokio::main]
async fn main() {
    todo!("create mpsc::channel(8), spawn producer + consumer, await both, print the sum")
}
