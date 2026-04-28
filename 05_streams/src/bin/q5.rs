//! q5 — streams with bounded concurrency
//!
//! Given a batch of urls, `fetch_url` simulates a network call whose latency
//! grows with the input size. We want every url fetched, but with at most
//! four in flight at any moment, and we want to start consuming responses
//! as they finish — not wait for the slowest one before any can be returned.
//!
//! Goal:
//!   - Build a `Stream` from `urls` with `futures::stream::iter`.
//!   - Map each url through `fetch_url`.
//!   - Run up to 4 concurrently with `buffer_unordered(4)` so completion
//!     order is by speed, not input order.
//!   - Collect into `Vec<(String, usize)>`.
//!
//! Hint: pull `StreamExt` into scope.
//!
//! Run with:  `cargo run -p streams-buffered --bin q5`

#![allow(unused)]

use std::time::{Duration, Instant};

async fn fetch_url(url: String) -> (String, usize) {
    let delay = url.len() as u64 * 50;
    tokio::time::sleep(Duration::from_millis(delay)).await;
    (url, delay as usize)
}

#[tokio::main]
async fn main() {
    let urls: Vec<String> = ["a", "abcd", "ab", "abcdef", "abc", "abcde", "abcdefg", "ab"]
        .into_iter()
        .map(String::from)
        .collect();

    let start = Instant::now();

    let _results: Vec<(String, usize)> = todo!(
        "build a buffered stream over `urls`, map through `fetch_url`, \
         buffer_unordered(4), and collect"
    );

    #[allow(unreachable_code)]
    {
        for (url, ms) in _results {
            println!("{url:>10} -> {ms}ms");
        }
        println!("elapsed: {:?}", start.elapsed());
    }
}
