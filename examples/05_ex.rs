// https://rust-lang.github.io/async-book/part-guide/more-async-await.html
// does not compile

// ! Cancellation
// From the perspective of writing async code (in async functions, blocks, futures, etc.),
// the code might stop executing at any await (including hidden ones in macros) and never start again.
// In order for your code to be correct (specifically to be cancellation safe),
// it must work correctly whether it completes normally or whether it terminates at any await point1.

use tokio::{
    spawn,
    time::{Duration, sleep},
};

async fn some_function(input: Option<Input>) {
    let Some(input) = input else {
        return; // Might terminate here (`return`).
    };

    let x = foo(input)?; // Might terminate here (`?`).

    let y = bar(x).await; // Might terminate here (`await`).

    // ...

    //                       Might terminate here (implicit return).
}

#[tokio::main]
async fn main() {
    let handle1 = spawn(some_function());

    let _ = handle1.await;

    println!("!");
}
