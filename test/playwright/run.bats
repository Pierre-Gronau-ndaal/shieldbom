#!/usr/bin/env bats
#
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
# SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>
#
# bats-core sister test for `run.sh` (test/playwright), built from
# skills/bash/assets/template.bats: the structural contract and the CLI
# overlay, plus behaviour tests of the report runner.
#
# The behaviour tests start no browser and no real server: stubs earlier on
# PATH stand in for node (the report server just sleeps), curl (the health
# probe), openssl, sqlite3, shieldbom (SHIELDBOM_BIN) and Playwright
# (PLAYWRIGHT_BIN). Each stub logs its call to STUB_LOG. The real suite runs
# in CI against real reports.

# shellcheck disable=SC2154  # BATS_TEST_DIRNAME, BATS_TEST_TMPDIR, output and status come from bats
# `run !` (used below) needs bats 1.5.0 or newer. bats_require_minimum_version
# itself exists only from bats 1.7.0 on and 127-fails the whole suite on the
# 1.5.0 floor (AlmaLinux 8): guarded as in skills/bats
# references/versions-and-portability.md.
if type -t bats_require_minimum_version > /dev/null; then
	bats_require_minimum_version 1.5.0
fi

# The CLI-overlay tests cap each run at 30 s, not the template's 10 s: this
# runner runs several stubbed tools per invocation, and on macOS the first
# exec of each freshly written stub costs about 0.4 s (measured 2026-12-15).

setup() {
	SCRIPT="${BATS_TEST_DIRNAME}/run.sh"
	# Portable bash resolver — macOS (Homebrew) AND Linux.  The old hardcoded
	# /usr/local/bin/bash is the macOS-Homebrew path, absent on Linux (bash is
	# /usr/bin/bash or /bin/bash), so the suite errored at setup in a Linux
	# container / CI image.  Pick the first bash >= 4.4 (skips macOS 3.2).
	if [[ -z "${BASH_BIN:-}" ]]; then
		local _cand
		for _cand in \
			/opt/homebrew/bin/bash /usr/local/bin/bash \
			"${HOMEBREW_PREFIX:+${HOMEBREW_PREFIX}/bin/bash}" \
			/usr/bin/bash /bin/bash; do
			[[ -n "${_cand}" && -x "${_cand}" ]] || continue
			"${_cand}" -c '((BASH_VERSINFO[0]>4||(BASH_VERSINFO[0]==4&&BASH_VERSINFO[1]>=4)))' 2> /dev/null \
				&& {
					BASH_BIN="${_cand}"
					break
				}
		done
		[[ -n "${BASH_BIN:-}" ]] || BASH_BIN="$(command -v bash || true)"
	fi
	export BASH_BIN
	_make_stubs
	GOOD_ARG="--"
	if command -v "timeout" > /dev/null 2>&1; then
		TIMEOUT_BIN="timeout"
	elif command -v "gtimeout" > /dev/null 2>&1; then
		TIMEOUT_BIN="gtimeout"
	else
		TIMEOUT_BIN=""
	fi
}

# --- flag-check helpers (shared by the mkdir/chmod/rm/mv/cp overlays) -------
# Emit every line invoking ${1} as a command, matched at a WORD boundary so a
# mid-line `... && mkdir bare` is checked too.  The overlays used an anchored
# `^[[:space:]]*cmd` loop while their skip-guard used `\bcmd`, so a flagless
# mid-line invocation passed the skip-guard yet yielded zero loop lines and the
# test passed VACUOUSLY.  Aligning both on the word boundary closes that.
_cmd_lines() {
	# Comment-stripped (drop full-comment lines, then trailing ` #...`) so a
	# command NAME mentioned in prose ("stat, mkdir and dirname") is not read
	# as an invocation — the pack's own "grep a comment-stripped view" rule.
	grep -vE '^[[:space:]]*#' "${SCRIPT}" \
		| sed 's/[[:space:]]#.*$//' \
		| { grep -E "(^|[^[:alnum:]_./-])${1}[[:space:]]" || true; }
}

# True iff ${1} (a command line) carries short option ${2} (one letter),
# bundled (`-Rv`) or standalone (`-v`), or the long form ${3}.  Matches only a
# real flag CLUSTER (start/space, `-`, option letters, the target letter), so
# the letter appearing inside an operand or filename never counts — the exact
# bug in the old `*' -'*'v'*` glob, which matched the v in "vendor_dir".
_has_flag() {
	local line="${1}" letter="${2}" longform="${3:-}"
	[[ "${line}" =~ (^|[[:space:]])-[A-Za-z]*"${letter}" ]] && return 0
	[[ -n "${longform}" && "${line}" == *" ${longform}"* ]] && return 0
	return 1
}

@test "run.sh exists and is executable" {
	[[ -f "${SCRIPT}" ]]
	[[ -x "${SCRIPT}" ]]
}

@test "run.sh passes bash -n syntax check" {
	run bash -n "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh passes shfmt format check" {
	command -v shfmt > /dev/null 2>&1 || skip "shfmt not on PATH"
	run shfmt -d -i 0 -bn -ci -sr "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh passes shellcheck -o all" {
	command -v shellcheck > /dev/null 2>&1 || skip "shellcheck not on PATH"
	# ShellCheck gained -o/--enable in 0.7.0.  AlmaLinux 8 ships an older EPEL
	# build that rejects it outright ("unrecognized option `-o'"), which turned a
	# tool-too-old condition into 18 hard FAILures across the matrix.  A tool that
	# cannot perform the check is a SKIP, exactly like one that is absent.
	shellcheck --help 2>&1 | grep -q -- '-o ' \
		|| skip "shellcheck too old for -o all (needs >= 0.7.0)"
	# `-o all` enables the OPTIONAL checks, four of which the canonical ndaal
	# boilerplate trips by design (SC2310 / SC2312 / SC2317 / SC2329).  Those are
	# disabled repo-wide in .shellcheckrc, so with no such file in scope this test
	# reports style noise about the boilerplate instead of a defect in the script.
	# That is how the canonical template failed this test whenever it was copied
	# outside a configured repo.  No config in scope, no verdict.
	local sc_root=""
	sc_root="$(cd "${BATS_TEST_DIRNAME}" && git rev-parse --show-toplevel 2> /dev/null || true)"
	if [[ -z "${sc_root}" ]] || [[ ! -f "${sc_root}/.shellcheckrc" ]]; then
		[[ -f "${BATS_TEST_DIRNAME}/.shellcheckrc" ]] \
			|| skip "no .shellcheckrc in scope — -o all would report boilerplate noise"
	fi
	run shellcheck -o all "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh has the canonical 3-line SPDX header" {
	run head -6 "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -q 'SPDX-License-Identifier: Apache-2.0'
	echo "${output}" | grep -q 'SPDX-FileCopyrightText: 2026 ndaal'
	echo "${output}" | grep -q 'SPDX-FileCopyrightText: Author: '
}

@test "run.sh installs the canonical ndaal trap set" {
	run grep -q "trap 'ndaal_cleanup' EXIT" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -q "trap 'ndaal_on_error' ERR" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -q "trap 'exit 129' HUP" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -q "trap 'exit 130' INT" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh enables errexit / errtrace / nounset / pipefail / inherit_errexit" {
	run grep -E '^set -o errexit' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^set -o errtrace' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^set -o nounset' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^set -o pipefail' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^shopt -s inherit_errexit' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "Strict mode: canonical CLAUDE.md set -o quartet is commented" {
	run grep -qF 'set -o errexit  # Exit on error' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF 'set -o errtrace # ERR trap fires in functions, subshells, and command' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF '# substitutions — REQUIRED for ndaal_on_error to work.' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF 'set -o nounset  # Exit on undefined variables' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF 'set -o pipefail # Exit on pipe failures' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "Strict mode: '# Strict mode' section header present" {
	run grep -qF '# Strict mode' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "Strict mode: no bare/condensed 'set -o errexit'" {
	run grep -qE '^[[:space:]]*set -o errexit[[:space:]]*$' "${SCRIPT}"
	[[ "${status}" -ne 0 ]]
}

@test "Strict mode: xtrace-OFF secret-leakage rationale documented" {
	run grep -qF 'xtrace is DELIBERATELY OFF' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF 'DEBUG=1 ./script.sh' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "Strict mode: xtrace is not unconditionally enabled (secret-leakage guard)" {
	run grep -nE '^[[:space:]]*set[[:space:]]+(-[a-z]*x|-o[[:space:]]+xtrace)' "${SCRIPT}"
	[[ "${status}" -ne 0 ]]
}

@test "Strict mode: xtrace is not redirected via BASH_XTRACEFD (anti-evasion)" {
	run grep -nE '^[[:space:]]*(export[[:space:]]+)?BASH_XTRACEFD=' "${SCRIPT}"
	[[ "${status}" -ne 0 ]]
}

@test "run.sh enforces bash >= 4.4 before strict mode" {
	run grep -E '^if \(\(BASH_VERSINFO\[0\] < 4\)\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	version_line="$(grep -nE '^if \(\(BASH_VERSINFO\[0\] < 4\)\)' "${SCRIPT}" | head -1 | cut -d: -f1)"
	strict_line="$(grep -nE '^set -o errexit' "${SCRIPT}" | head -1 | cut -d: -f1)"
	[[ -n "${version_line}" ]]
	[[ -n "${strict_line}" ]]
	[[ "${version_line}" -lt "${strict_line}" ]]
}

@test "run.sh exports deterministic LC_ALL / LANG / LC_COLLATE / TZ before umask" {
	run grep -E '^export LC_ALL=C' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^export LANG=C' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^export LC_COLLATE=C' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^export TZ=UTC' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF '# Deterministic locale and timezone — critical for security tooling so that' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF '# command output (sort, awk, date, find) is byte-parsable and timestamps' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF '# are unambiguous (no DST surprises). Aligns with bats setup_suite which' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF '# also sets LC_ALL=C so direct execution matches test-harness execution.' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	locale_line="$(grep -nE '^export LC_ALL=C' "${SCRIPT}" | head -1 | cut -d: -f1)"
	umask_line="$(grep -nE '^umask 077' "${SCRIPT}" | head -1 | cut -d: -f1)"
	[[ -n "${locale_line}" ]]
	[[ -n "${umask_line}" ]]
	[[ "${locale_line}" -lt "${umask_line}" ]]
}

@test "run.sh carries the canonical CLAUDE.md comment-block headers" {
	run grep -qFx '# ndaal Bash Boilerplate — strict mode, signal handling, deterministic env.' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^# Bash version check' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^# Strict mode$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^# Deterministic execution environment$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^# Defensive Bash options$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^# Robust signal handling and cleanup$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^# Script body starts here\.$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh sets canonical IFS, umask 077, and defensive shopt options" {
	run grep -qFx "IFS=\$'\\n\\t'" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^umask 077$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF '# Restrictive file creation mask: new files get 600, dirs 700.' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF '# Belt-and-suspenders with mktemp which already creates 0700 dirs.' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^shopt -s nullglob' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^shopt -s shift_verbose' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh defines NDAAL_TMPDIR + ndaal_cleanup() + ndaal_on_error()" {
	run grep -qE '^declare -i NDAAL_CLEANUP_DONE=0' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^NDAAL_TMPDIR=' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^readonly NDAAL_TMPDIR$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^ndaal_cleanup\(\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^ndaal_on_error\(\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh defines SCRIPT_NAME / SCRIPT_PATH / REPO_ROOT anchors with readonly" {
	# shellcheck disable=SC2016  # the literal source text is the pattern
	run grep -qFx 'SCRIPT_NAME="${0##*/}"' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^readonly SCRIPT_NAME$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^SCRIPT_PATH=' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^readonly SCRIPT_PATH$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^SCRIPT_PATH_WITH_NAME=' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^readonly SCRIPT_PATH_WITH_NAME$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^REPO_ROOT=' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^readonly REPO_ROOT$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh defines print_script_info" {
	run grep -E '^print_script_info\(\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh print_script_info uses the hardened ndaal footer" {
	run grep -E '^[[:space:]]*trap - ERR$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E '^[[:space:]]*set \+o errexit$' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	# The canonical print_script_info REUSES the top-captured SCRIPT_PATH /
	# SCRIPT_NAME; it no longer re-derives them with `cd -P -- $(dirname -- )`
	# inside the footer (that re-derive was removed — a relative BASH_SOURCE
	# stops resolving after the script's own `cd`). Asserting `cd -P -- ` /
	# `dirname -- ` / `Belt-and-braces` here pinned the SUPERSEDED body and
	# passed on the current one only by coincidental matches elsewhere.
	run grep -E 'local script_path="\$\{SCRIPT_PATH\}"' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -E 'local script_name="\$\{SCRIPT_NAME\}"' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh ends with the canonical 2-line exit footer" {
	run bash -c 'tail -n 2 "$1" | head -n 1 | grep -qE "^$"' _ "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run bash -c 'tail -n 1 "$1" | grep -qFx "exit 0"' _ "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh defines the canonical log_info / log_warn / log_skip helpers" {
	# The marker is CAPABILITY-GATED, not a hard-coded emoji: run.sh sets
	# NDAAL_MARK_OK='[ok]' by default and upgrades it to an emoji only when the
	# terminal and locale can render one (--no-emoji forces the plain form).
	#
	# An earlier revision of this test grepped for the literal
	#   log_info() { printf "Info: \u2705 %s\n" "${*}"; }
	# which run.sh has never contained.  The canonical template therefore
	# FAILED ITS OWN SUITE, and every script copied from it inherited the
	# failure — a test that cannot pass teaches nothing except to ignore it.
	# shellcheck disable=SC2016  # the literal source text is the pattern
	run grep -qF 'log_info() { printf "Info: %s %s\n" "${NDAAL_MARK_OK}" "${*}"; }' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^log_warn\(\) \{ printf' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^log_skip\(\) \{ printf' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	# The gate must have a plain-text default.  Without one the "capability"
	# is decorative and the emoji ships unconditionally.
	run grep -qF "NDAAL_MARK_OK='[ok]'" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh defines the canonical check_command helper" {
	run grep -qE '^check_command\(\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF "command -v \"\${1}\"" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "run.sh runs clean and exits 0" {
	run "${BASH_BIN}" "${SCRIPT}" "${GOOD_ARG}"
	[[ "${status}" -eq 0 ]]
}

# ---------------------------------------------------------------------------
# CLI option-handling tests — ACTIVE because run.sh ships the canonical
# five-option overlay (-h/-V/-v/-q/-l).  If you copy run.sh and DELETE the
# overlay for a flag-less script, delete these seven @test blocks too.  See
# skills/bats/assets/template.bats for the generic (commented) overlay.
# ---------------------------------------------------------------------------

@test "run.sh --help exits 0 and lists the five canonical options" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" --help
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -q 'OPTIONS:'
	echo "${output}" | grep -q -- '-h, --help'
	echo "${output}" | grep -q -- '-V, --version'
	echo "${output}" | grep -q -- '-v, --verbose'
	echo "${output}" | grep -q -- '-q, --quiet'
	echo "${output}" | grep -q -- '-l, --log'
}

@test "run.sh -h exits 0 and prints OPTIONS" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -h
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -q 'OPTIONS:'
}

@test "run.sh --version exits 0 and prints a semantic version" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" --version
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -qE 'run\.sh [0-9]+\.[0-9]+\.[0-9]+'
}

@test "run.sh -V exits 0 and prints a semantic version" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -V
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -qE 'run\.sh [0-9]+\.[0-9]+\.[0-9]+'
}

@test "run.sh --help short-circuits BEFORE main's side effects" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" --help
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -q 'OPTIONS:'
	# main()'s trivial-body log line must NOT appear — parse_cli_options exits
	# on --help before check_command / log_info run.  `run !`, not a bare `!`:
	# bats ignores the status of a `!` pipeline that is not the last command
	# (SC2314), so that form could never fail.  Each `run` overwrites $output,
	# so the help text is saved first.
	local help_text="${output}"
	run ! grep -q 'ran successfully' <<< "${help_text}"
	run ! grep -qE '^Error: (❌|\[fail\])' <<< "${help_text}"
}

@test "run.sh rejects an unknown flag with a usage error (exit 64)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" --definitely-not-a-flag
	[[ "${status}" -eq 64 ]]
}

# ---------------------------------------------------------------------------
# -l/--log argument validation.
#
# skills/bash "Standard CLI options": `-l` / `--log` with no FILE (or an
# unwritable path) is a usage error -> exit 2.
#
# Both cases used to be false greens, and they are driven END TO END here
# rather than grepped, because the failure was invisible in the source: `tee`
# runs inside a process substitution, so its failure never reaches the shell's
# exit status. The script printed `tee: …: Permission denied`, exited 0, and
# wrote no log — an operator who asked for an audit log silently got none.
# ---------------------------------------------------------------------------

@test "run.sh -l with no FILE is a usage error (exit 2)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	# `${2:?…}` aborts with status 1, not 2 — this pins the documented code.
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l
	[[ "${status}" -eq 2 ]]
}

@test "run.sh -l with an unwritable path fails loudly and writes no log" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local dir="${BATS_TEST_TMPDIR}/ro"
	mkdir -p "${dir}"
	chmod 0500 "${dir}"
	# Skip rather than false-pass when the probe cannot be set up: running as
	# root ignores the mode bits, and a green here would mean nothing.
	if : 2> /dev/null >> "${dir}/probe.log"; then
		chmod 0700 "${dir}"
		skip "cannot make a directory unwritable in this environment (root?)"
	fi

	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" \
		-l "${dir}/out.log" --help
	chmod 0700 "${dir}"

	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"-l/--log"* ]]
	[[ ! -e "${dir}/out.log" ]]
}

# A log path is an attacker-influenced filesystem write. These four tests are
# the security half of -l, and each was RED before the guard it covers existed.
@test "run.sh -l refuses to write through a symlink (CWE-59)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local victim="${BATS_TEST_TMPDIR}/victim.txt"
	local link="${BATS_TEST_TMPDIR}/attack.log"
	printf "VICTIM CONTENT\n" > "${victim}"
	ln -s "${victim}" "${link}"

	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l "${link}"

	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"symlink"* ]]
	# The whole point: the victim must be untouched.
	run grep -c 'Info:' "${victim}"
	[[ "${output}" = "0" ]]
}

# A DANGLING symlink is the nastier variant: `>>` creates the target, so the
# attacker does not even need the file to exist first.
@test "run.sh -l refuses a dangling symlink and does not create its target" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local target="${BATS_TEST_TMPDIR}/never_create_me.txt"
	local link="${BATS_TEST_TMPDIR}/dangling.log"
	ln -s "${target}" "${link}"

	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l "${link}"

	[[ "${status}" -eq 2 ]]
	[[ ! -e "${target}" ]]
}

# `umask 077` only applies at CREATION, so an existing loose log keeps its mode
# and every line the script prints lands in a file every user can read.
@test "run.sh -l tightens an existing log that every user can read to 0600" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local log="${BATS_TEST_TMPDIR}/loose.log"
	: > "${log}"
	chmod 0666 "${log}"

	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_ARG}"

	[[ "${status}" -eq 0 ]]
	local mode
	# GNU form first: GNU `stat -f` is --file-system and prints the file system
	# of the log before it fails on the '%Lp' operand, so the BSD-first order
	# compared that text with "600" on Linux (Debian 13, 2026-09-24).
	mode="$(command -p stat -c '%a' "${log}" 2> /dev/null || command -p stat -f '%Lp' "${log}")"
	[[ "${mode}" = "600" ]]
}

# The pre-scan runs BEFORE the option parser, so a `-`-leading value used to be
# acted on (creating a file named `-q`) and only then rejected — validation
# after the side effect it was meant to prevent.
@test "run.sh -l rejects a dash-leading FILE without creating it" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	cd "${BATS_TEST_TMPDIR}" || return 1
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l -q
	[[ "${status}" -eq 2 ]]
	[[ ! -e "${BATS_TEST_TMPDIR}/-q" ]]
}

@test "run.sh -l with a writable path exits 0 and actually writes the log" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local log="${BATS_TEST_TMPDIR}/good.log"
	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_ARG}"
	[[ "${status}" -eq 0 ]]
	# Non-empty: an exit 0 with an empty log is the same false green.
	[[ -s "${log}" ]]
}

# The SECOND run is the one that reaches the existing-log pre-scan (owner and
# mode probes), so a test that runs the script once cannot see a broken probe.
# With the BSD-first order, GNU `stat -f` printed the file system of the log
# before failing on its operand; the captured owner was that text, not a uid,
# and every second run on Linux was refused with "not owned by this user"
# (Debian 13, 2026-09-24). macOS passes either way, which is why it shipped.
@test "run.sh -l run twice on the same FILE succeeds both times and appends" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local log="${BATS_TEST_TMPDIR}/twice.log"
	local first_size mode

	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_ARG}"
	[[ "${status}" -eq 0 ]]
	first_size="$(wc -c < "${log}")"

	run "${TIMEOUT_BIN}" -k 2 30 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_ARG}"
	[[ "${status}" -eq 0 ]]
	[[ "${output}" != *"not owned by this user"* ]]
	# Appended, not truncated: an audit log must keep what run 1 wrote.
	[[ "$(wc -c < "${log}")" -gt "${first_size}" ]]
	mode="$(command -p stat -c '%a' "${log}" 2> /dev/null || command -p stat -f '%Lp' "${log}")"
	[[ "${mode}" = "600" ]]
}

# A `stat` earlier on PATH that understands neither the GNU nor the BSD form
# (cargo-scan installs one as ~/.cargo/bin/stat) made both owner probes fail:
# every EXISTING log was refused as "not owned by this user (uid unknown)", and
# the mode probe came back empty, so a log every user could read was never tightened.
# The probes must use the system stat (`command -p stat`), whatever PATH says.
@test "run.sh -l ignores a foreign stat earlier on PATH (owner and mode probes)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local fake="${BATS_TEST_TMPDIR}/fakebin"
	local log="${BATS_TEST_TMPDIR}/shadowed.log"
	local mode
	mkdir -p "${fake}"
	printf '#!/bin/sh\necho "error: unexpected argument" >&2\nexit 2\n' > "${fake}/stat"
	chmod 0755 "${fake}/stat"
	: > "${log}"
	chmod 0666 "${log}"

	PATH="${fake}:${PATH}" run "${TIMEOUT_BIN}" -k 2 30 \
		"${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_ARG}"

	[[ "${status}" -eq 0 ]]
	[[ "${output}" != *"not owned by this user"* ]]
	mode="$(command -p stat -c '%a' "${log}" 2> /dev/null \
		|| command -p stat -f '%Lp' "${log}")"
	[[ "${mode}" = "600" ]]
}

@test "run.sh's parser defines the five canonical option arms" {
	run grep -qE '^\s*-h \| --help\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^\s*-V \| --version\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^\s*-v \| --verbose\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^\s*-q \| --quiet\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qE '^\s*-l \| --log\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "mkdir invocations use -p -v" {
	grep -qE '\bmkdir[[:space:]]' "${SCRIPT}" || skip "script does not use mkdir"
	while IFS= read -r line; do
		{ _has_flag "${line}" p && _has_flag "${line}" v; } || {
			printf "mkdir line missing -p AND -v: %s\n" "${line}" >&2
			false
		}
	done < <(_cmd_lines mkdir)
}

@test "chmod invocations use -v" {
	grep -qE '\bchmod[[:space:]]' "${SCRIPT}" || skip "script does not use chmod"
	while IFS= read -r line; do
		_has_flag "${line}" v --verbose || {
			printf "chmod line missing -v: %s\n" "${line}" >&2
			false
		}
	done < <(_cmd_lines chmod)
}

@test "rm invocations use -f -v (non-recursive variant)" {
	grep -qE '\brm[[:space:]]' "${SCRIPT}" || skip "script does not use rm"
	local non_recursive_lines
	non_recursive_lines="$(
		_cmd_lines rm \
			| { grep -vE ' -r| -[a-z]*r' || true; } \
			| { grep -vE '"\$\{[A-Za-z_][A-Za-z0-9_]*\[@\]\}"' || true; }
	)"
	[[ -n "${non_recursive_lines}" ]] || skip "all rm invocations are recursive or array-driven — exempt"
	while IFS= read -r line; do
		{ _has_flag "${line}" f --force && _has_flag "${line}" v --verbose; } || {
			printf "rm line (non-recursive) missing -f AND -v: %s\n" "${line}" >&2
			false
		}
	done <<< "${non_recursive_lines}"
}

@test "mv invocations use -v" {
	grep -qE '\bmv[[:space:]]' "${SCRIPT}" || skip "script does not use mv"
	while IFS= read -r line; do
		_has_flag "${line}" v --verbose || {
			printf "mv line missing -v: %s\n" "${line}" >&2
			false
		}
	done < <(_cmd_lines mv)
}

@test "cp invocations use -f -p -v" {
	grep -qE '\bcp[[:space:]]' "${SCRIPT}" || skip "script does not use cp"
	while IFS= read -r line; do
		{ _has_flag "${line}" f --force \
			&& _has_flag "${line}" p --preserve \
			&& _has_flag "${line}" v --verbose; } || {
			printf "cp line missing -f AND/OR -p AND/OR -v: %s\n" "${line}" >&2
			false
		}
	done < <(_cmd_lines cp)
}

@test "ships its generated shdoc sibling README when the script is annotated" {
	# Repo-wide skip-aware sweep (added 2026-06-07): only scripts carrying
	# shdoc @-tags get a sibling <script>.README.md, so unannotated scripts
	# skip cleanly.  Hard enforcement for annotated scripts lives in
	# scripts/quality_gates.sh gate 114 (create_for_bash_sibling_readme.md.sh).
	grep -qE '^[[:space:]]*#[[:space:]]*@(file|brief|description|arg|exitcode|example|section|stdout)' "${SCRIPT}" 2> /dev/null \
		|| skip "no shdoc @-tags — sibling README not required"
	[[ -f "${SCRIPT%.sh}.README.md" ]]
}

@test "every log_* helper the script calls is defined in it (an undefined one turns an error path into exit 127)" {
	# WHY: the no-JSON-engine path called log_error, which the script never defined, so a missing jq/jaq ended in
	# "log_error: command not found" and exit 127 instead of the message it was written to print.
	local name missing=""
	# shellcheck disable=SC2013  # helper names are single words
	for name in $(grep -oE '\blog_[a-z_]+' "${SCRIPT}" | sort -u); do
		grep -qE "^${name}\(\)" "${SCRIPT}" || missing+=" ${name}"
	done
	[[ -z "${missing}" ]] || {
		printf 'called but not defined:%s\n' "${missing}" >&2
		return 1
	}
}

# ---------------------------------------------------------------------------
# Behaviour of the runner, driven through stubs.
# ---------------------------------------------------------------------------

# Write the stubs into ${BATS_TEST_TMPDIR}/stubbin, put them first on PATH and
# point the runner at them.
_make_stubs() {
	local stub_dir="${BATS_TEST_TMPDIR}/stubbin"
	mkdir -p "${stub_dir}"
	export STUB_LOG="${BATS_TEST_TMPDIR}/calls.log"
	: > "${STUB_LOG}"
	cat > "${stub_dir}/node" << 'STUB'
#!/usr/bin/env bash
printf "node %s\n" "$*" >> "${STUB_LOG}"
if [[ "${1:-}" == *serve-reports.mjs ]]; then
	[[ -n "${STUB_SERVER_DIES:-}" ]] && exit 1
	printf "%s\n" "$$" > "${STUB_SERVER_PIDFILE:-/dev/null}"
	exec sleep 300
fi
exec "${REAL_NODE:-/usr/bin/false}" "$@"
STUB
	cat > "${stub_dir}/curl" << 'STUB'
#!/usr/bin/env bash
printf "curl %s\n" "$*" >> "${STUB_LOG}"
exit "${STUB_CURL_RC:-0}"
STUB
	cat > "${stub_dir}/openssl" << 'STUB'
#!/usr/bin/env bash
printf "openssl %s\n" "$*" >> "${STUB_LOG}"
case "${1:-}" in
	x509) exit "${STUB_CHECKEND_RC:-0}" ;;
	req)
		while (($# > 0)); do
			case "${1}" in
				-keyout | -out) printf "pem\n" > "${2}" ;;
				*) ;;
			esac
			shift
		done
		;;
	*) ;;
esac
exit 0
STUB
	cat > "${stub_dir}/sqlite3" << 'STUB'
#!/usr/bin/env bash
printf "sqlite3 %s\n" "$*" >> "${STUB_LOG}"
cat > /dev/null
exit "${STUB_SQLITE_RC:-0}"
STUB
	cat > "${stub_dir}/shieldbom" << 'STUB'
#!/usr/bin/env bash
printf "shieldbom HOME=%s %s\n" "${HOME}" "$*" >> "${STUB_LOG}"
if [[ "${1:-}" == "scan" ]]; then
	[[ -n "${STUB_SCAN_FAILS:-}" ]] && {
		printf "boom\n" >&2
		exit 2
	}
	printf "<!DOCTYPE html><html></html>\n"
	exit 1
fi
exit 0
STUB
	cat > "${stub_dir}/playwright" << 'STUB'
#!/usr/bin/env bash
printf "playwright %s BASE_URL=%s NODE_EXTRA_CA_CERTS=%s PWD=%s\n" "$*" "${BASE_URL:-}" "${NODE_EXTRA_CA_CERTS:-}" "${PWD}" >> "${STUB_LOG}"
exit "${STUB_PW_RC:-0}"
STUB
	chmod 0755 "${stub_dir}"/*
	PATH="${stub_dir}:${PATH}"
	export PATH
	export SHIELDBOM_BIN="${stub_dir}/shieldbom"
	export PLAYWRIGHT_BIN="${stub_dir}/playwright"
	export PLAYWRIGHT_TLS_DIR="${BATS_TEST_TMPDIR}/tls"
	export PLAYWRIGHT_PORT=18443
	export STUB_SERVER_PIDFILE="${BATS_TEST_TMPDIR}/server.pid"
}

@test "renders four offline reports, serves them over HTTPS and runs Playwright" {
	run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	[[ "${output}" == *"rendered 4 reports"* ]]
	[[ "${output}" == *"Playwright suite passed"* ]]
	run grep -c '^shieldbom HOME=.* scan .* --offline --allow-stale$' "${STUB_LOG}"
	[[ "${output}" == "4" ]]
	run grep -c '^shieldbom HOME=.* db import ' "${STUB_LOG}"
	[[ "${output}" == "1" ]]
	run grep '^playwright ' "${STUB_LOG}"
	[[ "${output}" == "playwright test BASE_URL=https://localhost:18443 NODE_EXTRA_CA_CERTS=${PLAYWRIGHT_TLS_DIR}/dev-cert.pem PWD=${BATS_TEST_DIRNAME}" ]]
}

@test "the report server is stopped after the run" {
	run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	local pid
	pid="$(cat "${STUB_SERVER_PIDFILE}")"
	run kill -0 "${pid}"
	[[ "${status}" -ne 0 ]]
}

@test "the report server is stopped when Playwright fails, and the run fails" {
	STUB_PW_RC=1 run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"Playwright failed (exit 1)"* ]]
	local pid
	pid="$(cat "${STUB_SERVER_PIDFILE}")"
	run kill -0 "${pid}"
	[[ "${status}" -ne 0 ]]
}

@test "arguments after -- reach playwright test unchanged" {
	run "${BASH_BIN}" "${SCRIPT}" -- --project=chromium -g "script injection"
	[[ "${status}" -eq 0 ]]
	run grep -c '^playwright test --project=chromium -g script injection BASE_URL=' "${STUB_LOG}"
	[[ "${output}" == "1" ]]
}

@test "a missing certificate is created with CA:TRUE and a localhost SAN" {
	run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	[[ -f "${PLAYWRIGHT_TLS_DIR}/dev-cert.pem" && -f "${PLAYWRIGHT_TLS_DIR}/dev-key.pem" ]]
	run grep '^openssl req ' "${STUB_LOG}"
	[[ "${output}" == *"basicConstraints=critical,CA:TRUE"* ]]
	[[ "${output}" == *"subjectAltName=DNS:localhost,IP:127.0.0.1,IP:::1"* ]]
}

@test "a valid certificate is reused, not regenerated" {
	mkdir -p "${PLAYWRIGHT_TLS_DIR}"
	printf "pem\n" > "${PLAYWRIGHT_TLS_DIR}/dev-cert.pem"
	printf "pem\n" > "${PLAYWRIGHT_TLS_DIR}/dev-key.pem"
	run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	[[ "${output}" == *"reusing dev certificate"* ]]
	run grep -c '^openssl req ' "${STUB_LOG}"
	[[ "${output}" == "0" ]]
}

@test "a certificate about to expire is regenerated" {
	mkdir -p "${PLAYWRIGHT_TLS_DIR}"
	printf "pem\n" > "${PLAYWRIGHT_TLS_DIR}/dev-cert.pem"
	printf "pem\n" > "${PLAYWRIGHT_TLS_DIR}/dev-key.pem"
	STUB_CHECKEND_RC=1 run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -c '^openssl req ' "${STUB_LOG}"
	[[ "${output}" == "1" ]]
}

@test "a report that cannot be rendered fails the run before Playwright starts" {
	STUB_SCAN_FAILS=1 run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -ne 0 ]]
	[[ "${output}" == *"shieldbom could not render report.html (exit 2)"* ]]
	[[ "${output}" == *"boom"* ]]
	run grep -c '^playwright ' "${STUB_LOG}"
	[[ "${output}" == "0" ]]
}

@test "a server that never answers fails the run before Playwright starts" {
	STUB_SERVER_DIES=1 STUB_CURL_RC=7 run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -ne 0 ]]
	[[ "${output}" == *"report server did not answer on port 18443"* ]]
	run grep -c '^playwright ' "${STUB_LOG}"
	[[ "${output}" == "0" ]]
}

@test "a missing shieldbom binary exits 2" {
	SHIELDBOM_BIN="${BATS_TEST_TMPDIR}/nope" run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"shieldbom binary not found"* ]]
}

@test "a missing Playwright install exits 2 and says to run npm ci" {
	PLAYWRIGHT_BIN="${BATS_TEST_TMPDIR}/nope" run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"run npm ci in"* ]]
}

@test "a missing sqlite3 exits 2" {
	rm -f "${BATS_TEST_TMPDIR}/stubbin/sqlite3"
	local empty="${BATS_TEST_TMPDIR}/emptybin"
	mkdir -p "${empty}"
	local tool
	for tool in mktemp dirname git rm uname awk grep head cat tee; do
		if command -v "${tool}" > /dev/null 2>&1; then
			ln -s "$(command -v "${tool}")" "${empty}/${tool}"
		fi
	done
	PATH="${BATS_TEST_TMPDIR}/stubbin:${empty}" run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"sqlite3 is not installed"* ]]
}

@test "an invalid PLAYWRIGHT_PORT is a usage error (exit 64)" {
	local port
	for port in 0 80 65536 abc -1; do
		PLAYWRIGHT_PORT="${port}" run "${BASH_BIN}" "${SCRIPT}"
		[[ "${status}" -eq 64 ]]
	done
}

@test "a stray argument is a usage error (exit 64)" {
	run "${BASH_BIN}" "${SCRIPT}" chromium
	[[ "${status}" -eq 64 ]]
	[[ "${output}" == *"pass Playwright arguments after --"* ]]
}
