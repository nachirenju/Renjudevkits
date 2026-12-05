//! Independent native tactical transport for WASM/native parity tests.
use std::io::{self, BufRead};
fn main() {
    for line in io::stdin().lock().lines() {
        println!(
            "{}",
            renju_session::analyze_json(&line.unwrap(), std::sync::Arc::default())
        );
    }
}
