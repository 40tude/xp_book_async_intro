// https://rust-lang.github.io/async-book/part-guide/concurrency-primitives.html

// Cargo.toml dependencies:
//      cargo add futures-util

// cargo run --example 12_ex

// !composing futures - Race/select loop with rolling timeout

use tokio::time::{self, Duration, Instant};
use tokio_stream::wrappers::IntervalStream;
// Bring stream combinators like enumerate/map/next for Streams
use futures_util::StreamExt;

#[tokio::main]
async fn main() {
    // Periodic stream of ticks (Instant)
    let interval = time::interval(Duration::from_millis(400));
    let mut stream = IntervalStream::new(interval)
        .enumerate() // (usize, Instant)
        .map(|(i, _)| i); // usize

    let idle_window = Duration::from_secs(2);
    let timeout = time::sleep(idle_window);
    tokio::pin!(timeout); // Pin once, reuse forever

    loop {
        tokio::select! {
            result = stream.next() => {
                match result {
                    Some(i) => {
                        println!("received: {i}"); // i is usize, Display is fine
                        // Reset the same pinned Sleep to now + idle_window
                        timeout.as_mut().reset(Instant::now() + idle_window);
                    }
                    None => {
                        println!("stream ended");
                        break;
                    }
                }
            }
            _ = &mut timeout => {
                println!("idle timeout (no items for {idle_window:?})!");
                break;
            }
        }
    }
}
