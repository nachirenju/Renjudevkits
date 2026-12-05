//! JSON-lines transport probe used to compare actual WASM and native session stores.
use std::io::{self, BufRead};
fn main() {
    let store = renju_tauri::SessionStore::default();
    for line in io::stdin().lock().lines() {
        println!("{}", store.execute("test", &line.unwrap()));
    }
}
