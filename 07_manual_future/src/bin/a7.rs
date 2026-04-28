//! a7 — implementing Future by hand (solution)

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

pub struct Race<F1, F2> {
    a: F1,
    b: F2,
}

impl<F1, F2> Race<F1, F2> {
    pub fn new(a: F1, b: F2) -> Self {
        Self { a, b }
    }
}

impl<F1, F2, T> Future for Race<F1, F2>
where
    F1: Future<Output = T>,
    F2: Future<Output = T>,
{
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        // SAFETY: `a` and `b` are structurally pinned fields of `Race`. We
        // never move them out of `self` and we never hand out `&mut` to the
        // whole `Self` after this point. Dropping `Race` drops both fields
        // in place, satisfying the pin contract for `!Unpin` futures.
        let this = unsafe { self.get_unchecked_mut() };

        let a = unsafe { Pin::new_unchecked(&mut this.a) };
        if let Poll::Ready(v) = a.poll(cx) {
            return Poll::Ready(v);
        }

        let b = unsafe { Pin::new_unchecked(&mut this.b) };
        if let Poll::Ready(v) = b.poll(cx) {
            return Poll::Ready(v);
        }

        Poll::Pending
    }
}

#[tokio::main]
async fn main() {
    let fast = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        "fast"
    };
    let slow = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        "slow"
    };
    let winner = Race::new(fast, slow).await;
    println!("winner: {winner}");
}
