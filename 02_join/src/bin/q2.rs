//! q2 — fan-out fetches with try_join!
//!
//! A user profile is assembled from three independent backend calls. They
//! should run concurrently and short-circuit on the first error.
//!
//! Goal:
//!   - Implement `fetch_user_profile` so it runs `fetch_name`, `fetch_email`,
//!     and `fetch_avatar_url` concurrently.
//!   - On any error, the whole call fails fast (no need to wait for the
//!     others).
//!   - On success, build and return the `Profile`.
//!
//! Hint: `tokio::try_join!`.
//!
//! Run with:  `cargo run -p try-join --bin q2`

#![allow(unused)]

use std::time::Duration;

#[derive(Debug)]
struct Profile {
    name: String,
    email: String,
    avatar_url: String,
}

#[derive(Debug)]
struct FetchError(&'static str);

impl std::fmt::Display for FetchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "upstream {} failed", self.0)
    }
}

impl std::error::Error for FetchError {}

async fn fetch_name(uid: u64) -> Result<String, FetchError> {
    tokio::time::sleep(Duration::from_millis(150)).await;
    Ok(format!("user_{uid}"))
}

async fn fetch_email(uid: u64) -> Result<String, FetchError> {
    tokio::time::sleep(Duration::from_millis(200)).await;
    Ok(format!("user_{uid}@example.com"))
}

async fn fetch_avatar_url(uid: u64) -> Result<String, FetchError> {
    tokio::time::sleep(Duration::from_millis(180)).await;
    if uid % 7 == 0 {
        Err(FetchError("avatar"))
    } else {
        Ok(format!("https://cdn.example.com/{uid}.png"))
    }
}

async fn fetch_user_profile(_uid: u64) -> Result<Profile, FetchError> {
    todo!("run all three fetches concurrently with try_join! and assemble Profile")
}

#[tokio::main]
async fn main() {
    for uid in [1u64, 7, 42] {
        match fetch_user_profile(uid).await {
            Ok(p) => println!("uid={uid}: {p:?}"),
            Err(e) => println!("uid={uid}: {e}"),
        }
    }
}
