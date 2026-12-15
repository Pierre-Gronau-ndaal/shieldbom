# run.sh

Run the Bruno API collection against a running shieldbom-server.

## Overview

Non-interactive runner for test/bruno (skills/bruno, section "Runner"):

- The first argument names the environment file under environments/ (default:
  development).
- The Bruno CLI is pinned to an exact version and runs from a dedicated npm
  cache; both can be overridden through BRUNO_CLI and BRUNO_NPM_CACHE.
- --insecure is passed for the development environment only.
- Every folder under collections/ runs on its own and the exit codes are ORed,
  so one failing folder cannot hide behind a passing one.
- Each folder is capped with timeout/gtimeout (BRUNO_FOLDER_TIMEOUT, default
  3600 s); without either the run continues uncapped and says so.
- Each folder writes its own JUnit and JSON report under BRUNO_RESULTS_DIR, and
  the number of requests the CLI executed must equal the number of .bru files in
  the folder, so a truncated run fails instead of passing.
- Arguments after -- are passed to the Bruno CLI unchanged.

The runner does not start the server: the caller starts it, waits for GET
/health, runs this script and stops the server afterwards.

## Index

- [`count_executed_requests`](#count_executed_requests)
- [`run_folder`](#run_folder)

### `count_executed_requests`

Count the requests a Bruno JSON report says were executed.

#### Arguments

- **$1** (string): Path of the --reporter-json file.

#### Output on stdout

- The number of executed requests; nothing when the file is unreadable.

### `run_folder`

Run one collection folder and check it ran all of its requests.

#### Arguments

- **$1** (string): Folder name under collections/.

#### Exit codes

- **0**: The CLI passed and executed one request per .bru file.
- **1**: The CLI failed, or executed fewer requests than expected.
