#!/usr/bin/env bash
#
# License: All content is licensed under the terms of the <Apache 2.0>
# Developed on: Debian 13.x; macOS Sequoia (x86_64 and arm64, Homebrew Bash)
# Tested on:    Debian 13.x; macOS Sequoia (x86_64 and arm64, Homebrew Bash)
#
# ndaal Bash Boilerplate — strict mode, signal handling, deterministic env.
# Designed for Bash >= 4.4 on Linux (Debian 12/13) and macOS (Homebrew Bash).
#
# @file create_release_on_crates.io.sh
# @brief Publish bomscan-core and then bomscan to crates.io from a git-free staging copy.
# @description
#   Publishes the two public crates of the workspace in dependency order:
#   `bomscan-core` (crates/bomscan-core) first, then `bomscan`
#   (crates/bomscan-cli). `bomscan-server` has `publish = false` and is never
#   published. The version is `[workspace.package] version` of the root
#   Cargo.toml; `[workspace.dependencies] bomscan-core` must carry the same
#   version, or the run stops before anything is uploaded.
#
#   Why a staging copy: this repository's automation sets `.git/HEAD` to the
#   invalid ref `refs/heads/.invalid`. `cargo build` does not care, but
#   `cargo package` and `cargo publish` stamp VCS information through libgit2,
#   which cannot resolve that HEAD and aborts. The script therefore copies the
#   publish set into a temporary directory with no `.git`, keeping the
#   workspace layout (the crates' `readme = "../../README.md"` resolves from
#   the crate directory):
#
#   - root: Cargo.toml, Cargo.lock, README.md, LICENSE, NOTICE, CHANGELOG.md
#     and .cargo/config.toml (the ELF hardening flags of the verify build);
#   - crates/bomscan-core, crates/bomscan-cli and crates/bomscan-server
#     (the last only to keep the workspace and Cargo.lock valid), each
#     without its target directory and without the nested fuzz, hfuzz and afl
#     workspaces.
#
#   cargo finds no VCS there, so `--allow-dirty` is only belt and braces;
#   `--locked` uses the copied Cargo.lock. The verify builds reuse
#   `target/release-staging` of the repository unless CARGO_TARGET_DIR is set.
#
#   Steps:
#
#   1. Refuse unless `--confirm` (or `--yes`) or `--dry-run` is given:
#      a crates.io upload cannot be undone.
#   2. Ask the crates.io API whether each crate's version is already
#      published (User-Agent `bomscan-release-script`); published crates are
#      skipped, so a re-run after a partial publish finishes the job.
#   3. Real run only: require a registry token and pass the advisory gate
#      (`cargo deny check advisories` and `cargo audit`).
#   4. `--dry-run`: one multi-package
#      `cargo publish -p bomscan-core -p bomscan --dry-run --locked` (cargo
#      1.90 or newer), which verifies `bomscan` against the locally packaged
#      `bomscan-core`, so the dry-run works before `bomscan-core` exists on
#      crates.io. Nothing is uploaded.
#   5. Real run: `cargo publish -p bomscan-core --locked`, then poll the
#      crates.io sparse index until `bomscan-core <version>` is visible
#      (bounded by CRATES_POLL_TIMEOUT), then `cargo publish -p bomscan --locked`.
#
#   Options:
#
#   - `-h`, `--help`, `-V`, `--version`, `-v`, `--verbose`, `-q`, `--quiet`,
#     `-l FILE`, `--log FILE`, `--no-emoji`: the canonical ndaal options.
#   - `--dry-run`: package and verify both crates; upload nothing.
#   - `--confirm`, `--yes`: publish for real.
#
#   Environment:
#
#   - `CARGO_REGISTRY_TOKEN`: crates.io token (else `cargo login` credentials).
#   - `CRATES_DRY_RUN=1`: same as `--dry-run`.
#   - `CRATES_POLL_TIMEOUT` (default 600) and `CRATES_POLL_INTERVAL`
#     (default 15): seconds to wait for `bomscan-core` in the index.
#   - `BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS=1`: publish although cargo-deny or
#     cargo-audit is not installed (not recommended).
#
#   Exit status:
#
#   - 0: published, verified (dry-run), or nothing left to publish.
#   - 1: a check, the advisory gate, packaging or the upload failed.
#   - 2: cargo or curl is missing, or a `-l`/`--log` path guard failed.
#   - 3: refused: neither `--confirm` nor `--dry-run` was given.
#   - 64: usage error.
#
#   Example:
#
#   ```bash
#   bash release/create_release_on_crates.io.sh --dry-run
#   bash release/create_release_on_crates.io.sh --confirm
#   ```

# -------------------
# Bash version check + auto-reexec into Homebrew bash on macOS — MUST be
# FIRST, before any 4.4+ feature is used.
#
# Linux (Debian 12 bookworm): bash 5.2  (system default)
# Linux (Debian 13 trixie):   bash 5.2  (system default)
# macOS (system bash):        bash 3.2.57  (Apple, GPLv2-frozen) — INCOMPATIBLE
# macOS (Homebrew):           bash >= 5.x  — works
#
# We require 4.4 specifically for `shopt -s inherit_errexit`.  When the
# current bash is too old we transparently re-exec into Homebrew bash so
# `bash script.sh` and `./script.sh` Just Work on macOS without forcing
# the operator to point at /opt/homebrew/bin/bash or /usr/local/bin/bash
# every time.  Falls through to the explicit error only when no modern
# bash is on disk.
#
# Everything in this block must be bash-3.2-compatible — it runs in the
# old interpreter.
# -------------------
if ((BASH_VERSINFO[0] < 4)) \
	|| { ((BASH_VERSINFO[0] == 4)) && ((BASH_VERSINFO[1] < 4)); }; then
	# Guard against an infinite re-exec loop: only attempt the re-exec
	# the FIRST time the script runs.  If the re-exec target is itself
	# too old, fall through to the human error message below.
	if [[ -z "${NDAAL_BASH_REEXEC_GUARD:-}" ]]; then
		for ndaal_cand in \
			/opt/homebrew/bin/bash \
			/usr/local/bin/bash \
			"${HOMEBREW_PREFIX:+${HOMEBREW_PREFIX}/bin/bash}"; do
			if [[ -n "${ndaal_cand}" && -x "${ndaal_cand}" ]]; then
				# shellcheck disable=SC2016  # intentional: ${BASH_VERSINFO[0]} must expand inside the candidate bash, not here
				ndaal_cand_major="$("${ndaal_cand}" -c \
					'printf "%s" "${BASH_VERSINFO[0]}"' 2> /dev/null \
					|| printf "%s" 0)"
				if [[ "${ndaal_cand_major}" =~ ^[0-9]+$ ]] \
					&& ((ndaal_cand_major >= 4)); then
					export NDAAL_BASH_REEXEC_GUARD=1
					exec "${ndaal_cand}" "${BASH_SOURCE[0]}" "${@}"
				fi
			fi
		done
	fi
	# No glyph here: this is the pre-bootstrap path.  It can run under bash
	# 3.2, BEFORE the emoji gate below has been evaluated, so there is no
	# NDAAL_MARK_FAIL to interpolate.  The "Error:" label carries the meaning.
	printf "Error: bash >= 4.4 required (have %s).\n" "${BASH_VERSION}" >&2
	# Capture uname separately (SC2312) — never inline a command in [[ ]]
	# under enable=all because errexit cannot see the return value.
	ndaal_kernel="$(uname -s)"
	if [[ "${ndaal_kernel}" == "Darwin" ]]; then
		printf "  On macOS Apple ships bash 3.2 — install a current Bash via Homebrew:\n" >&2
		printf "    brew install bash\n" >&2
		printf "  After install the script auto-detects /opt/homebrew/bin/bash\n" >&2
		printf "  or /usr/local/bin/bash and re-execs into it on the next run.\n" >&2
	fi
	exit 1
fi

# -------------------
# Strict mode
# -------------------
set -o errexit  # Exit on error
set -o errtrace # ERR trap fires in functions, subshells, and command
# substitutions — REQUIRED for ndaal_on_error to work.
# Without this, errors inside functions are invisible to
# the trap handler.
set -o nounset  # Exit on undefined variables
set -o pipefail # Exit on pipe failures

# xtrace is DELIBERATELY OFF. Echoes every command to stderr including
# expanded variables — a known secret-leakage vector (auth tokens in URLs,
# API keys in env vars, paths revealing internal layout). Enable per-run
# only via environment, never in source:
#     DEBUG=1 ./script.sh    →    [[ "${DEBUG:-0}" -eq 1 ]] && set -o xtrace
# set -o xtrace

# -------------------
# Deterministic execution environment
# -------------------
# Safe field separator — prevents word-splitting on spaces in filenames.
# nosemgrep: ifs-tampering
IFS=$'\n\t'

# -------------------
# Emoji capability gate — skills/documentation-emoji Rule 4.
# -------------------
# MUST be computed HERE, before LC_ALL is forced to C below. The operator's
# inherited locale is the only evidence of what their terminal can render;
# once `export LC_ALL=C` runs, a UTF-8 test would be false on every host and
# the emoji would be dead code rather than gated code.
#
# The Info banner writes to STDERR, so the TTY test is on fd 2 — testing fd 1
# would gate the banner on a stream it never uses, and would turn emoji OFF
# whenever stdout alone is piped.
#
# All four conditions from Rule 4 must hold, plus two explicit off-switches.
# NDAAL_MARK_OK is the ONLY thing that varies; the text label is always present,
# because an emoji is an addition to a label, never a replacement for one.
ndaal_inherited_locale="${LC_ALL:-${LANG:-}}"

# --no-emoji is matched by EXACT scan over "$@", never by the tempting
# one-liner [[ " $* " == *" --no-emoji "* ]].  Two reasons, both bugs:
#   1. $* joins on the FIRST CHARACTER OF IFS, and this template has already
#      set IFS=$'\n\t' above -- so the space-delimited pattern can never
#      match and the flag would be silently dead.
#   2. A substring test also fires on an unrelated argument that merely
#      CONTAINS the text (e.g. a filename "notes --no-emoji draft.txt").
ndaal_no_emoji=0
for ndaal_arg in "$@"; do
	if [[ "${ndaal_arg}" == "--no-emoji" ]]; then
		ndaal_no_emoji=1
		break
	fi
done

NDAAL_MARK_OK='[ok]'
NDAAL_MARK_FAIL='[fail]'
NDAAL_MARK_WARN='[warn]'
NDAAL_MARK_SKIP='[skip]'
if [[ -t 2 ]] \
	&& [[ "${ndaal_inherited_locale}" == *[Uu][Tt][Ff]* ]] \
	&& [[ "${TERM:-dumb}" != "dumb" ]] \
	&& [[ -z "${NO_COLOR:-}" ]] \
	&& [[ -z "${NDAAL_NO_EMOJI:-}" ]] \
	&& ((ndaal_no_emoji == 0)); then
	NDAAL_MARK_OK='✅'
	NDAAL_MARK_FAIL='❌'
	NDAAL_MARK_WARN='⚠️'
	NDAAL_MARK_SKIP='⊘'
fi
readonly NDAAL_MARK_OK NDAAL_MARK_FAIL NDAAL_MARK_WARN NDAAL_MARK_SKIP
unset ndaal_inherited_locale ndaal_no_emoji ndaal_arg

# Deterministic locale and timezone — critical for security tooling so that
# command output (sort, awk, date, find) is byte-parsable and timestamps
# are unambiguous (no DST surprises). Aligns with bats setup_suite which
# also sets LC_ALL=C so direct execution matches test-harness execution.
export LC_ALL=C
export LANG=C
export LC_COLLATE=C
export TZ=UTC

# Restrictive file creation mask: new files get 600, dirs 700.
# Belt-and-suspenders with mktemp which already creates 0700 dirs.
umask 077

# -------------------
# Defensive Bash options
# -------------------
shopt -s nullglob        # Unmatched globs expand to nothing, not the literal pattern.
shopt -s shift_verbose   # `shift` past end-of-args is a fatal error, not a no-op.
shopt -s inherit_errexit # Bash 4.4+. Closes the set -e cmd-sub silent-failure gap.

# -------------------
# Robust signal handling and cleanup
# -------------------
# NDAAL_CLEANUP_DONE: idempotency guard so cleanup runs exactly once.
declare -i NDAAL_CLEANUP_DONE=0

# Single root for all temp state — one rm -rf cleans everything.
NDAAL_TMPDIR="$(mktemp -d -- "${TMPDIR:-/tmp}/ndaal.${0##*/}.XXXXXXXXXX")"
readonly NDAAL_TMPDIR
export NDAAL_TMPDIR

# Cleanup function — idempotent, signal-safe, exit-status-preserving.
# A function reached only through a trap (or by name) is one finding with two
# codes: shellcheck 0.10 (Debian 13) reports SC2317 on its body, 0.11 reports
# SC2329. The bundled .shellcheckrc disables both; a repository whose config
# enables them needs both named here, or the gate fails on one of the versions.
# shellcheck disable=SC2317,SC2329  # invoked via `trap ... EXIT`
ndaal_cleanup() {
	local -i rc=$?
	if ((NDAAL_CLEANUP_DONE != 0)); then
		return "${rc}"
	fi
	NDAAL_CLEANUP_DONE=1
	set +e
	if [[ -d "${NDAAL_TMPDIR:-}" ]]; then
		rm -r -f -v -- "${NDAAL_TMPDIR}" 2> /dev/null || true
	fi
	trap - EXIT HUP INT QUIT TERM ERR
	exit "${rc}"
}

# Error trap — fires on any command failure under errexit.
# shellcheck disable=SC2317,SC2329  # invoked via `trap ... ERR`
ndaal_on_error() {
	local -i rc=$?
	local line="${BASH_LINENO[0]:-?}"
	local src="${BASH_SOURCE[1]:-${0}}"
	local cmd="${BASH_COMMAND:-?}"
	printf "Error: %s %s:%s: command failed (exit=%d): %s\n" \
		"${NDAAL_MARK_FAIL}" "${src}" "${line}" "${rc}" "${cmd}" >&2
	return "${rc}"
}

# Install traps. SINGLE QUOTES on the trap body (SC2064) — variables in
# the body must expand when the signal fires, not now.
trap 'ndaal_cleanup' EXIT
trap 'ndaal_on_error' ERR
trap 'exit 129' HUP  # SIGHUP  — terminal disconnect
trap 'exit 130' INT  # SIGINT  — Ctrl-C
trap 'exit 131' QUIT # SIGQUIT — Ctrl-Backslash
trap 'exit 143' TERM # SIGTERM — kill default

# ===================
# OPTIONAL CLI overlay (1/3) — early pre-scan.
# -------------------
# The five canonical options every option-bearing ndaal script MUST offer are
# -h/--help, -V/--version, -v/--verbose, -q/--quiet, -l/--log FILE (see
# the bash skill, section "Standard CLI options").  A script that takes NO flags
# needs no parser — DELETE all three OPTIONAL-CLI-overlay blocks in that case.
#
# This early pre-scan honours -q/-v/-l for the WHOLE run by routing output
# BEFORE the first Info line is emitted.  This template's log helpers print to
# STDOUT, so -q/-l must redirect BOTH streams; a script whose log helpers all
# go to stderr (`>&2`) should redirect stderr ONLY (swap the `>`/`2>` forms).
# -h / -V are fully parsed + validated later in parse_cli_options().
# -------------------
VERBOSE=0
QUIET=0
LOG_FILE=""
DRY_RUN=0
CONFIRM=0
declare -a ndaal_prescan_args=("$@")
for ((ndaal_i = 0; ndaal_i < ${#ndaal_prescan_args[@]}; ndaal_i++)); do
	case "${ndaal_prescan_args[ndaal_i]}" in
		-q | --quiet) QUIET=1 ;;
		-v | --verbose) VERBOSE=1 ;;
		# A `-`-leading value is a mistyped flag, not a path.  Ignoring it
		# HERE is load-bearing: this pre-scan runs BEFORE parse_cli_options,
		# so without the guard `-l -q` created a file literally named `-q`
		# and only then exited 2 from the parser — the validation happened
		# after the side effect it was supposed to prevent.  Leaving
		# LOG_FILE empty lets the parser report the usage error cleanly.
		-l | --log)
			if [[ "${ndaal_prescan_args[ndaal_i + 1]:-}" != -* ]]; then
				LOG_FILE="${ndaal_prescan_args[ndaal_i + 1]:-}"
			fi
			;;
		*) ;;
	esac
done
if [[ -n "${LOG_FILE}" ]]; then
	# Validate BEFORE redirecting.  `tee` runs inside a process substitution,
	# so its failure NEVER reaches this shell's exit status: without these
	# probes an unwritable path produced `tee: …: Permission denied` on the
	# terminal, exit 0, and no log file — an operator who asked for an audit
	# log silently got none.  skills/bash "Standard CLI options" is explicit:
	# `-l` / `--log` with an unwritable path is a log-path guard -> exit 2
	# (the path-guard code; an unknown FLAG is the usage class -> exit 64).
	ndaal_log_dir="$(dirname -- "${LOG_FILE}")"
	if ! mkdir -p -v -- "${ndaal_log_dir}" > /dev/null 2>&1; then
		printf "Error: %s -l/--log: cannot create directory: %s\n" \
			"${NDAAL_MARK_FAIL}" "${ndaal_log_dir}" >&2
		exit 2
	fi
	# REFUSE A SYMLINK.  This check MUST come before the write probe below:
	# `>>` follows a symlink, and for a DANGLING one it creates the target.
	# Measured — an attacker who can write in the log directory (/tmp, a
	# shared spool, any CI scratch dir) pre-creates the log path as a link to
	# a file this user can write, and the script appends its entire output
	# straight through into that file.  Classic CWE-59.
	#
	# Residual risk, stated rather than papered over: this is a check-then-
	# open race.  Closing it needs O_NOFOLLOW, which bash cannot express —
	# see skills/rust-path-security for how the Rust side solves the same
	# problem properly with cap-std.  For a per-run log the atomically safe
	# alternative is `set -C` plus `>` (bash's O_CREAT|O_EXCL), which refuses
	# both a symlink-to-existing-file and a dangling one; it is not used here
	# because an audit log must APPEND, so run 2 cannot destroy run 1.
	if [[ -L "${LOG_FILE}" ]]; then
		printf "Error: %s -l/--log: refusing to write through a symlink: %s\n" \
			"${NDAAL_MARK_FAIL}" "${LOG_FILE}" >&2
		exit 2
	fi

	if [[ -e "${LOG_FILE}" ]]; then
		# Appending to a file you do not own hands your output to its owner.
		# GNU form FIRST: GNU `stat -f` is --file-system, which prints the file
		# system of the log and fails only on the '%u' operand - its output
		# lands in the value and the owner check refused every existing log on
		# Linux (measured on Debian 13, 2026-09-24). BSD `stat -c` fails
		# without printing anything, so this order is right on both.
		# `command -p`: the system stat, never one earlier on PATH (a foreign
		# `stat`, such as cargo-scan's, fails both forms and empties the probes).
		ndaal_log_uid="$(command -p stat -c '%u' -- "${LOG_FILE}" 2> /dev/null \
			|| command -p stat -f '%u' -- "${LOG_FILE}" 2> /dev/null || printf "%s" "")"
		if [[ "${ndaal_log_uid}" != "${EUID}" ]]; then
			printf "Error: %s -l/--log: not owned by this user (uid %s): %s\n" \
				"${NDAAL_MARK_FAIL}" "${ndaal_log_uid:-unknown}" "${LOG_FILE}" >&2
			exit 2
		fi
		# `umask 077` only applies at CREATION.  An existing 0666 log keeps
		# 0666, and every line this script prints then lands in a
		# file that every user can read.  Tighten it.
		ndaal_log_mode="$(command -p stat -c '%a' -- "${LOG_FILE}" 2> /dev/null \
			|| command -p stat -f '%Lp' -- "${LOG_FILE}" 2> /dev/null || printf "%s" "")"
		# The regex guard is not decoration: an empty or non-numeric value
		# reaching `$(( ))` is an arithmetic-injection sink (skills/bats
		# "Arithmetic-injection overlay").  `8#` because stat prints OCTAL
		# digits, which bash would otherwise read as decimal.
		# NO `--` after chmod: BSD/macOS chmod does not accept an
		# end-of-options marker and treats `--` as a FILENAME, so
		# `chmod -v 0600 -- file` fails with "chmod: --: No such file or
		# directory" and, under errexit, takes the whole script with it.
		# (GNU chmod accepts it; stat, mkdir and dirname accept it on both.)
		# The leading-dash case `--` would have guarded is closed in the
		# option parser instead, which rejects a FILE starting with `-`.
		if [[ "${ndaal_log_mode}" =~ ^[0-7]+$ ]] && ((8#${ndaal_log_mode} & 8#77)); then
			chmod -v 0600 "${LOG_FILE}" >&2
		fi
	fi

	# `:  >>` is the real probe — it creates the file when absent and appends
	# nothing when present, so it answers "can this run actually write here?"
	# rather than guessing from permission bits (which get ACLs, read-only
	# mounts and full filesystems wrong).
	#
	# `2> /dev/null` comes FIRST: redirections are applied left to right, so
	# with the append first bash emits its own "Permission denied" to the
	# real stderr before the silencer is in place, and the operator sees a
	# raw line-number error instead of the actionable message below.
	if ! : 2> /dev/null >> "${LOG_FILE}"; then
		printf "Error: %s -l/--log: file is not writable: %s\n" \
			"${NDAAL_MARK_FAIL}" "${LOG_FILE}" >&2
		exit 2
	fi
	if ((QUIET)); then
		exec > "${LOG_FILE}" 2>&1
	else
		# `|| true`: a tee failure cannot reach this shell anyway (it runs in a
		# process substitution; the write probe above is the real check), and
		# without it shellcheck -o all reports SC2312 under a config that enables it.
		exec > >(tee -a -- "${LOG_FILE}" || true) 2>&1
	fi
elif ((QUIET)); then
	exec > /dev/null 2>&1
fi
# ===================

# -------------------
# Script body starts here.
# -------------------
SCRIPT_NAME="${0##*/}"
readonly SCRIPT_NAME
printf "Info: %s Current SCRIPT_NAME: %s\n" "${NDAAL_MARK_OK}" "${SCRIPT_NAME}" >&2

SCRIPT_PATH="$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" > /dev/null 2>&1 && pwd -P)"
readonly SCRIPT_PATH
printf "Info: %s Current SCRIPT_PATH: %s\n" "${NDAAL_MARK_OK}" "${SCRIPT_PATH}" >&2

SCRIPT_PATH_WITH_NAME="${SCRIPT_PATH}/${SCRIPT_NAME}"
readonly SCRIPT_PATH_WITH_NAME
printf "Info: %s Current SCRIPT_PATH_WITH_NAME: %s\n" "${NDAAL_MARK_OK}" "${SCRIPT_PATH_WITH_NAME}" >&2

# Adjust the relative path (`../..`, `../../..`) to match where the script
# actually lives. `..` is correct for scripts at <repo>/scripts/.
REPO_ROOT="$(git -C "${SCRIPT_PATH}" rev-parse --show-toplevel 2> /dev/null || true)"
[[ -n "${REPO_ROOT}" ]] || REPO_ROOT="$(CDPATH='' cd -P -- "${SCRIPT_PATH}/.." && pwd)"
readonly REPO_ROOT
printf "Info: %s Current REPO_ROOT: %s\n" "${NDAAL_MARK_OK}" "${REPO_ROOT}" >&2

# OPTIONAL CLI overlay — version string surfaced by -V/--version.  Bump on any
# behaviour change.  Delete with the rest of the overlay if the script is
# flag-less.
VERSION="1.0.0"
readonly VERSION
printf "Info: %s Current VERSION: %s\n" "${NDAAL_MARK_OK}" "${VERSION}" >&2

# -------------------
# Canonical log-line helpers — three levels, three glyphs, three streams.
# log_warn / log_skip are shipped for copy-paste; this minimal template only
# calls log_info, so SC2329 (unused function) is suppressed deliberately.
# -------------------
log_info() { printf "Info: %s %s\n" "${NDAAL_MARK_OK}" "${*}"; }
# shellcheck disable=SC2317,SC2329  # canonical helper, retained for downstream use
log_warn() { printf "Warning: %s %s\n" "${NDAAL_MARK_WARN}" "${*}" >&2; }
# shellcheck disable=SC2317,SC2329  # canonical helper, retained for downstream use
log_skip() { printf "Skip: %s %s\n" "${NDAAL_MARK_SKIP}" "${*}"; }

# -------------------
# Canonical dependency-presence helper.
# -------------------
check_command() {
	if ! command -v "${1}" &> /dev/null; then
		printf "Error: %s %s is not installed or not in PATH. Please install it and try again.\n" \
			"${NDAAL_MARK_FAIL}" "${1}" >&2
		return 1
	fi
	# Success case
	return 0
}

# ===================
# OPTIONAL CLI overlay (2/3) — usage text + validating option parser.
# -------------------
print_usage() {
	printf "Usage: %s [OPTIONS] (--confirm | --dry-run)\n" "${SCRIPT_NAME}"
	cat << 'EOF'

Publish bomscan-core, then bomscan, to crates.io from a git-free staging copy
of the workspace (this repository's HEAD is the invalid ref .invalid, which
cargo publish cannot read). Crates already on crates.io are skipped.

Exit codes:
    0   published, verified (dry-run), or nothing left to publish
    1   a check, the advisory gate, packaging or the upload failed
    2   cargo or curl is missing, or a -l/--log path guard failed
    3   refused: neither --confirm nor --dry-run was given
   64   usage error

OPTIONS:
    -h, --help              Show this help message and exit
    -V, --version           Show version information and exit
    -v, --verbose           Enable verbose mode (detailed debug output)
    -q, --quiet             Suppress all console output (quiet mode)
    -l, --log FILE          Write all output to specified log file
        --no-emoji          Force ASCII status markers ([ok]/[fail]) instead
                            of emoji (same effect as NDAAL_NO_EMOJI=1)
        --dry-run           Package and verify both crates; upload nothing
        --confirm, --yes    Publish for real (IRREVERSIBLE)
EOF
}

parse_cli_options() {
	while (($# > 0)); do
		case "${1}" in
			-h | --help)
				print_usage
				exit 0
				;;
			-V | --version)
				printf "%s %s\n" "${SCRIPT_NAME}" "${VERSION}"
				exit 0
				;;
			-v | --verbose)
				VERBOSE=1
				shift
				;;
			-q | --quiet)
				QUIET=1
				shift
				;;
			-l | --log)
				# A broken -l/--log is a log-path guard -> exit 2 (skills/bash
				# "Standard CLI options"), not the exit-64 usage class.
				if (($# < 2)) || [[ -z "${2}" ]]; then
					printf "Error: %s -l/--log requires a FILE argument\n" \
						"${NDAAL_MARK_FAIL}" >&2
					print_usage >&2
					exit 2
				fi
				# A FILE starting with `-` is a mistyped flag, not a path.
				if [[ "${2}" == -* ]]; then
					printf 'Error: %s -l/--log: FILE may not start with "-": %s\n' \
						"${NDAAL_MARK_FAIL}" "${2}" >&2
					print_usage >&2
					exit 2
				fi
				LOG_FILE="${2}"
				shift 2
				;;
			--no-emoji)
				# Accept-and-ignore: the emoji gate at the top already scanned
				# "$@" for this flag, because the NDAAL_MARK_* are readonly.
				shift
				;;
			--dry-run)
				DRY_RUN=1
				shift
				;;
			--confirm | --yes)
				CONFIRM=1
				shift
				;;
			*)
				printf "Error: %s unknown option: %s\n" "${NDAAL_MARK_FAIL}" "${1}" >&2
				print_usage >&2
				exit 64
				;;
		esac
	done
}
# ===================

# -------------------
# Release naming contract, shared by every script under release/.
# -------------------
readonly BIN_NAME="bomscan"

# @description Print the release version: `version` of `[workspace.package]`.
# @arg $1 string Path to the root Cargo.toml.
# @stdout The version, or nothing when the key is absent.
workspace_version() {
	awk -F '"' '
		/^\[/ { in_section = ($0 == "[workspace.package]") }
		in_section && /^version[[:space:]]*=/ { print $2; exit }
	' "${1}"
}

# @description Print the release asset name of one triple.
# @arg $1 string The release version.
# @arg $2 string The target triple.
# @stdout `bomscan-<version>-<triple>`, plus `.exe` on Windows.
asset_name() {
	local ext=""
	case "${2}" in
		*windows*) ext=".exe" ;;
		*) ext="" ;;
	esac
	printf "%s-%s-%s%s\n" "${BIN_NAME}" "${1}" "${2}" "${ext}"
}

# @description Print the arguments separated by single spaces (IFS is not a space here).
# @arg $@ string The words.
# @stdout The joined words, without a newline.
join_words() {
	local IFS=" "
	printf "%s" "${*}"
}

# The crates to publish, in dependency order.
readonly -a CRATES=("bomscan-core" "bomscan")
readonly USER_AGENT="bomscan-release-script (+https://gitlab.com/vPierre/ndaal_public_bomscan)"

# @description Print the version `[workspace.dependencies] bomscan-core` asks for.
# @arg $1 string Path to the root Cargo.toml.
# @stdout The version, or nothing.
core_dependency_version() {
	awk -F '"' '
		/^\[/ { in_section = ($0 == "[workspace.dependencies]") }
		in_section && /^bomscan-core[[:space:]]*=/ {
			for (i = 1; i < NF; i++) if ($i ~ /version[[:space:]]*=[[:space:]]*$/) { print $(i + 1); exit }
		}
	' "${1}"
}

# @description Ask the crates.io API whether a crate version is published.
# @arg $1 string The crate name.
# @arg $2 string The version.
# @exitcode 0 Published (HTTP 200).
# @exitcode 1 Not published (HTTP 404).
# @exitcode 2 Unknown: no curl, no network, or another HTTP status.
crate_published() {
	local code=""
	command -v curl > /dev/null 2>&1 || return 2
	code="$(curl -sS -o /dev/null -w '%{http_code}' --max-time 20 \
		-A "${USER_AGENT}" "https://crates.io/api/v1/crates/${1}/${2}" 2> /dev/null || true)"
	case "${code}" in
		200) return 0 ;;
		404) return 1 ;;
		*) return 2 ;;
	esac
}

# @description Ask the crates.io sparse index whether a crate version is visible to cargo.
# @arg $1 string The crate name (four characters or longer).
# @arg $2 string The version.
# @exitcode 0 The version is in the index.
# @exitcode 1 It is not (yet), or the index could not be read.
index_has_version() {
	local name="${1,,}"
	curl -fsS --max-time 20 -A "${USER_AGENT}" \
		"https://index.crates.io/${name:0:2}/${name:2:2}/${name}" 2> /dev/null \
		| grep -qF -- "\"vers\":\"${2}\""
}

# @description Wait until a crate version is in the sparse index, within a time limit.
# @arg $1 string The crate name.
# @arg $2 string The version.
# @exitcode 0 Visible.
# @exitcode 1 Not visible within CRATES_POLL_TIMEOUT seconds.
wait_for_index() {
	local -i timeout="${CRATES_POLL_TIMEOUT:-600}" interval="${CRATES_POLL_INTERVAL:-15}"
	local -i waited=0
	while ! index_has_version "${1}" "${2}"; do
		if ((waited >= timeout)); then
			return 1
		fi
		log_info "waiting for ${1} ${2} in the crates.io index (${waited}/${timeout} s)"
		sleep "${interval}"
		waited+=interval
	done
	log_info "${1} ${2} is in the crates.io index"
	return 0
}

# @description Copy one crate directory into the staging tree, without build output and fuzz workspaces.
# @arg $1 string The crate directory relative to the repository (crates/NAME).
# @arg $2 string The staging root.
stage_crate() {
	mkdir -p -v -- "${2}/${1}"
	tar -C "${REPO_ROOT}/${1}" \
		--exclude './target' --exclude './fuzz' --exclude './hfuzz' --exclude './afl' \
		-cf - . | tar -C "${2}/${1}" -xf -
}

# @description Build the git-free staging copy of the publish set.
# @arg $1 string The staging root (an empty directory outside any git work tree).
# @exitcode 0 Staged.
# @exitcode 1 A required file is missing.
stage_workspace() {
	local stage="${1}" file="" crate=""
	for file in Cargo.toml Cargo.lock README.md LICENSE NOTICE CHANGELOG.md; do
		if [[ ! -f "${REPO_ROOT}/${file}" ]]; then
			printf "Error: %s staging: required file missing: %s\n" "${NDAAL_MARK_FAIL}" "${file}" >&2
			return 1
		fi
		cp -f -p -v -- "${REPO_ROOT}/${file}" "${stage}/${file}"
	done
	if [[ -f "${REPO_ROOT}/.cargo/config.toml" ]]; then
		mkdir -p -v -- "${stage}/.cargo"
		cp -f -p -v -- "${REPO_ROOT}/.cargo/config.toml" "${stage}/.cargo/config.toml"
	fi
	for crate in crates/bomscan-core crates/bomscan-cli crates/bomscan-server; do
		if [[ ! -f "${REPO_ROOT}/${crate}/Cargo.toml" ]]; then
			printf "Error: %s staging: missing %s/Cargo.toml\n" "${NDAAL_MARK_FAIL}" "${crate}" >&2
			return 1
		fi
		stage_crate "${crate}" "${stage}"
	done
	return 0
}

# @description Run the advisory gate that must pass before a real upload.
# @exitcode 0 cargo-deny and cargo-audit passed (or are absent and BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS=1).
# @exitcode 1 Never returned: a failure exits the script with status 1.
run_advisory_gate() {
	if command -v cargo-deny > /dev/null 2>&1; then
		log_info "advisory gate: cargo deny check advisories"
		cargo deny check advisories || {
			printf "Error: %s cargo deny found advisories; refusing to publish\n" "${NDAAL_MARK_FAIL}" >&2
			exit 1
		}
	elif [[ "${BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS:-0}" == "1" ]]; then
		log_warn "cargo-deny not installed; bypassed by BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS=1"
	else
		printf "Error: %s cargo-deny is required before publishing\n" "${NDAAL_MARK_FAIL}" >&2
		exit 1
	fi
	if command -v cargo-audit > /dev/null 2>&1; then
		log_info "advisory gate: cargo audit"
		cargo audit || {
			printf "Error: %s cargo audit found advisories; refusing to publish\n" "${NDAAL_MARK_FAIL}" >&2
			exit 1
		}
	elif [[ "${BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS:-0}" == "1" ]]; then
		log_warn "cargo-audit not installed; bypassed by BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS=1"
	else
		printf "Error: %s cargo-audit is required before publishing\n" "${NDAAL_MARK_FAIL}" >&2
		exit 1
	fi
	return 0
}

main() {
	local version="" crate="" stage=""
	local -i state=0
	local -a pending=() publish_args=()

	parse_cli_options "${@}"
	if ((VERBOSE)); then
		log_info "verbose mode enabled for ${SCRIPT_NAME}"
	fi
	if [[ "${CRATES_DRY_RUN:-0}" == "1" ]]; then
		DRY_RUN=1
	fi
	if [[ ! "${CRATES_POLL_TIMEOUT:-600}" =~ ^[0-9]+$ || ! "${CRATES_POLL_INTERVAL:-15}" =~ ^[1-9][0-9]*$ ]]; then
		printf "Error: %s CRATES_POLL_TIMEOUT and CRATES_POLL_INTERVAL must be whole seconds\n" \
			"${NDAAL_MARK_FAIL}" >&2
		exit 64
	fi

	version="$(workspace_version "${REPO_ROOT}/Cargo.toml")"
	if [[ -z "${version}" ]]; then
		printf "Error: %s no [workspace.package] version in %s\n" \
			"${NDAAL_MARK_FAIL}" "${REPO_ROOT}/Cargo.toml" >&2
		exit 1
	fi
	log_info "crates: $(join_words "${CRATES[@]}") ${version}"

	# Never publish by accident: the upload cannot be undone.
	if ((DRY_RUN == 0 && CONFIRM == 0)); then
		printf "Refusing: crates.io publishing is IRREVERSIBLE.\n" >&2
		printf "  Re-run with --confirm to publish bomscan-core and bomscan %s, or --dry-run to test.\n" \
			"${version}" >&2
		exit 3
	fi

	if [[ "$(core_dependency_version "${REPO_ROOT}/Cargo.toml")" != "${version}" ]]; then
		printf "Error: %s [workspace.dependencies] bomscan-core must ask for version %s\n" \
			"${NDAAL_MARK_FAIL}" "${version}" >&2
		exit 1
	fi
	if ! check_command "cargo" || ! check_command "tar"; then
		exit 2
	fi
	if ((DRY_RUN == 0)) && ! check_command "curl"; then
		exit 2
	fi

	# Idempotency: skip what is already on crates.io.
	for crate in "${CRATES[@]}"; do
		state=0
		crate_published "${crate}" "${version}" || state=$?
		case "${state}" in
			0) log_skip "${crate} ${version} is already on crates.io" ;;
			1) pending+=("${crate}") ;;
			*)
				log_warn "could not ask crates.io about ${crate} ${version}; treating it as unpublished"
				pending+=("${crate}")
				;;
		esac
	done
	if ((${#pending[@]} == 0)); then
		log_info "nothing to publish: every crate of ${version} is on crates.io"
		return 0
	fi

	if ((DRY_RUN == 0)); then
		if [[ -z "${CARGO_REGISTRY_TOKEN:-}" ]] \
			&& ! grep -q 'token' "${CARGO_HOME:-${HOME}/.cargo}/credentials.toml" 2> /dev/null; then
			printf "Error: %s no crates.io token (set CARGO_REGISTRY_TOKEN or run cargo login)\n" \
				"${NDAAL_MARK_FAIL}" >&2
			exit 1
		fi
		run_advisory_gate
	fi

	stage="${NDAAL_TMPDIR}/stage"
	mkdir -p -v -- "${stage}"
	stage_workspace "${stage}" || exit 1
	export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target/release-staging}"
	log_info "git-free staging copy: ${stage} (target dir ${CARGO_TARGET_DIR})"
	cd "${stage}"

	if ((DRY_RUN)); then
		for crate in "${pending[@]}"; do
			publish_args+=("-p" "${crate}")
		done
		log_info "dry-run: cargo publish $(join_words "${publish_args[@]}") --dry-run --locked --allow-dirty"
		if ! cargo publish "${publish_args[@]}" --dry-run --locked --allow-dirty; then
			printf "Error: %s cargo publish --dry-run failed\n" "${NDAAL_MARK_FAIL}" >&2
			exit 1
		fi
		log_info "dry-run OK: $(join_words "${pending[@]}") ${version} package and verify; nothing was uploaded"
		return 0
	fi

	for crate in "${pending[@]}"; do
		log_info "cargo publish -p ${crate} --locked --allow-dirty"
		if ! cargo publish -p "${crate}" --locked --allow-dirty; then
			printf "Error: %s cargo publish -p %s failed\n" "${NDAAL_MARK_FAIL}" "${crate}" >&2
			exit 1
		fi
		log_info "uploaded ${crate} ${version}"
		if [[ "${crate}" == "bomscan-core" ]] && ! wait_for_index "${crate}" "${version}"; then
			printf "Error: %s %s %s is not in the crates.io index after %s s; re-run to publish the rest\n" \
				"${NDAAL_MARK_FAIL}" "${crate}" "${version}" "${CRATES_POLL_TIMEOUT:-600}" >&2
			exit 1
		fi
	done
	log_info "published to crates.io: $(join_words "${pending[@]}") ${version}"
}
print_script_info() {
	# Belt-and-braces: localise the ERR trap + errexit so this
	# informational footer cannot trip the inherited ndaal_on_error
	# trap.  The footer REUSES the top-captured SCRIPT_PATH / SCRIPT_NAME
	# (see the assignments below) rather than re-deriving them with an
	# inner `cd -P -- && pwd` command-substitution — that earlier form
	# broke once the script had `cd`-ed elsewhere, because a relative
	# BASH_SOURCE no longer resolves, and under the strict mode this
	# template installs (`set -o errtrace` + `shopt -s inherit_errexit`)
	# the inner subshell's non-zero return would (a) echo a misleading
	# `Error: …: command failed` line via the inherited trap, and (b)
	# abort the helper before the final printf.  Real failures still
	# surface via the EXIT trap and the script's explicit `exit` calls.
	trap - ERR
	set +o errexit

	# Reuse the ABSOLUTE SCRIPT_PATH / SCRIPT_NAME captured at the top of the
	# script (before any `cd` during the run).  Re-deriving from a relative
	# ${BASH_SOURCE[0]} here would `cd` into a path that no longer resolves
	# from the changed cwd and leak a spurious `cd: …` error to stderr.
	local script_name="${SCRIPT_NAME}"
	local script_path="${SCRIPT_PATH}"
	local script_path_with_name="${SCRIPT_PATH}/${SCRIPT_NAME}"

	printf "Info: %s script_name: %s\n" "${NDAAL_MARK_OK}" "${script_name}"
	printf "Info: %s script_path: %s\n" "${NDAAL_MARK_OK}" "${script_path}"
	printf "Info: %s script_path_with_name: %s\n" "${NDAAL_MARK_OK}" "${script_path_with_name}"
	printf "Info: %s Script finished\n" "${NDAAL_MARK_OK}"
}

main "${@}"

print_script_info

exit 0
