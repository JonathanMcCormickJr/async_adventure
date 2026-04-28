//! a5 — streams with bounded concurrency (solution)

use std::time::{Duration, Instant};

use futures::stream::{self, StreamExt};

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

    let results: Vec<(String, usize)> = stream::iter(urls)
        .map(fetch_url)
        .buffer_unordered(4)
        .collect()
        .await;

    for (url, ms) in results {
        println!("{url:>10} -> {ms}ms");
    }
    println!("elapsed: {:?}", start.elapsed());
}
