//! The update flags of the real `bomscan` binary. No test here reaches the
//! network: each one stops before the updater runs.

use assert_cmd::Command;
use predicates::str::contains;

fn bomscan() -> Command {
    let mut cmd = Command::cargo_bin("bomscan").unwrap();
    cmd.env_remove("BOMSCAN_NO_SELF_UPDATE");
    cmd
}

#[test]
fn self_update_refused_by_the_flag_exits_3() {
    bomscan()
        .args(["--self-update", "--no-self-update"])
        .assert()
        .code(3)
        .stderr(contains("disabled by policy"));
}

#[test]
fn self_update_refused_by_the_environment_exits_3() {
    for value in ["1", "true", "YES", "on"] {
        bomscan()
            .arg("--self-update")
            .env("BOMSCAN_NO_SELF_UPDATE", value)
            .assert()
            .code(3)
            .stderr(contains("BOMSCAN_NO_SELF_UPDATE"));
    }
}

#[test]
fn check_and_install_together_exit_2() {
    bomscan()
        .args(["--check-update", "--self-update"])
        .assert()
        .code(2);
}

#[test]
fn no_subcommand_and_no_action_prints_usage_and_exits_2() {
    bomscan()
        .assert()
        .code(2)
        .stdout(contains("--check-update"));
    bomscan().arg("--no-self-update").assert().code(2);
}

#[test]
fn help_lists_the_update_flags() {
    bomscan()
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("--self-update"))
        .stdout(contains("--no-self-update"))
        .stdout(contains("BOMSCAN_NO_SELF_UPDATE"));
}

#[test]
fn the_policy_flag_does_not_block_ordinary_commands() {
    bomscan()
        .args(["--no-self-update", "version"])
        .assert()
        .success()
        .stdout(contains(env!("CARGO_PKG_VERSION")));
}
