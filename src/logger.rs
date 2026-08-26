#![allow(dead_code)]

use chrono::Local;

fn log(level: &str, message: &str) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
    // Important: Use eprintln! so stderr is used, keeping stdout clean for MCP JSON-RPC protocol
    eprintln!("[{timestamp}] [{level}] {message}");
}

pub fn info(message: &str) {
    log("INFO", message);
}

pub fn warn(message: &str) {
    log("WARN", message);
}

pub fn error(message: &str) {
    log("ERROR", message);
}
