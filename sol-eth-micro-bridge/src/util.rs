//! Utility helpers (place-holder for single-file playground)

use std::time::{SystemTime, UNIX_EPOCH};

/// Returns a dummy timestamp (seconds since Unix epoch)
pub fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// Prints a coloured log line (playground friendly)
pub fn log(msg: &str) {
    println!("[UTIL] {}", msg);
}