// https://rust-lang.github.io/async-book/part-guide/concurrency-primitives.html

// Cargo.toml dependencies:
//      cargo add tokio_stream

// cargo run --example 10_ex

// !composing futures - Race/select loop

use tokio::time::{self, Duration};
use tokio_stream::{StreamExt, iter};

#[tokio::main]
async fn main() {
    // Create a simple stream of integers
    let mut stream = iter(1..=5);

    loop {
        tokio::select! {
            result = stream.next() => {
                match result {
                    Some(x) => println!("received: {x}"),
                    None => {
                        println!("stream ended");
                        break;
                    }
                }
            }
            _ = time::sleep(Duration::from_secs(2)) => {
                println!("time out!");
                break;
            }
        }
    }
}
