// https://rust-lang.github.io/async-book/part-guide/concurrency-primitives.html

// Cargo.toml dependencies:
//      cargo add reqwest --features json,gzip

// cargo run --example 09_ex

// !composing futures - Race/select II

use reqwest::Client;
use tokio::{
    select,
    time::{Duration, Instant},
};

/// Simple result type for our fetches
#[derive(Debug)]
struct FetchResult {
    url: String,
    status: Option<u16>,
    bytes: usize,
    elapsed_ms: u128,
    error: Option<String>,
}

/// Performs an HTTP GET and measures how long it took
async fn fetch_with_timing(client: Client, url: &str) -> FetchResult {
    // Start a timer for latency measurement
    let started = Instant::now();

    // Perform the GET request
    let outcome = client.get(url).send().await;

    match outcome {
        Ok(resp) => {
            let status = resp.status().as_u16();
            // Read the whole body (so we can measure payload size)
            match resp.bytes().await {
                Ok(body) => FetchResult {
                    url: url.to_string(),
                    status: Some(status),
                    bytes: body.len(),
                    elapsed_ms: started.elapsed().as_millis(),
                    error: None,
                },
                Err(e) => FetchResult {
                    url: url.to_string(),
                    status: Some(status),
                    bytes: 0,
                    elapsed_ms: started.elapsed().as_millis(),
                    error: Some(format!("body error: {e}")),
                },
            }
        }
        Err(e) => FetchResult {
            url: url.to_string(),
            status: None,
            bytes: 0,
            elapsed_ms: started.elapsed().as_millis(),
            error: Some(e.to_string()),
        },
    }
}

/// Entry point of the async app
#[tokio::main]
async fn main() {
    // Create a reusable HTTP client
    let client = Client::builder().user_agent("tokio-select-demo/1.0").build().expect("client");

    // Choose two URLs with distinct response times.
    // - httpbin delay simulates a slow endpoint
    // - example.com is usually quick
    let slow = "https://httpbin.org/delay/2"; // ~2s delay
    let fast = "https://example.com"; // typically fast

    // Spawn both fetches as tasks so they can run truly concurrently
    let mut t_slow = tokio::spawn(fetch_with_timing(client.clone(), slow));
    let mut t_fast = tokio::spawn(fetch_with_timing(client.clone(), fast));

    // Optional: enforce a global ceiling so we never hang forever
    let global_timeout = tokio::time::sleep(Duration::from_secs(5));

    // Use select! to pick the one that completes first
    select! {
        // First completion case: the "slow" task actually finished first
        res = &mut t_slow => {
            // Handle the JoinHandle result
            match res {
                Ok(first) => {
                    println!("FIRST DONE ➜ {}", first.url);
                    println!("  status: {:?}", first.status);
                    println!("  bytes: {}", first.bytes);
                    println!("  elapsed: {} ms", first.elapsed_ms);
                    if let Some(e) = first.error { println!("  error: {e}"); }

                    // Await the other task to get its outcome too
                    let second = t_fast.await.expect("join fast task");
                    println!("SECOND DONE ➜ {}", second.url);
                    println!("  status: {:?}", second.status);
                    println!("  bytes: {}", second.bytes);
                    println!("  elapsed: {} ms", second.elapsed_ms);
                    if let Some(e) = second.error { println!("  error: {e}"); }
                }
                Err(join_err) => {
                    eprintln!("Slow task join error: {join_err}");
                    // If slow failed to join, still await fast to not leak it
                    if let Ok(second) = t_fast.await {
                        println!("Other task completed (after slow join error) ➜ {}", second.url);
                    }
                }
            }
        }

        // First completion case: the "fast" task finished first (expected)
        res = &mut t_fast => {
            match res {
                Ok(first) => {
                    println!("FIRST DONE ➜ {}", first.url);
                    println!("  status: {:?}", first.status);
                    println!("  bytes: {}", first.bytes);
                    println!("  elapsed: {} ms", first.elapsed_ms);
                    if let Some(e) = first.error { println!("  error: {e}"); }

                    // Await the other task to get its outcome too
                    let second = t_slow.await.expect("join slow task");
                    println!("SECOND DONE ➜ {}", second.url);
                    println!("  status: {:?}", second.status);
                    println!("  bytes: {}", second.bytes);
                    println!("  elapsed: {} ms", second.elapsed_ms);
                    if let Some(e) = second.error { println!("  error: {e}"); }
                }
                Err(join_err) => {
                    eprintln!("Fast task join error: {join_err}");
                    // Still await slow to clean up
                    if let Ok(second) = t_slow.await {
                        println!("Other task completed (after fast join error) ➜ {}", second.url);
                    }
                }
            }
        }

        // Global timeout beats both requests
        _ = global_timeout => {
            eprintln!("GLOBAL TIMEOUT: neither request completed within the limit.");

            // Abort both tasks to avoid letting them run in the background
            t_slow.abort();
            t_fast.abort();
        }
    }
}
