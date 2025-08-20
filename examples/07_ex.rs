// https://rust-lang.github.io/async-book/part-guide/concurrency-primitives.html
// cargo run --example 07_ex

// !composing futures - join threads

use tokio::join;
use tokio::time::{Duration, sleep};

/// Simulates an async task that does some work and returns a result.
async fn do_a_thing() -> i32 {
    // Pretend this is some I/O or computation
    sleep(Duration::from_secs(1)).await;
    42 // Return a dummy result
}

/// Entry point of the async application
#[tokio::main]
async fn main() {
    // Run two async tasks concurrently using join!
    let (result_1, result_2) = join!(do_a_thing(), do_a_thing());

    // Use the results
    println!("Task 1 result: {result_1}");
    println!("Task 2 result: {result_2}");

    // Combine the results
    println!("Sum of results: {}", result_1 + result_2);
}
