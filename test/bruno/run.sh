#!/usr/bin/env bash
#
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
# SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>
#
# License: All content is licensed under the terms of the <Apache 2.0>
# Developed on: Debian 13.x; macOS Sequoia (x86_64 and arm64, Homebrew Bash)
# Tested on:    Debian 13.x; macOS Sequoia (x86_64 and arm64, Homebrew Bash)
#
# ndaal Bash Boilerplate — strict mode, signal handling, deterministic env.
# Designed for Bash >= 4.4 on Linux (Debian 12/13) and macOS (Homebrew Bash).
#
# @file run.sh
# @brief Run the Bruno API collection against a running shieldbom-server.
# @description
#   Non-interactive runner for test/bruno (skills/bruno, section "Runner"):
#
#   * The first argument names the environment file under environments/
#     (default: development).
#   * The Bruno CLI is pinned to an exact version and runs from a dedicated
#     npm cache; both can be overridden through BRUNO_CLI and BRUNO_NPM_CACHE.
#   * --insecure is passed for the development environment only.
#   * Every folder under collections/ runs on its own and the exit codes are
#     ORed, so one failing folder cannot hide behind a passing one.
#   * Each folder is capped with timeout/gtimeout (BRUNO_FOLDER_TIMEOUT,
#     default 3600 s); without either the run continues uncapped and says so.
#   * Each folder writes its own JUnit and JSON report under BRUNO_RESULTS_DIR,
#     and the number of requests the CLI executed must equal the number of
#     .bru files in the folder, so a truncated run fails instead of passing.
#   * Arguments after -- are passed to the Bruno CLI unchanged.
#
#   The runner does not start the server: the caller starts it, waits for
#   GET /health, runs this script and stops the server afterwards.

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
ENVIRONMENT=""
declare -a BRU_EXTRA_ARGS=()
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
# actually lives. `../..` is correct for this script.
REPO_ROOT="$(git -C "${SCRIPT_PATH}" rev-parse --show-toplevel 2> /dev/null || true)"
[[ -n "${REPO_ROOT}" ]] || REPO_ROOT="$(CDPATH='' cd -P -- "${SCRIPT_PATH}/../.." && pwd)"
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
# Script-specific flags (--target, --strict, …) go AFTER these five, both in
# the usage block and in the case arms below.  Delete this whole block for a
# flag-less script.
# -------------------
print_usage() {
	# The script name is printed with printf; the rest is a quoted heredoc
	# with no expansion, so no variable ever reaches a here-document.
	printf "Usage: %s [OPTIONS] [ENVIRONMENT] [-- BRUNO-ARGS...]\n" "${SCRIPT_NAME}"
	cat << 'EOF'


Run every folder of the Bruno collection in test/bruno/collections against a
running shieldbom-server. ENVIRONMENT names a file in test/bruno/environments
(default: development). Needs npm and node.

Environment variables:
    BRUNO_CLI              npm package spec of the CLI (default @usebruno/cli@3.2.2)
    BRUNO_NPM_CACHE        dedicated npm cache directory (default ${TMPDIR}/bruno-cache)
    BRUNO_FOLDER_TIMEOUT   seconds allowed per folder (default 3600)
    BRUNO_RESULTS_DIR      report directory (default test/bruno/results)

Exit codes:
    0   every folder passed and ran all of its requests
    1   at least one folder failed or ran fewer requests than it has .bru files
    2   npm or node is missing, or a -l/--log path guard failed
   64   usage error (unknown option, unknown or invalid ENVIRONMENT)

OPTIONS:
    -h, --help              Show this help message and exit
    -V, --version           Show version information and exit
    -v, --verbose           Enable verbose mode (detailed debug output)
    -q, --quiet             Suppress all console output (quiet mode)
    -l, --log FILE          Write all output to specified log file
        --no-emoji          Force ASCII status markers ([ok]/[fail]) instead
                            of emoji (same effect as NDAAL_NO_EMOJI=1)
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
				# `${2:?…}` aborts a non-interactive shell with status 1, but
				# skills/bash "Standard CLI options" treats a broken -l/--log
				# as a log-path guard -> exit 2 (the path-guard code, not the
				# exit-64 unknown-flag usage class), and every script's own
				# shdoc says 2. An explicit check is the only way to honour that.
				if (($# < 2)) || [[ -z "${2}" ]]; then
					printf "Error: %s -l/--log requires a FILE argument\n" \
						"${NDAAL_MARK_FAIL}" >&2
					print_usage >&2
					exit 2
				fi
				# A FILE starting with `-` is a mistyped flag, not a path.
				# Without this, `-l -q` silently creates a file literally
				# named `-q`, and every later command that takes the path
				# without an end-of-options marker misparses it as an option.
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
				# Accept-and-ignore.  The emoji gate near the top of the file
				# already scanned "$@" for this flag at load time -- it has to,
				# because NDAAL_MARK_OK/FAIL/WARN/SKIP are readonly long before any
				# parser runs.  This arm exists so the flag the gate honours is
				# also a flag the parser ACCEPTS; without it every --no-emoji
				# invocation dies at the `*)` arm with exit 64.
				shift
				;;
			--)
				shift
				BRU_EXTRA_ARGS+=("${@}")
				break
				;;
			-*)
				printf "Error: %s unknown option: %s\n" "${NDAAL_MARK_FAIL}" "${1}" >&2
				print_usage >&2
				exit 64
				;;
			*)
				if [[ -n "${ENVIRONMENT}" ]]; then
					printf "Error: %s only one ENVIRONMENT may be given (pass CLI arguments after --): %s\n" \
						"${NDAAL_MARK_FAIL}" "${1}" >&2
					print_usage >&2
					exit 64
				fi
				ENVIRONMENT="${1}"
				shift
				;;
		esac
	done
}
# ===================

# -------------------
# Bruno collection runner.
# -------------------

# @description Count the requests a Bruno JSON report says were executed.
# @arg $1 string Path of the --reporter-json file.
# @stdout The number of executed requests; nothing when the file is unreadable.
count_executed_requests() {
	node -e '
const fs = require("fs");
try {
  const data = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
  const runs = Array.isArray(data) ? data : [data];
  let n = 0;
  for (const run of runs) n += (run.results || []).length;
  process.stdout.write(String(n));
} catch (e) {
  process.exit(1);
}' "${1}" 2> /dev/null || true
}

# @description Run one collection folder and check it ran all of its requests.
# @arg $1 string Folder name under collections/.
# @exitcode 0 The CLI passed and executed one request per .bru file.
# @exitcode 1 The CLI failed, or executed fewer requests than expected.
run_folder() {
	local name="${1}"
	local folder="collections/${name}"
	local json_report="${RESULTS_DIR}/bruno-results-${name}.json"
	local junit_report="${RESULTS_DIR}/bruno-results-${name}.xml"
	local -a bru_files=("${folder}"/*.bru)
	local -i expected=${#bru_files[@]}
	local executed=""
	local -i rc=0

	log_info "folder ${name}: ${expected} request(s)"
	rm -f -v -- "${json_report}" "${junit_report}" > /dev/null
	"${TIMEOUT_CMD[@]}" npm --cache "${NPM_CACHE}" exec --yes -- \
		"${BRUNO_CLI}" run "${folder}" \
		--env "${ENVIRONMENT}" \
		--reporter-json "${json_report}" \
		--reporter-junit "${junit_report}" \
		"${INSECURE_FLAG[@]}" "${BRU_EXTRA_ARGS[@]}" || rc=$?

	executed="$(count_executed_requests "${json_report}")"
	if ((rc != 0)); then
		printf "Error: %s folder %s failed (exit %d)\n" "${NDAAL_MARK_FAIL}" "${name}" "${rc}" >&2
		return 1
	fi
	if [[ ! "${executed}" =~ ^[0-9]+$ ]] || ((executed != expected)); then
		printf "Error: %s folder %s ran %s of %d request(s): a truncated run is a failure\n" \
			"${NDAAL_MARK_FAIL}" "${name}" "${executed:-no}" "${expected}" >&2
		return 1
	fi
	log_info "folder ${name}: passed, ${executed} of ${expected} request(s) ran"
	return 0
}

main() {
	local sub=""
	local -i failed=0 folders=0

	parse_cli_options "${@}"
	if ((VERBOSE)); then
		log_info "verbose mode enabled for ${SCRIPT_NAME}"
	fi

	ENVIRONMENT="${ENVIRONMENT:-development}"
	if [[ ! "${ENVIRONMENT}" =~ ^[a-z][a-z0-9_-]*$ ]]; then
		printf "Error: %s invalid ENVIRONMENT name: %s\n" "${NDAAL_MARK_FAIL}" "${ENVIRONMENT}" >&2
		exit 64
	fi
	if [[ ! -f "${SCRIPT_PATH}/environments/${ENVIRONMENT}.bru" ]]; then
		printf "Error: %s no environment file environments/%s.bru\n" "${NDAAL_MARK_FAIL}" "${ENVIRONMENT}" >&2
		exit 64
	fi
	if ! check_command "npm" || ! check_command "node"; then
		exit 2
	fi

	BRUNO_CLI="${BRUNO_CLI:-@usebruno/cli@3.2.2}"
	NPM_CACHE="${BRUNO_NPM_CACHE:-${TMPDIR:-/tmp}/bruno-cache}"
	RESULTS_DIR="${BRUNO_RESULTS_DIR:-${SCRIPT_PATH}/results}"
	local folder_timeout="${BRUNO_FOLDER_TIMEOUT:-3600}"
	if [[ ! "${folder_timeout}" =~ ^[1-9][0-9]*$ ]]; then
		printf "Error: %s BRUNO_FOLDER_TIMEOUT must be a positive integer: %s\n" \
			"${NDAAL_MARK_FAIL}" "${folder_timeout}" >&2
		exit 64
	fi
	TIMEOUT_CMD=()
	if command -v timeout > /dev/null 2>&1; then
		TIMEOUT_CMD=(timeout -k 10 "${folder_timeout}")
	elif command -v gtimeout > /dev/null 2>&1; then
		TIMEOUT_CMD=(gtimeout -k 10 "${folder_timeout}")
	else
		log_warn "neither timeout nor gtimeout found: folders run WITHOUT a time cap"
	fi
	# Only the development environment may skip certificate verification.
	INSECURE_FLAG=()
	if [[ "${ENVIRONMENT}" == "development" ]]; then
		INSECURE_FLAG=(--insecure)
	fi

	mkdir -p -v -- "${RESULTS_DIR}" > /dev/null
	# The Bruno CLI resolves --env against the collection root (bruno.json).
	cd -- "${SCRIPT_PATH}"
	log_info "Bruno CLI ${BRUNO_CLI}, environment ${ENVIRONMENT}, reports in ${RESULTS_DIR}"

	for sub in collections/*/; do
		[[ -d "${sub}" ]] || continue
		sub="${sub%/}"
		folders+=1
		if ! run_folder "${sub#collections/}"; then
			failed+=1
		fi
	done

	if ((folders == 0)); then
		printf "Error: %s no collection folders under %s/collections\n" "${NDAAL_MARK_FAIL}" "${SCRIPT_PATH}" >&2
		exit 1
	fi
	if ((failed > 0)); then
		printf "Error: %s %d of %d Bruno folder(s) failed\n" "${NDAAL_MARK_FAIL}" "${failed}" "${folders}" >&2
		exit 1
	fi
	log_info "all ${folders} Bruno folder(s) passed"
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
