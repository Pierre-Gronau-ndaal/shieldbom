# verify_elf_hardening.sh

Fail-closed check that Linux ELF executables carry PIE, Full RELRO and NX.

## Overview

Reads each given executable with readelf and reports four checks
(skills/rust-hardening-elf, sections 5, 12 and 16):

- PIE: the ELF type is DYN, not EXEC.
- RELRO: a GNU_RELRO program header is present.
- Full RELRO: the dynamic section asks for immediate binding (BIND_NOW, or
  FLAGS_1 with NOW).
- NX: a GNU_STACK program header is present and has no E flag.

The flags in .cargo/config.toml are configuration; the binary is the evidence. A
missing file, a symlink, a file readelf cannot read and a missing GNU_STACK
header all count as failures, never as a pass. checksec is not used: readelf on
the exact artifact is the baseline.

## Index

- [`report_line`](#report_line)
- [`verify_binary`](#verify_binary)

### `report_line`

Print one line of the hardening report.

#### Arguments

- **$1** (string): Check name (PIE, RELRO, Full RELRO, NX, Result).
- **$2** (string): Verdict and detail.

#### Output on stdout

- The aligned report line.

### `verify_binary`

Check one ELF executable for PIE, RELRO, Full RELRO and NX.

#### Arguments

- **$1** (string): Path to the ELF executable.

#### Exit codes

- **0**: All four checks pass.
- **1**: A check failed, or the file is missing, a symlink or not ELF.

#### Output on stdout

- The hardening report for the file.
