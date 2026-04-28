//! a2 — fan-out fetches with try_join! (solution)

#![allow(dead_code)]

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

async fn fetch_user_profile(uid: u64) -> Result<Profile, FetchError> {
    let (name, email, avatar_url) = tokio::try_join!(
        fetch_name(uid),
        fetch_email(uid),
        fetch_avatar_url(uid),
    )?;
    Ok(Profile { name, email, avatar_url })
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
