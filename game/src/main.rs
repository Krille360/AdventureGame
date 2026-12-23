#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(dead_code)]
mod actors;
mod lab;
mod world;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--lab") {
        return lab::run(&args);
    }
    if args.first().is_some_and(|a| a == "--view") {
        return lab::view(&args);
    }
}
