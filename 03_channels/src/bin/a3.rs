//! a3 — producer / consumer over mpsc (solution)

use tokio::sync::mpsc;

async fn producer(tx: mpsc::Sender<u64>) {
    for i in 0..100u64 {
        if tx.send(i).await.is_err() {
            return;
        }
    }
}

async fn consumer(mut rx: mpsc::Receiver<u64>) -> u64 {
    let mut sum = 0;
    while let Some(v) = rx.recv().await {
        sum += v;
    }
    sum
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(8);
    let prod = tokio::spawn(producer(tx));
    let cons = tokio::spawn(consumer(rx));
    prod.await.unwrap();
    let sum = cons.await.unwrap();
    println!("sum = {sum}");
}
