//! The `bomscan` command line: the argument parser ([`cli`]) and the
//! self-updater ([`updater`]).
//!
//! Both live in this library target, not only in the binary, so that unit
//! tests, proptest invariants and fuzz targets can reach every flag and every
//! pure function of the update path. The `bomscan` binary is a thin shell
//! over them.
//!
//! Self-update is a mandatory part of every build: `self_update` is a plain
//! dependency and no cargo feature removes it. `--no-self-update` and
//! `BOMSCAN_NO_SELF_UPDATE` turn it off at run time.

pub mod cli;
pub mod updater;
