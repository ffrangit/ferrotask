#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use ferrotask_core as _;
use ferrotask_windows as _;

fn main() {
    println!("ferrotask");
}
