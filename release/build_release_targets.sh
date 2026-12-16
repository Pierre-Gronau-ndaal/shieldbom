#!/usr/bin/env bash
#
# License: All content is licensed under the terms of the <Apache 2.0>
# Developed on: Debian 13.x; macOS Sequoia (x86_64 and arm64, Homebrew Bash)
# Tested on:    Debian 13.x; macOS Sequoia (x86_64 and arm64, Homebrew Bash)
#
# ndaal Bash Boilerplate — strict mode, signal handling, deterministic env.
# Designed for Bash >= 4.4 on Linux (Debian 12/13) and macOS (Homebrew Bash).
#
# @file build_release_targets.sh
# @brief Cross-compile the bomscan CLI for the six release triples into release/.
# @description
#   Builds the CLI binary `bomscan` (package `bomscan`, workspace member
#   crates/bomscan-cli) with
#   `cargo zigbuild -p bomscan --bin bomscan --release --locked --target <triple>`
#   and copies each result into the release directory under the
#   cargo-binstall asset name `bomscan-<version>-<triple>[.exe]`. The version
#   is `[workspace.package] version` of the root Cargo.toml.
#
#   The six triples: `x86_64-unknown-linux-musl`,
#   `aarch64-unknown-linux-musl`, `x86_64-apple-darwin`,
#   `aarch64-apple-darwin`, `x86_64-pc-windows-gnu`,
#   `aarch64-pc-windows-gnullvm`. Name a subset as arguments to build only
#   those.
#
#   The release profile (fat LTO, `panic = "abort"`, overflow checks) and the
#   per-target ELF hardening flags in .cargo/config.toml are used as they are;
#   mimalloc stays in secure mode. Nothing here changes them.
#
#   Self-skip versus failure (a binary is never faked):
#
#   - Apple triples fall back to plain `cargo build` when zigbuild cannot
#     drive the Apple SDK.
#   - A Linux or Windows triple is SKIPPED when cargo-zigbuild is absent.
#   - A triple whose toolchain is present but which fails to compile is a
#     FAILURE.
#   - aarch64 Windows (gnullvm) needs `-C link-arg=-lunwind`; it is added to
#     RUSTFLAGS when that is set (cargo then ignores the per-target variable),
#     otherwise to `CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_RUSTFLAGS`.
#   - For the Windows triples zig's clang reports mimalloc's `__DATE__` /
#     `__TIME__` use as an error (`-Werror,-Wdate-time`). The script adds
#     `-Wno-error=date-time` to the per-target `CFLAGS_<triple>` that cc-rs
#     reads, so the warning stays visible but no longer stops the build.
#
#   Options:
#
#   - `-h`, `--help`, `-V`, `--version`, `-v`, `--verbose`, `-q`, `--quiet`,
#     `-l FILE`, `--log FILE`, `--no-emoji`: the canonical ndaal options.
#   - `--dry-run`: print the build plan and exit; nothing is built.
#   - `--out-dir DIR`: write the binaries to DIR (default: `release/`).
#
#   Exit status:
#
#   - 0: every selected triple was built or skipped, and at least one built.
#   - 1: a triple failed to build, or nothing was built.
#   - 2: cargo is missing, or a `-l`/`--log` path guard failed.
#   - 64: usage error (unknown option or triple).
#
#   Example:
#
#   ```bash
#   bash release/build_release_targets.sh
#   bash release/build_release_targets.sh aarch64-apple-darwin x86_64-unknown-linux-musl
#   bash release/build_release_targets.sh --dry-run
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
OUT_DIR=""
declare -a SELECTED=()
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
	printf "Usage: %s [OPTIONS] [TRIPLE...]\n" "${SCRIPT_NAME}"
	cat << 'EOF'

Cross-compile the bomscan CLI for the six release triples (or the TRIPLEs
given) with cargo zigbuild and copy each binary into release/ as
bomscan-<version>-<triple>[.exe].

Exit codes:
    0   every selected triple was built or skipped, at least one built
    1   a triple failed to build, or nothing was built
    2   cargo is missing, or a -l/--log path guard failed
   64   usage error (unknown option or triple)

OPTIONS:
    -h, --help              Show this help message and exit
    -V, --version           Show version information and exit
    -v, --verbose           Enable verbose mode (detailed debug output)
    -q, --quiet             Suppress all console output (quiet mode)
    -l, --log FILE          Write all output to specified log file
        --no-emoji          Force ASCII status markers ([ok]/[fail]) instead
                            of emoji (same effect as NDAAL_NO_EMOJI=1)
        --dry-run           Print the build plan and exit
        --out-dir DIR       Write the binaries to DIR (default: <repo>/release)
EOF
}

parse_cli_options() {
	local known="" triple=""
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
			--out-dir)
				if (($# < 2)) || [[ -z "${2}" ]]; then
					printf "Error: %s --out-dir requires a DIR\n" "${NDAAL_MARK_FAIL}" >&2
					print_usage >&2
					exit 64
				fi
				OUT_DIR="${2}"
				shift 2
				;;
			-*)
				printf "Error: %s unknown option: %s\n" "${NDAAL_MARK_FAIL}" "${1}" >&2
				print_usage >&2
				exit 64
				;;
			*)
				known=""
				for triple in "${TRIPLES[@]}"; do
					[[ "${1}" == "${triple}" ]] && known="${triple}"
				done
				if [[ -z "${known}" ]]; then
					printf "Error: %s not a release triple: %s\n" "${NDAAL_MARK_FAIL}" "${1}" >&2
					print_usage >&2
					exit 64
				fi
				SELECTED+=("${known}")
				shift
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

# The six release triples. The Windows pair is asymmetric on purpose:
# x86_64 uses the gnu ABI, aarch64 the gnullvm ABI (no gnu toolchain exists).
readonly -a TRIPLES=(
	"x86_64-unknown-linux-musl"
	"aarch64-unknown-linux-musl"
	"x86_64-apple-darwin"
	"aarch64-apple-darwin"
	"x86_64-pc-windows-gnu"
	"aarch64-pc-windows-gnullvm"
)

# The cargo selection every build uses: the CLI package and its one binary.
readonly -a CARGO_SELECT=("-p" "bomscan" "--bin" "bomscan" "--release" "--locked")

declare -a BUILT=()
declare -a FAILED=()
declare -a SKIPPED=()

# @description Install the rustup target when it is missing (best effort).
# @arg $1 string The target triple.
ensure_target() {
	command -v rustup > /dev/null 2>&1 || return 0
	if ! rustup target list --installed 2> /dev/null | grep -qx -- "${1}"; then
		rustup target add "${1}" || log_warn "rustup target add ${1} failed"
	fi
	return 0
}

# @description Run `cargo zigbuild` for one cross triple.
# @arg $1 string The target triple.
# @exitcode The exit status of cargo.
zigbuild_cross() {
	local target="${1}"
	local unwind="-C link-arg=-lunwind"
	if [[ "${target}" == *-windows-* ]]; then
		local cflags_var="CFLAGS_${target//-/_}"
		local own_cflags="${!cflags_var:-}"
		export "${cflags_var}=${own_cflags:+${own_cflags} }-Wno-error=date-time"
	fi
	if [[ "${target}" != "aarch64-pc-windows-gnullvm" ]]; then
		cargo zigbuild "${CARGO_SELECT[@]}" --target "${target}"
		return
	fi
	if [[ -n "${RUSTFLAGS:-}" ]]; then
		RUSTFLAGS="${RUSTFLAGS} ${unwind}" cargo zigbuild "${CARGO_SELECT[@]}" --target "${target}"
		return
	fi
	local own="${CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_RUSTFLAGS:-}"
	CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_RUSTFLAGS="${own:+${own} }${unwind}" \
		cargo zigbuild "${CARGO_SELECT[@]}" --target "${target}"
}

# @description Build one triple.
# @arg $1 string The target triple.
# @exitcode 0 Built.
# @exitcode 1 The build failed.
# @exitcode 2 Skipped: cargo-zigbuild is absent for a non-Apple triple.
build_target() {
	local target="${1}"
	local -i have_zig=0
	command -v cargo-zigbuild > /dev/null 2>&1 && have_zig=1
	case "${target}" in
		*-apple-darwin)
			if ((have_zig == 1)) && cargo zigbuild "${CARGO_SELECT[@]}" --target "${target}"; then
				return 0
			fi
			cargo build "${CARGO_SELECT[@]}" --target "${target}" && return 0
			return 1
			;;
		*)
			if ((have_zig == 0)); then
				log_warn "cargo-zigbuild absent: skipping ${target}"
				return 2
			fi
			zigbuild_cross "${target}" && return 0
			return 1
			;;
	esac
}

# @description Copy the built binary into the output directory under its asset name.
# @arg $1 string The target triple.
# @arg $2 string The release version.
# @exitcode 0 Copied.
# @exitcode 1 The build output is missing.
collect_artifact() {
	local target="${1}" version="${2}"
	local suffix="" source="" asset=""
	asset="$(asset_name "${version}" "${target}")"
	[[ "${target}" == *windows* ]] && suffix=".exe"
	source="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/${target}/release/${BIN_NAME}${suffix}"
	if [[ ! -f "${source}" ]]; then
		log_warn "missing build output ${source}"
		return 1
	fi
	cp -f -p -v -- "${source}" "${OUT_DIR}/${asset}"
	BUILT+=("${asset}")
	return 0
}

main() {
	local version="" target="" asset=""
	local -i rc=0

	parse_cli_options "${@}"
	if ((VERBOSE)); then
		log_info "verbose mode enabled for ${SCRIPT_NAME}"
	fi
	OUT_DIR="${OUT_DIR:-${REPO_ROOT}/release}"
	if ((${#SELECTED[@]} == 0)); then
		SELECTED=("${TRIPLES[@]}")
	fi
	version="$(workspace_version "${REPO_ROOT}/Cargo.toml")"
	if [[ -z "${version}" ]]; then
		printf "Error: %s no [workspace.package] version in %s\n" \
			"${NDAAL_MARK_FAIL}" "${REPO_ROOT}/Cargo.toml" >&2
		exit 1
	fi

	if ((DRY_RUN)); then
		log_info "dry-run: build plan for ${BIN_NAME} ${version} into ${OUT_DIR}"
		for target in "${SELECTED[@]}"; do
			asset="$(asset_name "${version}" "${target}")"
			printf "  %-28s -> %s\n" "${target}" "${asset}"
		done
		printf "  command: cargo zigbuild %s --target <triple>\n" "$(join_words "${CARGO_SELECT[@]}")"
		return 0
	fi

	if ! check_command "cargo"; then
		exit 2
	fi
	cd "${REPO_ROOT}"
	mkdir -p -v -- "${OUT_DIR}"
	log_info "building ${BIN_NAME} ${version} for ${#SELECTED[@]} triple(s) into ${OUT_DIR}"

	for target in "${SELECTED[@]}"; do
		printf "\n=== %s ===\n" "${target}"
		ensure_target "${target}"
		rc=0
		build_target "${target}" || rc=$?
		case "${rc}" in
			0)
				if collect_artifact "${target}" "${version}"; then
					printf "=== %s: OK ===\n" "${target}"
				else
					FAILED+=("${target}")
				fi
				;;
			2) SKIPPED+=("${target}") ;;
			*)
				printf "=== %s: FAIL (build error) ===\n" "${target}" >&2
				FAILED+=("${target}")
				;;
		esac
	done

	printf "\n=== summary ===\n"
	printf "built:   %d/%d\n" "${#BUILT[@]}" "${#SELECTED[@]}"
	if ((${#SKIPPED[@]} > 0)); then
		log_skip "skipped (toolchain absent): $(join_words "${SKIPPED[@]}")"
	fi
	if ((${#FAILED[@]} > 0)); then
		printf "Error: %s failed: %s\n" "${NDAAL_MARK_FAIL}" "$(join_words "${FAILED[@]}")" >&2
		exit 1
	fi
	if ((${#BUILT[@]} == 0)); then
		printf "Error: %s nothing was built; is cargo-zigbuild installed?\n" "${NDAAL_MARK_FAIL}" >&2
		exit 1
	fi
	log_info "wrote ${#BUILT[@]} binaries to ${OUT_DIR}"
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
