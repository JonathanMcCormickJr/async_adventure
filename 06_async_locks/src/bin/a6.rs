//! a6 — locks across .await (solution)

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

async fn slow_load(key: u64) -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    format!("value-for-{key}")
}

#[derive(Clone)]
struct Cache {
    inner: Arc<Mutex<HashMap<u64, String>>>,
}

impl Cache {
    fn new() -> Self {
        Self { inner: Arc::new(Mutex::new(HashMap::new())) }
    }

    async fn get(&self, key: u64) -> String {
        {
            let guard = self.inner.lock().unwrap();
            if let Some(v) = guard.get(&key) {
                return v.clone();
            }
        }

        let v = slow_load(key).await;

        let mut guard = self.inner.lock().unwrap();
        guard.entry(key).or_insert_with(|| v.clone()).clone()
    }
}

#[tokio::main]
async fn main() {
    let cache = Cache::new();
    let mut handles = Vec::new();
    for i in 0..20u64 {
        let c = cache.clone();
        handles.push(tokio::spawn(async move { c.get(i % 5).await }));
    }
    for h in handles {
        println!("{}", h.await.unwrap());
    }
}
