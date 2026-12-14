#!/usr/bin/env bats
#
# SPDX-License-Identifier: Apache-2.0
# SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
# SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>
#
# bats-core sister test for `verify_elf_hardening.sh`, built from
# skills/bash/assets/template.bats: the structural contract and the CLI
# overlay, plus behaviour tests of the four ELF checks.
#
# The behaviour tests never need a Linux linker: a stub `readelf` earlier on
# PATH prints canned output chosen by the CONTENT of the file it is given
# (a file holding "pass" gets the passing headers, "exec" a non-PIE header,
# and so on). The real ELF files are checked by CI, on the release binaries.

# shellcheck disable=SC2154  # BATS_TEST_DIRNAME, BATS_TEST_TMPDIR, output and status come from bats
# `run !` (used below) needs bats 1.5.0 or newer. bats_require_minimum_version
# itself exists only from bats 1.7.0 on and 127-fails the whole suite on the
# 1.5.0 floor (AlmaLinux 8): guarded as in skills/bats
# references/versions-and-portability.md.
if type -t bats_require_minimum_version > /dev/null; then
	bats_require_minimum_version 1.5.0
fi

setup() {
	SCRIPT="${BATS_TEST_DIRNAME}/verify_elf_hardening.sh"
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
	_make_readelf_stub
	GOOD_BIN="${BATS_TEST_TMPDIR}/good.elf"
	printf "pass\n" > "${GOOD_BIN}"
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

@test "verify_elf_hardening.sh exists and is executable" {
	[[ -f "${SCRIPT}" ]]
	[[ -x "${SCRIPT}" ]]
}

@test "verify_elf_hardening.sh passes bash -n syntax check" {
	run bash -n "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "verify_elf_hardening.sh passes shfmt format check" {
	command -v shfmt > /dev/null 2>&1 || skip "shfmt not on PATH"
	run shfmt -d -i 0 -bn -ci -sr "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "verify_elf_hardening.sh passes shellcheck -o all" {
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

@test "verify_elf_hardening.sh has the canonical 3-line SPDX header" {
	run head -6 "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -q 'SPDX-License-Identifier: Apache-2.0'
	echo "${output}" | grep -q 'SPDX-FileCopyrightText: 2026 ndaal'
	echo "${output}" | grep -q 'SPDX-FileCopyrightText: Author: '
}

@test "verify_elf_hardening.sh installs the canonical ndaal trap set" {
	run grep -q "trap 'ndaal_cleanup' EXIT" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -q "trap 'ndaal_on_error' ERR" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -q "trap 'exit 129' HUP" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -q "trap 'exit 130' INT" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "verify_elf_hardening.sh enables errexit / errtrace / nounset / pipefail / inherit_errexit" {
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

@test "verify_elf_hardening.sh enforces bash >= 4.4 before strict mode" {
	run grep -E '^if \(\(BASH_VERSINFO\[0\] < 4\)\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	version_line="$(grep -nE '^if \(\(BASH_VERSINFO\[0\] < 4\)\)' "${SCRIPT}" | head -1 | cut -d: -f1)"
	strict_line="$(grep -nE '^set -o errexit' "${SCRIPT}" | head -1 | cut -d: -f1)"
	[[ -n "${version_line}" ]]
	[[ -n "${strict_line}" ]]
	[[ "${version_line}" -lt "${strict_line}" ]]
}

@test "verify_elf_hardening.sh exports deterministic LC_ALL / LANG / LC_COLLATE / TZ before umask" {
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

@test "verify_elf_hardening.sh carries the canonical CLAUDE.md comment-block headers" {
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

@test "verify_elf_hardening.sh sets canonical IFS, umask 077, and defensive shopt options" {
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

@test "verify_elf_hardening.sh defines NDAAL_TMPDIR + ndaal_cleanup() + ndaal_on_error()" {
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

@test "verify_elf_hardening.sh defines SCRIPT_NAME / SCRIPT_PATH / REPO_ROOT anchors with readonly" {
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

@test "verify_elf_hardening.sh defines print_script_info" {
	run grep -E '^print_script_info\(\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "verify_elf_hardening.sh print_script_info uses the hardened ndaal footer" {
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

@test "verify_elf_hardening.sh ends with the canonical 2-line exit footer" {
	run bash -c 'tail -n 2 "$1" | head -n 1 | grep -qE "^$"' _ "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run bash -c 'tail -n 1 "$1" | grep -qFx "exit 0"' _ "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "verify_elf_hardening.sh defines the canonical log_info / log_warn / log_skip helpers" {
	# The marker is CAPABILITY-GATED, not a hard-coded emoji: verify_elf_hardening.sh sets
	# NDAAL_MARK_OK='[ok]' by default and upgrades it to an emoji only when the
	# terminal and locale can render one (--no-emoji forces the plain form).
	#
	# An earlier revision of this test grepped for the literal
	#   log_info() { printf "Info: \u2705 %s\n" "${*}"; }
	# which verify_elf_hardening.sh has never contained.  The canonical template therefore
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

@test "verify_elf_hardening.sh defines the canonical check_command helper" {
	run grep -qE '^check_command\(\)' "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
	run grep -qF "command -v \"\${1}\"" "${SCRIPT}"
	[[ "${status}" -eq 0 ]]
}

@test "verify_elf_hardening.sh runs clean and exits 0" {
	run "${BASH_BIN}" "${SCRIPT}" "${GOOD_BIN}"
	[[ "${status}" -eq 0 ]]
}

# ---------------------------------------------------------------------------
# CLI option-handling tests — ACTIVE because verify_elf_hardening.sh ships the canonical
# five-option overlay (-h/-V/-v/-q/-l).  If you copy verify_elf_hardening.sh and DELETE the
# overlay for a flag-less script, delete these seven @test blocks too.  See
# skills/bats/assets/template.bats for the generic (commented) overlay.
# ---------------------------------------------------------------------------

@test "verify_elf_hardening.sh --help exits 0 and lists the five canonical options" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" --help
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -q 'OPTIONS:'
	echo "${output}" | grep -q -- '-h, --help'
	echo "${output}" | grep -q -- '-V, --version'
	echo "${output}" | grep -q -- '-v, --verbose'
	echo "${output}" | grep -q -- '-q, --quiet'
	echo "${output}" | grep -q -- '-l, --log'
}

@test "verify_elf_hardening.sh -h exits 0 and prints OPTIONS" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -h
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -q 'OPTIONS:'
}

@test "verify_elf_hardening.sh --version exits 0 and prints a semantic version" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" --version
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -qE 'verify_elf_hardening\.sh [0-9]+\.[0-9]+\.[0-9]+'
}

@test "verify_elf_hardening.sh -V exits 0 and prints a semantic version" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -V
	[[ "${status}" -eq 0 ]]
	echo "${output}" | grep -qE 'verify_elf_hardening\.sh [0-9]+\.[0-9]+\.[0-9]+'
}

@test "verify_elf_hardening.sh --help short-circuits BEFORE main's side effects" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" --help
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

@test "verify_elf_hardening.sh rejects an unknown flag with a usage error (exit 64)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" --definitely-not-a-flag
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

@test "verify_elf_hardening.sh -l with no FILE is a usage error (exit 2)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	# `${2:?…}` aborts with status 1, not 2 — this pins the documented code.
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l
	[[ "${status}" -eq 2 ]]
}

@test "verify_elf_hardening.sh -l with an unwritable path fails loudly and writes no log" {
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

	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" \
		-l "${dir}/out.log" --help
	chmod 0700 "${dir}"

	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"-l/--log"* ]]
	[[ ! -e "${dir}/out.log" ]]
}

# A log path is an attacker-influenced filesystem write. These four tests are
# the security half of -l, and each was RED before the guard it covers existed.
@test "verify_elf_hardening.sh -l refuses to write through a symlink (CWE-59)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local victim="${BATS_TEST_TMPDIR}/victim.txt"
	local link="${BATS_TEST_TMPDIR}/attack.log"
	printf "VICTIM CONTENT\n" > "${victim}"
	ln -s "${victim}" "${link}"

	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l "${link}"

	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"symlink"* ]]
	# The whole point: the victim must be untouched.
	run grep -c 'Info:' "${victim}"
	[[ "${output}" = "0" ]]
}

# A DANGLING symlink is the nastier variant: `>>` creates the target, so the
# attacker does not even need the file to exist first.
@test "verify_elf_hardening.sh -l refuses a dangling symlink and does not create its target" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local target="${BATS_TEST_TMPDIR}/never_create_me.txt"
	local link="${BATS_TEST_TMPDIR}/dangling.log"
	ln -s "${target}" "${link}"

	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l "${link}"

	[[ "${status}" -eq 2 ]]
	[[ ! -e "${target}" ]]
}

# `umask 077` only applies at CREATION, so an existing loose log keeps its mode
# and every line the script prints lands in a file every user can read.
@test "verify_elf_hardening.sh -l tightens an existing log that every user can read to 0600" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local log="${BATS_TEST_TMPDIR}/loose.log"
	: > "${log}"
	chmod 0666 "${log}"

	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_BIN}"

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
@test "verify_elf_hardening.sh -l rejects a dash-leading FILE without creating it" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	cd "${BATS_TEST_TMPDIR}" || return 1
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l -q
	[[ "${status}" -eq 2 ]]
	[[ ! -e "${BATS_TEST_TMPDIR}/-q" ]]
}

@test "verify_elf_hardening.sh -l with a writable path exits 0 and actually writes the log" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local log="${BATS_TEST_TMPDIR}/good.log"
	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_BIN}"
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
@test "verify_elf_hardening.sh -l run twice on the same FILE succeeds both times and appends" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local log="${BATS_TEST_TMPDIR}/twice.log"
	local first_size mode

	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_BIN}"
	[[ "${status}" -eq 0 ]]
	first_size="$(wc -c < "${log}")"

	run "${TIMEOUT_BIN}" -k 2 10 "${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_BIN}"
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
@test "verify_elf_hardening.sh -l ignores a foreign stat earlier on PATH (owner and mode probes)" {
	[[ -n "${TIMEOUT_BIN}" ]] || skip "no timeout(1) on PATH"
	local fake="${BATS_TEST_TMPDIR}/fakebin"
	local log="${BATS_TEST_TMPDIR}/shadowed.log"
	local mode
	mkdir -p "${fake}"
	printf '#!/bin/sh\necho "error: unexpected argument" >&2\nexit 2\n' > "${fake}/stat"
	chmod 0755 "${fake}/stat"
	: > "${log}"
	chmod 0666 "${log}"

	PATH="${fake}:${PATH}" run "${TIMEOUT_BIN}" -k 2 10 \
		"${BASH_BIN}" "${SCRIPT}" -l "${log}" "${GOOD_BIN}"

	[[ "${status}" -eq 0 ]]
	[[ "${output}" != *"not owned by this user"* ]]
	mode="$(command -p stat -c '%a' "${log}" 2> /dev/null \
		|| command -p stat -f '%Lp' "${log}")"
	[[ "${mode}" = "600" ]]
}

@test "verify_elf_hardening.sh's parser defines the five canonical option arms" {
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
# Behaviour of the four ELF checks, driven through a stub readelf.
# ---------------------------------------------------------------------------

# Write a stub `readelf` into ${BATS_TEST_TMPDIR}/stubbin and put it first on
# PATH.  It answers -hW / -lW / -dW for the case named by the CONTENT of the
# file it is given (its last argument); the canned text follows the format of
# GNU readelf 2.42.
_make_readelf_stub() {
	local stub_dir="${BATS_TEST_TMPDIR}/stubbin"
	mkdir -p "${stub_dir}"
	cat > "${stub_dir}/readelf" << 'STUB'
#!/usr/bin/env bash
mode="${1}"
for last in "$@"; do :; done
case_name="$(head -n 1 -- "${last}" 2> /dev/null)"
type_line='  Type:                              DYN (Position-Independent Executable file)'
relro='  GNU_RELRO      0x2d4e50 0x00000000002d5e50 0x00000000002d5e50 0x0091b0 0x0091b0 R   0x1'
stack='  GNU_STACK      0x000000 0x0000000000000000 0x0000000000000000 0x000000 0x000000 RW  0x10'
dyn=' 0x000000000000001e (FLAGS)              BIND_NOW
 0x000000006ffffffb (FLAGS_1)            Flags: NOW PIE'
case "${case_name}" in
	pass) ;;
	flags1) dyn=' 0x000000006ffffffb (FLAGS_1)            Flags: NOW PIE' ;;
	exec) type_line='  Type:                              EXEC (Executable file)' ;;
	norelro) relro='' ;;
	partial) dyn=' 0x000000006ffffffb (FLAGS_1)            Flags: PIE' ;;
	nodyn) dyn='' ;;
	rwe) stack='  GNU_STACK      0x000000 0x0000000000000000 0x0000000000000000 0x000000 0x000000 RWE 0x10' ;;
	re) stack='  GNU_STACK      0x000000 0x0000000000000000 0x0000000000000000 0x000000 0x000000 R E 0x10' ;;
	nostack) stack='' ;;
	notelf)
		printf "readelf: Error: Not an ELF file - it has the wrong magic bytes at the start\n" >&2
		exit 1
		;;
	*) exit 1 ;;
esac
case "${mode}" in
	-hW) printf "ELF Header:\n  Class:                             ELF64\n%s\n" "${type_line}" ;;
	-lW)
		printf "Program Headers:\n  Type           Offset   VirtAddr           PhysAddr           FileSiz  MemSiz   Flg Align\n"
		printf "  LOAD           0x000000 0x0000000000000000 0x0000000000000000 0x0a1b2c 0x0a1b2c R   0x1000\n"
		if [[ -n "${relro}" ]]; then printf "%s\n" "${relro}"; fi
		if [[ -n "${stack}" ]]; then printf "%s\n" "${stack}"; fi
		;;
	-dW)
		if [[ -z "${dyn}" ]]; then
			printf "\nThere is no dynamic section in this file.\n"
		else
			printf "Dynamic section at offset 0x2dcda0 contains 2 entries:\n%s\n" "${dyn}"
		fi
		;;
	*) exit 64 ;;
esac
STUB
	chmod 0755 "${stub_dir}/readelf"
	PATH="${stub_dir}:${PATH}"
	export PATH
}

# Run the script on a file whose content selects the stub's case.
_verify_case() {
	local file="${BATS_TEST_TMPDIR}/${1}.elf"
	printf "%s\n" "${1}" > "${file}"
	run "${BASH_BIN}" "${SCRIPT}" "${file}"
}

@test "a PIE + Full RELRO + NX binary passes all four checks" {
	_verify_case pass
	[[ "${status}" -eq 0 ]]
	[[ "${output}" == *"PIE:        PASS"* ]]
	[[ "${output}" == *"RELRO:      PASS"* ]]
	[[ "${output}" == *"Full RELRO: PASS"* ]]
	[[ "${output}" == *"NX:         PASS (GNU_STACK RW)"* ]]
	[[ "${output}" == *"Result:     PASS"* ]]
}

@test "FLAGS_1 NOW alone counts as Full RELRO" {
	_verify_case flags1
	[[ "${status}" -eq 0 ]]
	[[ "${output}" == *"Full RELRO: PASS"* ]]
}

@test "a non-PIE (EXEC) binary fails the PIE check" {
	_verify_case exec
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"PIE:        FAIL (Type: EXEC"* ]]
}

@test "a binary without GNU_RELRO fails the RELRO check" {
	_verify_case norelro
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"RELRO:      FAIL"* ]]
}

@test "Partial RELRO (no BIND_NOW, FLAGS_1 without NOW) fails" {
	_verify_case partial
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"Full RELRO: FAIL"* ]]
}

@test "a binary without a dynamic section fails Full RELRO" {
	_verify_case nodyn
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"Full RELRO: FAIL"* ]]
}

@test "an executable stack (RWE) fails the NX check" {
	_verify_case rwe
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"NX:         FAIL (executable stack: GNU_STACK RWE)"* ]]
}

@test "an executable stack written with a space (R E) still fails NX" {
	_verify_case re
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"NX:         FAIL (executable stack: GNU_STACK RE)"* ]]
}

@test "a missing GNU_STACK header fails NX instead of passing" {
	_verify_case nostack
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"NX:         FAIL (no GNU_STACK program header)"* ]]
}

@test "a file readelf cannot read fails" {
	_verify_case notelf
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"cannot read it as ELF"* ]]
}

@test "a missing file fails" {
	run "${BASH_BIN}" "${SCRIPT}" "${BATS_TEST_TMPDIR}/does-not-exist"
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"no such file"* ]]
}

@test "a symlink is refused even when its target passes" {
	ln -s "${GOOD_BIN}" "${BATS_TEST_TMPDIR}/link.elf"
	run "${BASH_BIN}" "${SCRIPT}" "${BATS_TEST_TMPDIR}/link.elf"
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"a symlink"* ]]
}

@test "one failing binary among several fails the run and names the count" {
	local bad="${BATS_TEST_TMPDIR}/bad.elf"
	printf "rwe\n" > "${bad}"
	run "${BASH_BIN}" "${SCRIPT}" "${GOOD_BIN}" "${bad}"
	[[ "${status}" -eq 1 ]]
	[[ "${output}" == *"1 of 2 binaries failed"* ]]
}

@test "no BINARY is a usage error (exit 64)" {
	run "${BASH_BIN}" "${SCRIPT}"
	[[ "${status}" -eq 64 ]]
	[[ "${output}" == *"no BINARY given"* ]]
}

@test "a missing readelf exits 2 instead of passing" {
	local empty="${BATS_TEST_TMPDIR}/emptybin"
	mkdir -p "${empty}"
	# Only the tools the boilerplate itself needs, no readelf.
	local tool
	for tool in mktemp dirname git rm uname awk grep head cat tee; do
		if command -v "${tool}" > /dev/null 2>&1; then
			ln -s "$(command -v "${tool}")" "${empty}/${tool}"
		fi
	done
	PATH="${empty}" run "${BASH_BIN}" "${SCRIPT}" "${GOOD_BIN}"
	[[ "${status}" -eq 2 ]]
	[[ "${output}" == *"readelf is not installed"* ]]
}

@test "arguments after -- are taken as binaries, even with a leading dash" {
	local dashed="${BATS_TEST_TMPDIR}/-dashed.elf"
	printf "pass\n" > "${dashed}"
	cd "${BATS_TEST_TMPDIR}" || return 1
	run "${BASH_BIN}" "${SCRIPT}" -- "-dashed.elf"
	[[ "${status}" -eq 0 ]]
}
