# create_release_on_gitlab.sh

Tag `v<version>`, push it to GitLab and create or update the GitLab release with
every asset.

## Overview

Publishes one bomscan release on GitLab (project `GLAB_REPO`, default
`vPierre/ndaal_public_bomscan`). The version is `[workspace.package]   version`
of the root Cargo.toml; the tag is `v<version>`.

Preconditions; a real run refuses when any fails, a dry-run reports them all and
exits 0:

1. All six binaries `bomscan-<version>-<triple>[.exe]`, their five sidecars each
   and `bomscan-<version>-SHA256SUMS.txt` are in the release directory, and
   `verify_release_artifacts.sh` passes on them.
2. The current branch is `GITLAB_RELEASE_BRANCH` (default `master`) and the work
   tree is clean.
3. `release/SHA256SUMS` as committed at HEAD lists every binary with its current
   SHA-256 (commit the file the sidecars stage wrote first).
4. The tag `v<version>` does not exist, or points at HEAD.
5. The git remote `GITLAB_REMOTE` (default `gitlab`; `origin` is the GitHub
   mirror) exists, and glab is installed.

Then, all steps idempotent:

1. Create the annotated tag `v<version>` on HEAD if it is missing.
2. Push the branch and the tag to `GITLAB_REMOTE`.
3. Create the GitLab release with the notes of the `## [<version>]` section of
   CHANGELOG.md (or a one-line fallback), unless it exists.
4. Upload every asset on its own: the six binaries, their 30 sidecars and the
   per-version SHA256SUMS.txt. An asset that is already attached counts as
   uploaded, so an interrupted run is finished by re-running.

The binaries are not committed (release/.gitignore); they travel as release
assets. Only the cumulative release/SHA256SUMS is tracked.

Options:

- `-h`, `--help`, `-V`, `--version`, `-v`, `--verbose`, `-q`, `--quiet`,
  `-l FILE`, `--log FILE`, `--no-emoji`: the canonical ndaal options.
- `--dry-run`: check the preconditions and print the plan; no tag, no push, no
  GitLab call.
- `--dir DIR`: the release directory (default: `release/`).

Environment: `GLAB_REPO`, `GITLAB_REMOTE`, `GITLAB_RELEASE_BRANCH` (see above).

Exit status:

- 0: released (or dry-run finished).
- 1: a precondition failed, or the tag, a push or an upload failed.
- 2: git or glab is missing, or a `-l`/`--log` path guard failed.
- 64: usage error.

Example:

```bash
bash release/create_release_on_gitlab.sh --dry-run
GITLAB_REMOTE=gitlab bash release/create_release_on_gitlab.sh
```

## Index

- [`workspace_version`](#workspace_version)
- [`asset_name`](#asset_name)
- [`join_words`](#join_words)
- [`sha256_of`](#sha256_of)
- [`listed_sha256`](#listed_sha256)
- [`problem`](#problem)
- [`write_release_notes`](#write_release_notes)
- [`upload_asset`](#upload_asset)
- [`check_preconditions`](#check_preconditions)

### `workspace_version`

Print the release version: `version` of `[workspace.package]`.

#### Arguments

- **$1** (string): Path to the root Cargo.toml.

#### Output on stdout

- The version, or nothing when the key is absent.

### `asset_name`

Print the release asset name of one triple.

#### Arguments

- **$1** (string): The release version.
- **$2** (string): The target triple.

#### Output on stdout

- `bomscan-<version>-<triple>`, plus `.exe` on Windows.

### `join_words`

Print the arguments separated by single spaces (IFS is not a space here).

#### Arguments

- **...** (string): The words.

#### Output on stdout

- The joined words, without a newline.

### `sha256_of`

Print the SHA-256 of a file, hex only.

#### Arguments

- **$1** (string): Path to the file.

#### Output on stdout

- 64 lower-case hex characters.

### `listed_sha256`

Print the SHA-256 listed for an exact asset name.

#### Arguments

- **$1** (string): Path to a SHA256SUMS file.
- **$2** (string): The asset name.

#### Output on stdout

- The listed hex digest, or nothing. A `*name` (binary mode) entry counts as
  `name`.

### `problem`

Record a failed precondition.

#### Arguments

- **$1** (string): What failed.

### `write_release_notes`

Write the release notes: the CHANGELOG.md section of the version.

#### Arguments

- **$1** (string): The version.
- **$2** (string): The notes file to write.

#### Exit codes

- **0**: The CHANGELOG section was found.
- **1**: It was not; the file holds a one-line fallback.

### `upload_asset`

Upload one asset to the GitLab release; an asset already attached counts as
uploaded.

#### Arguments

- **$1** (string): The tag.
- **$2** (string): Path to the asset.

#### Exit codes

- **0**: Uploaded or already attached.
- **1**: The upload failed.

### `check_preconditions`

Check every precondition of a release and collect the assets.

#### Arguments

- **$1** (string): The version.
- **$2** (string): The tag.

#### Variables set

- **ASSETS** (The): files to upload.
