// https://rust-lang.github.io/async-book/part-guide/concurrency-primitives.html
// cargo run --example 08_ex

// !composing futures - Race/select

use tokio::select;
use tokio::time::{Duration, sleep};

/// Simulates an async task that takes some time and returns a value
async fn do_a_thing() -> i32 {
    // Pretend this is a long computation or I/O
    sleep(Duration::from_secs(3)).await;
    99 // Dummy result
}

/// Simulates a timeout future
async fn timeout() {
    // After 2 seconds, this future completes
    sleep(Duration::from_secs(2)).await;
}

/// Entry point of the async application
#[tokio::main]
async fn main() {
    select! {
        // If the computation finishes first, we get its result
        result = do_a_thing() => {
            println!("Computation completed and returned {result}");
        }

        // If the timeout finishes first, we cancel the computation
        _ = timeout() => {
            println!("Computation timed out");
        }
    }
}
