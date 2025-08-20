// https://rust-lang.github.io/async-book/part-guide/more-async-await.html
// cargo run --example 06_ex

// ! async blocks
// break and continue cannot go 'through' an async block like they can with regular blocks
// instead you have to use return
//
// `?` inside an async block will terminate execution of the future in the presence of an error,
// causing the awaited block to take the value of the error, but WON'T EXIT the surrounding function

#[tokio::main]
async fn main() {
    let s2 = async {
        // let q = question().await;
        let q = "Voulez-vous... avec moi ce soir...";
        format!("The question is : {q}")
    };

    let s1 = {
        let a = 42;
        format!("The answer is : {a}")
    };

    println!("{s1}"); // s1 is available right away

    let s2 = s2.await; // s2 is available AFTER .await
    println!("{s2}");

    println!("This is the end.");
}
