#![no_main]
//! The `bomscan` parser never panics on any argument vector, and a parsed
//! command line never asks for both update actions.
use bomscan_cli::cli::{Cli, UpdateAction};
use clap::Parser;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let args = std::iter::once("bomscan").chain(text.split('\0').take(32));
    if let Ok(cli) = Cli::try_parse_from(args) {
        match cli.update_action() {
            Some(UpdateAction::Check) => assert!(cli.check_update && !cli.self_update),
            Some(UpdateAction::Install) => assert!(cli.self_update && !cli.check_update),
            None => assert!(!cli.check_update && !cli.self_update),
        }
    }
});
