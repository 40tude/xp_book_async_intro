// https://rust-lang.github.io/async-book/part-guide/async-await.html
// cargo run --example 04_ex

// ! join tasks
// The final exclamation mark ('!') will always be printed last
// Run the program a few times you should see both orderings.
// The awaited join handles are a limit on the concurrency

use tokio::{
    spawn,
    time::{Duration, sleep},
};

async fn say_hello() {
    // Wait for a while before printing to make it a more interesting race.
    sleep(Duration::from_millis(100)).await;
    println!("hello");
}

async fn say_world() {
    sleep(Duration::from_millis(100)).await;
    println!("world");
}

#[tokio::main]
async fn main() {
    let handle1 = spawn(say_hello());
    let handle2 = spawn(say_world());

    let _ = handle1.await;
    let _ = handle2.await;

    println!("!");
}
