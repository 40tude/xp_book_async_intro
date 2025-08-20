// https://rust-lang.github.io/async-book/part-guide/concurrency-primitives.html

// Cargo.toml dependencies:
//      cargo add tokio_stream

// cargo run --example 11_ex

// !composing futures - Race/select loop with global timout
// We may want to reuse a future, not just a stream, across iterations.
// For example, we may want to race against a timeout future where the timeout applies to all iterations rather than applying a new timeout for each iteration.
// This is possible by creating the future outside of the loop and referencing it

// Why this solves the “reuse a future” problem
//      Futures are single-use: once a future completes, it’s done.
//      If you put time::sleep(...) inside the loop, you create a new timeout each iteration, which means each iteration gets its own fresh deadline (per-iteration timeout).
//      By creating timeout outside the loop and polling &mut timeout, you keep one shared deadline that applies to the entire loop (a global timeout).
//      Pinning is required because select! may move its operands. Reusing the same future by reference across iterations requires it to have a stable address (tokio::pin!).

// Quick mental model
//      Per-iteration timeout (fresh each time):
//          Put time::sleep(dur) inside the loop → each iteration races with a new sleep.
//          Good for “every item must arrive within X ms”.
//      Global timeout (shared across all iterations):
//          Put time::sleep(dur) outside the loop and poll &mut it → one deadline for the whole loop.
//          Good for “finish everything within X seconds total”.

use tokio::time::{self, Duration};
use tokio_stream::{StreamExt, wrappers::IntervalStream};

#[tokio::main]
async fn main() {
    // Create a periodic source that ticks every 400 ms
    let interval = time::interval(Duration::from_millis(400));
    let mut stream = IntervalStream::new(interval);

    // Create ONE shared timeout for the whole loop (a global deadline)
    let timeout = time::sleep(Duration::from_secs(3));
    tokio::pin!(timeout); // Pin once so we can poll it by &mut across iterations

    // We'll keep a simple local counter instead of stream combinators
    let mut idx: usize = 0;

    loop {
        tokio::select! {
            // Poll the next tick from the stream
            item = stream.next() => {
                match item {
                    Some(_) => {
                        // NOTE: Using a local counter avoids Iterator-vs-Stream trait confusion
                        println!("received: {idx}");
                        idx += 1;
                    }
                    None => {
                        println!("stream ended");
                        break;
                    }
                }
            }

            // Poll the same timeout future by reference (shared deadline)
            _ = &mut timeout => {
                println!("time out!");
                break;
            }
        }
    }
}
