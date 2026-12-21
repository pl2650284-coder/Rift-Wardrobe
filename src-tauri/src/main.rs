#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--daily-limit-guard" {
            if let Some(config_path) = args.next() {
                lol_skin_assistant_lib::run_daily_limit_guard(PathBuf::from(config_path));
                return;
            }
        }
    }
    lol_skin_assistant_lib::run();
}
