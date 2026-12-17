//! Self-update is part of every build (skills/rust-self-update, Rule 1).
//! This test stops compiling if `self_update` is ever made optional or put
//! behind a cargo feature.

#[test]
fn self_update_is_linked_unconditionally() {
    let target: fn() -> &'static str = self_update::get_target;
    assert!(!target().is_empty());
    let _ = bomscan_cli::updater::check_with;
}
