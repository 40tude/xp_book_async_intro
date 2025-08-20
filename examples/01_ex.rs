// https://rust-lang.github.io/async-book/intro.html

// Cargo.toml dependencies:
//      cargo add tokio --features full
//      cargo run --example 01_ex

// ! Hello

// Define an async function.
async fn say_hello() {
    println!("hello, world!");
}

#[tokio::main] // Boilerplate which lets us write `async fn main`, we'll explain it later.
async fn main() {
    // Call an async function and await its result.
    say_hello().await;
}
