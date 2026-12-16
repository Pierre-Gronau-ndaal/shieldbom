# 🧬 Operations & Security Guide logrotate

> 🧭 **A practical field guide for automated log rotation, compression, and
> retention on Linux.**
>
> 🔍 **Observe** → 🧠 **Analyse** → 🎯 **Isolate** → 🔧 **Fix** →\
> 🧪 **Verify** → 📡 **Monitor** → 📝 **Document**
>
> ⚖️ `logrotate` prevents disk exhaustion by system and application logs. Where
> systemd-journald manages **binary kernel and service streams**, logrotate
> handles **flat-file log files** — truncating, compressing, and aging them out
> deterministically based on schedule or size.

## 🗺️ Quick Navigation

| Target / Task                                                       | Section                                                                          |
| ------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| 🚨 Disk is 100% full due to uncompressed/unrotated log files        | [§1 First 60 Seconds](#1--first-60-seconds)                                      |
| 🧠 Need to understand directives, states, and execution lifecycle   | [§2 Mental Model & Execution Flow](#2--mental-model--execution-flow)             |
| 🔧 Complete directive reference and syntax                          | [§3 Directive Language & Configuration](#3--directive-language--configuration)   |
| 🧰 Handling `copytruncate` vs. signal reloading (SIGHUP)            | [§4 Truncation Strategies](#4--truncation-strategies-copytruncate-vs-signal)     |
| 🔒 Managing log file permissions, SELinux, and `su`/`create` safety | [§5 Security, Permissions, SELinux & `su`](#5--security-permissions-selinux--su) |
| 📡 Continuous monitoring and state file locking                     | [§6 Monitoring, State Files & Locking](#6--monitoring-state-files--locking)      |
| 🗺️ Symptom → action table                                           | [§7 Troubleshooting Matrix](#7--troubleshooting-matrix)                          |
| 📋 Closing checklist                                                | [§8 Final Checklist](#8--final-checklist)                                        |
| 🧪 Captured proof for every behavioural claim                       | [§9 Validation Log](#9--validation-log)                                          |
| 📐 What the distro matrix measured, and what it cannot              | [§10 Verification status](#10--verification-status)                              |

## 0. 🎯 Scope and Safety Model

This guide covers **`logrotate`** as deployed across modern Linux distributions
(RHEL, Debian, Ubuntu, AlmaLinux, Fedora, SLES, Arch). 📐 The versions actually
shipped span **3.18.0 to 3.22.0** across the eight images this guide is gated
against ([§10](#10--verification-status)); the oldest is AlmaLinux 9. It focuses
on configuration architecture, security contexts, signal handling, and dry-run
debugging.

### 🚦 Change Safety Levels

| Level                    | Examples                                                      | Typical Risk                                  |
| ------------------------ | ------------------------------------------------------------- | --------------------------------------------- |
| 🟢 **READ-ONLY**         | `logrotate -d /etc/logrotate.conf`, inspecting the state file | Low                                           |
| 🔵 **DIAGNOSTIC**        | Running `logrotate -v` manually in test environments          | Low                                           |
| 🟡 **CONFIG UPDATE**     | Adding or modifying files under `/etc/logrotate.d/`           | Medium                                        |
| 🟠 **FORCE ROTATE**      | Executing `logrotate -f /etc/logrotate.conf` on live systems  | High (bypasses size/age rules; updates state) |
| 🔴 **PERMISSION CHANGE** | Broad changes to `su` directives or file ownership settings   | Very high                                     |

### 🥇 Golden Rules

> 🛑 **1. Always test configurations with `-d` first.** Running
> `logrotate -d /etc/logrotate.conf` simulates rotation without altering files
> or updating status tracking.
>
> 🛑 **2. Never edit the main `/etc/logrotate.conf` for application rules.**
> Place custom rotation configurations in `/etc/logrotate.d/` to maintain
> modularity and survive package updates.
>
> 🛑 **3. Prefer signal reloading over `copytruncate`.** Only use `copytruncate`
> when an application cannot be signaled to reopen its log file. `copytruncate`
> carries an inherent race condition where written data can be lost during the
> copy window, and it renders `create` directives inert.

### 🧪 Validating a Profile — and Why `-d` Cannot Fail Your Build

`logrotate -d` is the native check: it parses the config, simulates a rotation,
touches nothing, and skips `prerotate`/`postrotate` entirely. Use it first, as
Golden Rule 1 says.

🚨 **Its exit status is not a verdict.** Measured on Debian 13,
`logrotate 3.22.0`:

| Config fault                                          | `logrotate -d` exit                                                  |
| ----------------------------------------------------- | -------------------------------------------------------------------- |
| unknown directive (`dailyy`)                          | **0** — only `warning: ... unknown option 'dailyy' -- ignoring line` |
| unbalanced `{` / missing `endscript`                  | **0**                                                                |
| directive missing its argument (`size` with no value) | **0**                                                                |
| config file does not exist                            | 1                                                                    |
| block with no log path before `{`                     | 1                                                                    |
| group- or world-writable config                       | 1                                                                    |

The three faults an author actually makes all exit **0**. A pre-commit hook or
CI step that wraps `logrotate -d` and trusts `$?` goes green on a typo'd
directive that logrotate has silently dropped: the build passes, the rule never
applies, and the log grows until the disk fills. Grep the output instead:

```bash
out="$(logrotate -d /etc/logrotate.d/myapp 2>&1)" || { printf '%s\n' "${out}"; exit 1; }
grep -qE '^(error|warning):' <<< "${out}" && { printf '%s\n' "${out}"; exit 1; }
```

⚠️ **Script blocks are shell, and `-d` never parses them.**
`prerotate`/`postrotate` run **as root** on every rotation, and the dry run
skips them by design — a body with a missing `fi` passes `-d` and then fails at
03:00 from the timer, with the output going only to the journal. Check them as
the shell they are:

```bash
# extract the script bodies, then parse and analyse them
sed -n '/^[[:space:]]*\(pre\|post\)rotate/,/^[[:space:]]*endscript/p' /etc/logrotate.d/myapp \
  | grep -vE '^[[:space:]]*((pre|post)rotate|endscript)[[:space:]]*$' > /tmp/hook.sh
bash -n /tmp/hook.sh            # authoritative: the same binary that will run it
shellcheck -s bash /tmp/hook.sh # what bash -n cannot see: quoting, unchecked commands
```

📝 `bash -n` is the parser and `shellcheck` is the analyser; they are not
interchangeable. `bash -n` rejects what will not run; `shellcheck` flags what
will run and still be wrong.

💡 For a real linter rather than a simulator,
`skills/logrotate/scripts/lr_lint.sh` applies the rule set this guide argues for
(R1–R15, S1–S9) and exits 1 on any ERROR — including the unbalanced brace `-d`
accepts, and both script-block checks above as `R14` and `R15`.

> 🛑 **4. Secure your configuration files.** Configuration files in
> `/etc/logrotate.d/` must be owned by `root` and must **not** be group- or
> world-writable; `logrotate` will reject insecure configuration files outright.

## 1. 🚑 First 60 Seconds

When a log partition runs out of space or logrotate fails to execute:

```bash
# 1️⃣ Perform a dry-run test (verbose + debug) — modifies NO files
sudo logrotate -d /etc/logrotate.d/nginx

# 2️⃣ Inspect the state file for rotation history (location depends on distro)
# RHEL / CentOS / AlmaLinux / Fedora:
grep "nginx" /var/lib/logrotate/logrotate.status
# Debian / Ubuntu:
grep "nginx" /var/lib/logrotate/status
# Arch Linux:
grep "nginx" /var/lib/logrotate.status

# 3️⃣ Verify the timer/cron execution mechanism depending on OS
# systemd timer (RHEL 9+, Arch, Debian 12/13, Ubuntu 22.04+):
systemctl list-timers | grep logrotate
systemctl status logrotate.timer
# Debian/Ubuntu also ship /etc/cron.daily/logrotate, but it exits immediately
# when systemd is running — the timer is the only live trigger there:
head -5 /etc/cron.daily/logrotate
# Was the last timer-driven run skipped or sandboxed? (see §6)
journalctl -u logrotate.service -n 20

# 4️⃣ Force an immediate manual rotation (use with caution in production)
sudo logrotate -f /etc/logrotate.d/nginx

# 5️⃣ Inspect open file descriptors if disk space is not freed after deletion
sudo lsof +L1 /var/log/
# Or check the target log file directly:
sudo lsof /var/log/nginx/access.log | grep '(deleted)'
```

| Finding                                             | Conclusion                                                                                                                        |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Debug output says `log does not need rotating`      | 🎯 The size threshold or interval condition has not been met. Use `-f` to bypass interval checks if emergency rotation is needed. |
| `error: skipping ... insecure permissions`          | 🎯 Parent directory or log file permissions are unsafe. Define an explicit `su` directive (§5).                                   |
| Disk space is freed immediately on rotation         | 🟢 Standard behavior — rotated log files compressed or deleted as expected.                                                       |
| Disk space is **not** freed after deletion/rotation | ⚠️ A process still holds an open file descriptor (`(deleted)` in `lsof`) to the unlinked file. Reload or restart the process.     |

## 2. 🧠 Mental Model & Execution Flow

logrotate is **not a continuous background daemon**. It is a scheduled execution
task triggered periodically by a `systemd.timer` (standard on modern
distributions) or `/etc/cron.daily/logrotate`.

```text
 ┌──────────────────────────────────────────────────────────────────┐
 │ ⏰ Trigger: systemd logrotate.timer OR /etc/cron.daily/logrotate  │
 └──────────────────────────────┬───────────────────────────────────┘
                                ▼
 ┌──────────────────────────────────────────────────────────────────┐
 │ 📖 Read Configuration: /etc/logrotate.conf + /etc/logrotate.d/*  │
 └──────────────────────────────┬───────────────────────────────────┘
                                ▼
 ┌──────────────────────────────────────────────────────────────────┐
 │ 🔍 Check Status: compare target file state with state database   │
 └──────────────────────────────┬───────────────────────────────────┘
                                ▼ Meets threshold (size/age/frequency)?
   NO  ──► 🟢 Skip rotation
   YES ──► 🌀 Perform rotation pipeline:
             1. Execute `firstaction` script (once per block, before rotation)
             2. Execute `prerotate` script (per log file, or once if sharedscripts)
             3. Truncate (`copytruncate`) OR rename (`mv`) the target log file
             4. Create a new log file with target owner/mode (if not using `copytruncate`)
             5. Compress older rotated files (`delaycompress` delays by 1 cycle)
             6. Execute `postrotate` script (e.g. send SIGHUP to the application)
             7. Execute `lastaction` script (once per block, after rotation)
             8. Purge files exceeding `rotate <N>` count or `maxage` age
             9. Update the status tracking database
```

## 3. 🔧 Directive Language & Configuration

Rules located in `/etc/logrotate.d/` inherit global settings from
`/etc/logrotate.conf` unless explicitly overridden.

### Production Example (Comprehensive)

```text
# /etc/logrotate.d/app-server

/var/log/app-server/*.log {
    daily
    rotate 14
    maxage 30
    maxsize 100M
    dateext
    dateformat -%Y%m%d-%s
    missingok
    notifempty
    compress
    delaycompress
    create 0640 appuser appgroup
    su appuser appgroup
    olddir /var/log/app-server/archived
    sharedscripts
    firstaction
        /usr/local/bin/notify-rotation-start.sh || true
    endscript
    postrotate
        /usr/bin/systemctl kill -s HUP app-server.service >/dev/null 2>&1 || true
    endscript
    lastaction
        /usr/local/bin/notify-rotation-end.sh || true
    endscript
}
```

> ⚠️ **IMPORTANT: `size` vs. `minsize` vs. `maxsize` behavior**
>
> - **`size 100M`** — rotates **immediately** as soon as the file reaches 100
>   MB, **regardless of the time interval** (can rotate multiple times per day).
> - **`minsize 10M`** — rotates **only** when the time interval (e.g. `daily`)
>   has elapsed **AND** the file is at least 10 MB.
> - **`maxsize 50M`** — rotates when the file reaches 50 MB, even if the time
>   interval has not yet elapsed — and still rotates on schedule below that
>   size.
>
> 🛑 **`size` is mutually exclusive with the time-interval directives, and the
> last one listed wins.** Writing `daily` followed by `size 100M` silently
> disables `daily` — logrotate says so only in verbose/debug output:
>
> ```text
> note: 'size' overrides previously specified 'daily'
> ```
>
> The example above therefore uses **`maxsize`**, which combines with `daily`
> instead of replacing it. Use `size` only when you deliberately want a purely
> size-driven rotation with no schedule at all.

### Essential Directives Breakdown

| Category                | Directives                                                              | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| ----------------------- | ----------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Interval / Trigger**  | `hourly`, `daily`, `weekly`, `monthly`                                  | Sets time-based rotation frequency. (`hourly` requires moving logrotate to an hourly timer/cron execution.)                                                                                                                                                                                                                                                                                                                                                                        |
| **Size Constraints**    | `size 100M`, `minsize 10M`, `maxsize 50M`                               | Controls size-based triggers. `size` is **mutually exclusive** with the time-interval directives and the last-listed option wins; `minsize`/`maxsize` combine with them.                                                                                                                                                                                                                                                                                                           |
| **Retention & Aging**   | `rotate 14`, `maxage 30`, `minage 3`, `olddir /path`                    | `rotate` keeps N rotated files. `maxage` removes rotated logs older than N days — but **only evaluated during a run in which the log is actually rotated**, so a log that has gone quiet keeps its old archives forever. `minage` refuses to rotate logs younger than N days. `olddir` moves rotated logs to a directory (relative to the log's own directory unless absolute); it must be on the **same physical device** unless `copy`, `copytruncate`, or `renamecopy` is used. |
| **Naming Conventions**  | `dateext`, `dateformat -%Y%m%d-%s`                                      | Appends timestamps instead of sequential numbers (`.1`, `.2`). **Essential when rotating multiple times per day to prevent file overwrites.**                                                                                                                                                                                                                                                                                                                                      |
| **Handling Conditions** | `missingok`, `notifempty`                                               | `missingok` avoids errors if the log file is missing; `notifempty` skips rotation if the file is 0 bytes.                                                                                                                                                                                                                                                                                                                                                                          |
| **Compression**         | `compress`, `delaycompress`, `compresscmd`                              | `delaycompress` postpones compression until the *next* cycle (prevents compressing a file still held open).                                                                                                                                                                                                                                                                                                                                                                        |
| **File Creation**       | `create 0644 user group`, `nocreate`                                    | Creates a fresh, empty log file after moving the old one. **Has no effect when using `copytruncate`.**                                                                                                                                                                                                                                                                                                                                                                             |
| **Security Context**    | `su user group`                                                         | Drops privileges to the target user/group when rotating files in non-root-owned directories.                                                                                                                                                                                                                                                                                                                                                                                       |
| **Compliance & Mail**   | `mail user@domain`, `mailfirst`, `maillast`                             | Mails logs before they are expired/purged by rotation (useful in audit/compliance setups).                                                                                                                                                                                                                                                                                                                                                                                         |
| **Script Blocks**       | `firstaction`, `prerotate`, `postrotate`, `lastaction`, `sharedscripts` | Script execution blocks. `firstaction`/`lastaction` run once per configuration block. `sharedscripts` ensures `prerotate`/`postrotate` run once for the whole matching set instead of per file. **Arguments differ by mode:** without `sharedscripts`, `postrotate` receives `$1` = the log path and `$2` = the final rotated path; with `sharedscripts`, `$1` = the whole glob pattern.                                                                                           |

## 4. 🧰 Truncation Strategies: `copytruncate` vs. Signal

Processes handle file descriptors differently when an open file is moved by
logrotate.

### Strategy A: Signal Reopen (Recommended)

Default behavior moves `app.log` to `app.log-20260826`, creates a new `app.log`,
and issues a signal (usually `SIGHUP`, or a reload via `postrotate`) instructing
the service to reopen its file descriptors.

```text
1. mv app.log -> app.log-20260826
2. touch app.log (apply owner/permissions via 'create')
3. systemctl reload service (reopens active write handle on new app.log)
```

✅ **Pros:** Zero log loss, high performance. ⚠️ **Cons:** Requires application
support for log reopening via `SIGHUP` or a daemon reload command.

### Strategy B: `copytruncate`

If an application cannot reopen its log files without a full service restart,
use `copytruncate`.

```text
1. cp app.log -> app.log-20260826
2. truncate -s 0 app.log
```

✅ **Pros:** Works with any application without restarting or reloading it. ⚠️
**Cons:** A brief race condition between copy and truncation can lose log lines
under high write volume. Renders directives like `create` completely inert (the
original inode is never replaced).

## 5. 🔒 Security, Permissions, SELinux & `su`

Modern logrotate releases reject operations on directories with world-writable
permissions or mismatched owners, to prevent privilege escalation attacks via
symlinks.

### The `su` Directive & Owner Consistency

If log files live in directories owned by non-root users (e.g. `/var/log/nginx/`
owned by `www-data`), explicitly instruct logrotate to drop privileges:

```text
/var/log/custom-app/*.log {
    su customuser customgroup
    daily
    rotate 7
    create 0640 customuser customgroup
}
```

> ⚠️ **CHECK: owner consistency between `su` and `create`**
>
> Ensure `su` and `create` use the same user/group definitions. If you set
> `su customuser customgroup` but accidentally specify `create 0640 root root`,
> the new log file is created as `root:root` — and the application (running as
> `customuser`) will subsequently **fail to write to the new log file**.

### Script Privilege and Robustness

> 🚨 **`su` does not sandbox your scripts.** logrotate drops to the `su` user for
> the file operations, but switches its effective UID **back to root** before
> running any script block. Verbose output makes this explicit:
>
> ```text
> switching euid from 0 to 999 and egid from 0 to 1001 (pid 1654)
> ...
> running first action script
> switching euid from 999 to 0 and egid from 1001 to 0 (pid 1657)
> ```
>
> Anything in `prerotate`, `postrotate`, `firstaction`, or `lastaction`
> therefore runs with **full root privileges**, regardless of `su`. Treat every
> script block as root-equivalent: no writes to paths a service account
> controls, no interpolation of untrusted values, no calling helper scripts out
> of an application-writable directory.

- Keep script blocks minimal, and keep the scripts they call owned by `root` and
  not group- or world-writable.
- Append `|| true` to reload commands inside `postrotate` so a transient command
  failure does not abort the rotation pipeline mid-stream.
- Note the asymmetry in error handling: a failing `prerotate`/`postrotate`
  aborts handling for that log (or, under `sharedscripts`, for the whole set),
  whereas a failing `lastaction` only prints an error — there is nothing left to
  abort.

### SELinux & ACLs

When using custom log directories (e.g. `/srv/logs/`):

- Standard file creation parameters (`create 0644 appuser appgroup`) set DAC
  permissions, but SELinux security contexts must match the application service
  context (`var_log_t`).
- If rotation creates new log files with incorrect contexts, run
  `restorecon -Rv /path/to/logs` or define persistent context rules using
  `semanage fcontext`.

## 6. 📡 Monitoring, State Files & Locking

### State File Tracking & Concurrency

logrotate maintains an internal state file to track rotation timestamps.

- **State locations** (📐 measured — [§10](#10--verification-status)):

  - RHEL / CentOS / AlmaLinux / Fedora: `/var/lib/logrotate/logrotate.status`
  - Debian / Ubuntu: `/var/lib/logrotate/status`
  - **SLES / openSUSE: `/var/lib/misc/logrotate.status`**
  - Arch Linux: `/var/lib/logrotate.status`

  ⚠️ Do not infer the path from the family. Ask the binary, which reports its
  own compiled-in default and cannot be out of date with itself:

  ```bash
  logrotate --version | grep -i 'state file path'
  #   Default state file path:    /var/lib/logrotate/status
  ```

  ⚠️ Note the flag: it is `--version`, not `--help`. `--help` lists the
  `--state` option but never prints the compiled-in default, so grepping
  `--help` for it returns nothing on every distribution — a uniform blank that
  reads like a finding.

- **State file locking:** logrotate acquires a lock on the state file during
  execution. A concurrent execution (e.g. a manual `logrotate` call while the
  systemd timer runs) aborts with exit status `3`:

  ```text
  error: state file /var/lib/logrotate/status is already locked
  logrotate does not support parallel execution on the same set of logfiles.
  ```

- Do **not** use `--skip-state-lock` in production scripts unless resolving an
  explicit lock-file stall. It suppresses exactly the guard above and lets two
  runs rotate the same files simultaneously.

### The systemd Unit Is a Sandbox — "Works With `-f`, Fails From the Timer"

On Debian 13 (and Debian 12 / Ubuntu, which ship the same unit)
`logrotate.service` is not a plain wrapper around the binary. As shipped in
`logrotate 3.22.0-1`:

```ini
[Unit]
RequiresMountsFor=/var/log
ConditionACPower=true

[Service]
Type=oneshot
ExecStart=/usr/sbin/logrotate /etc/logrotate.conf
Nice=19
IOSchedulingClass=best-effort
IOSchedulingPriority=7
ProtectSystem=full
PrivateTmp=true
PrivateDevices=true
MemoryDenyWriteExecute=true
RestrictNamespaces=true
# … plus ProtectKernel*, ProtectClock, ProtectHostname, LockPersonality, RestrictRealtime
```

```ini
[Timer]
OnCalendar=daily
RandomizedDelaySec=1h
Persistent=true
```

Three consequences that do not show up when you test with `sudo logrotate -f`:

- **`ConditionACPower=true`** — on a laptop or a UPS-backed host reporting "on
  battery", the scheduled run is *silently skipped*
  (`systemctl status logrotate.service` shows
  `Condition check resulted in … being skipped`). Manual runs are unaffected.
- **`ProtectSystem=full`** — `/usr`, `/boot`, and `/etc` are read-only for
  logrotate and for every `postrotate` script it spawns. A script that drops a
  flag file under `/etc` or rewrites a config there works manually and fails
  under the timer.
- **`PrivateTmp=true`** — the service sees its own empty `/tmp`. A `postrotate`
  that hands a file to another daemon via `/tmp`, or looks for a PID file there,
  finds nothing.

`RandomizedDelaySec=1h` also means the run lands anywhere within an hour after
midnight; `Persistent=true` catches up a run missed while the host was down.
Debian's `cron.daily/logrotate` still exists but begins with
`if [ -d /run/systemd/system ]; then exit 0; fi` — under systemd it is inert, so
there is exactly one trigger to monitor.

### Continuous Monitoring

Close the operational loop by establishing continuous monitoring metrics:

```bash
# Check systemd execution service and timer status
systemctl list-timers | grep logrotate
journalctl -u logrotate.service --since "24 hours ago"

# Monitor the state file for unrotated files or failed runs
sudo tail -n 20 /var/lib/logrotate/status   # adjust path for your distro

# Identify deleted file handles consuming disk space
sudo lsof +L1 /var/log/
```

## 7. 📊 Troubleshooting Matrix

| Symptom                                                                   | Cause                                                                                                     | Solution                                                                                                                                                                                                                |
| ------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `error: skipping "..." because parent directory has insecure permissions` | Directory is group/world-writable or owned by a non-root user                                             | Add an explicit `su <user> <group>` directive to the rotation block, or correct directory permissions (`chmod go-w`).                                                                                                   |
| Deleted/rotated log files do not free disk space                          | A process still holds a file descriptor open on the unlinked inode                                        | Verify that `postrotate` reloads/signals the service properly (`lsof /path/to/file` shows `(deleted)`). Reopen the descriptor or restart the application.                                                               |
| `postrotate` script fails, halting execution                              | The script returned a non-zero exit code                                                                  | Append `\|\| true` to the command inside the script block so a transient failure does not abort the pipeline.                                                                                                           |
| Rotated files named `.1.gz`, but `.1` is overwritten                      | `dateext` missing while rotating multiple times a day                                                     | Add `dateext` and `dateformat -%Y%m%d-%s` to assign unique names per rotation.                                                                                                                                          |
| `error: bad year in state file`                                           | Corrupted state file (e.g. after system time changes)                                                     | Back up and reset the status file (`sudo mv /var/lib/logrotate/status /var/lib/logrotate/status.bak`).                                                                                                                  |
| `postrotate` executes separately for every single file                    | Missing `sharedscripts` in a wildcard block                                                               | Add `sharedscripts` so the reload command runs only once per matching block.                                                                                                                                            |
| Logs are rotated, but the application stops writing                       | `create` directive missing, or ownership mismatch with `su`                                               | Ensure the `create` directive matches the application user's permissions (§5).                                                                                                                                          |
| Log rotates multiple times a day unexpectedly                             | `size` directive used instead of `minsize`                                                                | Replace `size` with `minsize` to enforce both the time interval AND the file size before rotating.                                                                                                                      |
| `error: destination ... already exists, skipping rotation` (exit 1)       | Two rotations of the same log produced the same `dateext` suffix — `%s` is only unique per **second**     | Nothing was overwritten; logrotate refuses instead. Fine for a manual double-run. If it recurs under a timer, the log is being rotated by two overlapping configs — check for overlapping globs in `/etc/logrotate.d/`. |
| Timer never fires, but `sudo logrotate -f` works                          | `ConditionACPower=true` in `logrotate.service` — host reports "on battery"                                | `systemctl status logrotate.service` shows the skipped condition. Add a drop-in with `ConditionACPower=` (empty) if the host is a laptop or a UPS that misreports.                                                      |
| `postrotate` works manually, fails under the timer                        | Service sandbox: `ProtectSystem=full` (no writes to `/etc`, `/usr`) or `PrivateTmp=true` (private `/tmp`) | Move script state to `/run` or `/var`; never pass data between services via `/tmp`. Compare `journalctl -u logrotate.service` with the manual run.                                                                      |

## 8. 📋 Final Checklist

Before deploying a custom logrotate configuration to production:

- [ ] Configuration syntax tested and validated in dry-run mode
  (`sudo logrotate -d /etc/logrotate.d/your-config`).
- [ ] Confirmed no overlapping file path patterns exist across other files in
  `/etc/logrotate.d/`.
- [ ] Explicit ownership and permissions defined via `create` and verified to
  match the `su` directive.
- [ ] Configuration file permissions verified (owned by `root`, not group- or
  world-writable).
- [ ] Rotation criteria clearly stated (`size` vs. `minsize`/`maxsize`,
  `daily`/`weekly`, `rotate <N>`, `maxage`).
- [ ] Verbose output checked for
  `note: 'size' overrides previously specified '<interval>'` — a silent schedule
  override.
- [ ] Script blocks treated as root-equivalent (they run as root even under
  `su`); any helper script they call is root-owned and not group- or
  world-writable.
- [ ] `dateext` and `dateformat` defined if multiple rotations per day are
  possible via `size`.
- [ ] Appropriate strategy chosen: signal reload vs. `copytruncate` (preferring
  signal reload where possible).
- [ ] If using `postrotate`, the script block includes `|| true` error handling
  and `sharedscripts` (if matching multiple log files).
- [ ] Post-rotation reload verified to actually release open file descriptors
  (confirmed via `lsof`).
- [ ] Correct state file location and active execution mechanism (timer vs.
  cron) confirmed for the target OS.
- [ ] SELinux context policies (`var_log_t`) verified on custom log
  destinations.

## 9. 🧪 Validation Log

Every behavioural claim in this guide was checked against a live binary rather
than documentation alone.

**Environment (§9.1–9.9):** Ubuntu 24.04.4 LTS · `logrotate 3.21.0-2build1` ·
isolated sandbox log tree · explicit `--state` file (the system state file was
never touched). Debian 13 coverage follows in §9.10.

```console
$ logrotate --version
logrotate 3.21.0

    Default mail command:       /usr/bin/mail
    Default compress command:   /bin/gzip
    Default uncompress command: /bin/gunzip
    Default compress extension: .gz
    Default state file path:    /var/lib/logrotate/status
    ACL support:                yes
    SELinux support:            yes
```

### 9.1 `size` silently overrides the interval

```console
$ logrotate -d --state=./status ./app-server
reading config file ./app-server
note: 'size' overrides previously specified 'daily'
```

➡️ Confirms §3: `daily` + `size` is a configuration bug, not a combination.
Fixed in the example by using `maxsize`.

### 9.2 Threshold not met — the benign "does nothing" case

```console
considering log /srv/sbx/log/app-server/app.log
  Now: 2026-09-01 18:17
  Last rotated at 2026-09-01 18:00
  log does not need rotating (log size is below the 'size' threshold)
not running first action script, since no logs will be rotated
```

➡️ Confirms §1: this message means "condition unmet", not "broken". Note that
`firstaction` is skipped entirely when nothing rotates.

### 9.3 `su` against a root-owned directory — the §5 failure mode, reproduced

```console
switching euid from 0 to 999 and egid from 0 to 1001 (pid 1643)
renaming /srv/sbx/log/app-server/access.log to .../archived/access.log-20260901-1788286658
error: failed to rename ...: Permission denied
```

➡️ Confirms §5: `su` drops privileges for the file operations, so the target
*directory* must be writable by that user — not just the log files.

### 9.4 Scripts run as root even under `su`

```console
switching euid from 0 to 999 and egid from 0 to 1001 (pid 1654)
...
running first action script
switching euid from 999 to 0 and egid from 1001 to 0 (pid 1657)
```

➡️ Confirms the §5 warning: script blocks are root-equivalent regardless of
`su`.

### 9.5 Successful cycle — `create`, `dateext`, `olddir`, `sharedscripts`

```console
running first action script
rotating log .../access.log, log->rotateCount is 14
dateext suffix '-20260901-1788286664'
renaming .../access.log to .../archived/access.log-20260901-1788286664
running postrotate script
running last action script
```

```console
$ ls -l archived/ ; ls -l *.log
-rw-r--r-- 1 appuser appgroup 4052632 access.log-20260901-1788286664
-rw-r--r-- 1 appuser appgroup 4052632 app.log-20260901-1788286664
-rw-r--r-- 1 appuser appgroup 4052632 error.log-20260901-1788286664
-rw-r----- 1 appuser appgroup       0 access.log
-rw-r----- 1 appuser appgroup       0 app.log
-rw-r----- 1 appuser appgroup       0 error.log
```

➡️ `create 0640` applied to the new files (`-rw-r-----`), `dateext` suffixes are
unique, `olddir` received the archives, and `postrotate` ran **once** for all
three logs thanks to `sharedscripts`.

### 9.6 `delaycompress` is a one-cycle delay

Cycle 2, with fresh content in the live logs:

```console
compressing log with: /bin/gzip
compressing log with: /bin/gzip
compressing log with: /bin/gzip
renaming .../access.log to .../archived/access.log-20260901-1788286678
```

```console
-rw-r--r-- 1 appuser appgroup 3079810 access.log-20260901-1788286664.gz   ← cycle 1, now compressed
-rw-r----- 1 appuser appgroup 2701756 access.log-20260901-1788286678      ← cycle 2, still plain
```

➡️ Confirms §3: the most recent archive stays uncompressed for one cycle; only
the previous one is gzipped.

### 9.7 `notifempty` blocks a second forced rotation

Running `logrotate -f` twice in a row rotated nothing the second time: the
freshly created logs were 0 bytes. ➡️ `-f` bypasses *size and interval* checks,
but **not** `notifempty`.

### 9.8 State-file lock and exit code

```console
$ flock ./status -c 'sleep 5' &
$ logrotate -f --state=./status ./app-server ; printf 'EXIT=%s\n' "$?"
error: state file ./status is already locked
logrotate does not support parallel execution on the same set of logfiles.
EXIT=3

$ logrotate -f --skip-state-lock --state=./status ./app-server ; printf 'EXIT=%s\n' "$?"
EXIT=0
```

➡️ Confirms §6: exit status `3` on contention, and `--skip-state-lock` disables
precisely that guard.

### 9.9 Checked against the man page, not reproduced in the sandbox

| Claim                                                                                                          | Source                                              |
| -------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| `olddir` requires the same physical device unless `copy`, `copytruncate`, or `renamecopy` is used              | `logrotate.conf(5)`, *olddir*                       |
| `maxage` is only evaluated when the log is actually being rotated                                              | `logrotate.conf(5)`, *maxage*                       |
| `postrotate` argument differs under `sharedscripts` (`$1` = pattern vs. log path)                              | `logrotate.conf(5)`, *postrotate*                   |
| A failing `lastaction` only prints an error; `prerotate`/`postrotate` failures abort the log or the shared set | `logrotate.conf(5)`, *lastaction* / *sharedscripts* |
| `hourly` requires moving logrotate off the daily timer/cron to take effect                                     | `logrotate.conf(5)`, *hourly*                       |

### 9.10 Debian 13.0 and Debian 13 latest (13.6)

**Which binary.** The Debian Package Tracker lists `logrotate 3.22.0-1` for
stable/trixie, accepted July 2024 and never updated since — there is no
trixie-updates or trixie-security entry. Debian 13.0 and 13.6 therefore ship the
*same* package, and one test covers both. The package under test was the Debian
source package `3.22.0-1` (changelog signed off by the Debian maintainer,
`Original-Maintainer: Christian Göttsche`), obtained as the unmodified sync in
the Ubuntu archive because Debian mirrors, `snapshot.debian.org` and container
registries are unreachable from the validation sandbox. It was executed on an
Ubuntu 24.04 kernel/userland, not on a Debian 13 root filesystem — so anything
below is about the logrotate binary and the files it ships, not about the
surrounding OS. Note that Debian 13.0 sits below the 13.5 minimum that the house
Debian baseline accepts for production hosts; it was tested only as the
comparison point.

```console
$ logrotate --version
logrotate 3.22.0

    Default mail command:       /usr/bin/mail
    Default compress command:   /bin/gzip
    Default uncompress command: /bin/gunzip
    Default compress extension: .gz
    Default state file path:    /var/lib/logrotate/status
    ACL support:                yes
    SELinux support:            yes
```

**Result.** The reproducible suite (`validate-logrotate-guide.sh`, shipped
alongside this guide) was run against `3.22.0-1` and, as a regression baseline,
against Ubuntu 24.04's `3.21.0-2build1`:

| Check                                                                                  | 3.22.0-1 (Debian 13.0 / 13.6) | 3.21.0 (Ubuntu 24.04) |
| -------------------------------------------------------------------------------------- | ----------------------------- | --------------------- |
| T1 `size` silently overrides `daily`                                                   | PASS                          | PASS                  |
| T2 `maxsize` coexists with `daily`                                                     | PASS                          | PASS                  |
| T3 below-threshold message, `firstaction` skipped                                      | PASS                          | PASS                  |
| T4 `su` user cannot rotate in a root-owned directory                                   | PASS                          | PASS                  |
| T5 script blocks run as root despite `su`                                              | PASS                          | PASS                  |
| T6 `create 0640` + `dateext` + `olddir` + `sharedscripts` once                         | PASS                          | PASS                  |
| T6b `sharedscripts`: `postrotate $1` = whole glob pattern                              | PASS                          | PASS                  |
| T7 `-f` honours `notifempty`                                                           | PASS                          | PASS                  |
| T7b same-second `dateext` collision → skipped, exit 1                                  | PASS                          | PASS                  |
| T8 `delaycompress` one-cycle delay                                                     | PASS                          | PASS                  |
| T9 lock contention → exit 3; `--skip-state-lock` → 0                                   | PASS                          | PASS                  |
| T10 shipped trigger: `logrotate.timer` (daily, +0–1 h) and self-disabling `cron.daily` | PASS                          | PASS                  |
| T11 compiled-in state path `/var/lib/logrotate/status`                                 | PASS                          | PASS                  |

No behavioural difference between 3.21.0 and 3.22.0 for anything this guide
claims. Three facts came *out* of the Debian package rather than being confirmed
by it, and were added to §1, §6 and §7: the service sandbox (`ConditionACPower`,
`ProtectSystem=full`, `PrivateTmp`), the inert `cron.daily` under systemd, and
the timer's `RandomizedDelaySec=1h`.

**Reproduce on a real Debian 13 host:**

```console
$ sudo ./validate-logrotate-guide.sh
PASS  T1 'size' silently overrides 'daily' (note only in -d/-v)
...
Summary: 13 PASS  0 FAIL  0 SKIP   -> ./lr-validation-<timestamp>/report.md
```

The script uses a private temp tree and a private `--state` file; it never reads
or writes `/etc/logrotate*` or `/var/lib/logrotate*`. Run it once on 13.0 and
once on the current point release to close the gap left by the sandbox.

### 9.11 Not verified here

SELinux context behaviour (§5) was not reproduced — both test hosts were
Debian-family with SELinux inactive. Re-verify `restorecon`/`semanage fcontext`
behaviour on the target platform before relying on §5's SELinux guidance.
Likewise, the §6 service sandbox was read from the unit files, not exercised
end-to-end under a running timer.

📐 **Superseded in part.** This paragraph also said the RHEL state-file path was
unreproduced. It is reproduced now, on three RHEL-family images, by the matrix
in [§10](#10--verification-status) — which also found a **fourth** path that §6
did not list, on SLES. **Arch remains unverified**: there is no Arch row, so
`/var/lib/logrotate.status` is still carried on documentation alone.

## 10. 📐 Verification status

A bare "verified" is worth nothing without its scope, so here is exactly what
the distro matrix measured, what the command lane executed, and what neither can
establish.

This guide was the last of the six in this repository without a claim gate, and
the READMEs said so in five languages. It now has one.

### 📐 Measured — the claim gate

`scripts/test_logrotate_claims.sh` runs **8 rows** and asserts four things per
row against a real container of that distribution:

| Asserted                                  | Why it rots                                                        |
| ----------------------------------------- | ------------------------------------------------------------------ |
| The logrotate version shipped             | "v3.x series" is an adjective; the range is 3.18.0 to 3.22.0       |
| The **compiled-in** default state path    | Read from `logrotate --version`, which cannot disagree with itself |
| Whether `--skip-state-lock` exists        | §6's recipe uses it, and flags have a first release                |
| Whether `/etc/cron.daily/logrotate` ships | The delivery mechanism splits cleanly by family                    |

Row outcomes and every measured value: `references/logrotate-distro-matrix.md`.

**The matrix found a path this guide did not list.** §6 gave three state-file
locations — RHEL-family, Debian/Ubuntu, Arch. SLES 16 uses a fourth,
`/var/lib/misc/logrotate.status`. A reader on SUSE following the old list would
have gone looking for a file that never exists there. §6 now names it, and tells
you to ask the binary rather than infer from the family.

**And it refuted an assumption before that assumption reached the gate.**
`--skip-state-lock` looks like a flag that ought to postdate the oldest build in
the matrix. It does not: it is present on **every** row, including AlmaLinux 9's
3.18.0. Had the expectation been written from reasoning instead of measurement,
the gate would have asserted a false `no` for EL 9 and "discovered" a version
boundary that does not exist.

### 🧪 Executed — the command lane

`scripts/manifests/logrotate.txt` runs this guide's own command lines inside a
container with logrotate installed: the `-d` dry run, the state-file reads,
`--skip-state-lock`, and the lock contention that §6 documents as exit status
`3`.

A clean exit proves a command parses and runs. It does not prove the surrounding
advice is right.

### 🚫 Not established here — and why

- **Whether the host would actually have rotated.** A container has no running
  systemd timer and no cron daemon. Their *presence* is recorded; neither is
  fired, and firing cron by hand proves nothing about 00:00 on a real host.
- **Arch Linux.** There is no Arch row, so `/var/lib/logrotate.status` is still
  carried on documentation alone — the one entry in §6's list that remains
  unmeasured.
- **SELinux context behaviour** ([§5](#5--security-permissions-selinux--su)).
  Unchanged from [§9.11](#911-not-verified-here): a container has no SELinux
  mode of its own. The companion
  [`Operations_&_Security_Guide_SELinux.md`](Operations_&_Security_Guide_SELinux.md)
  states the same limit for the same reason.
- **The service sandbox under a live timer.** Read from the unit files, not
  exercised end to end.

⚠️ Two of this gate's own probes were wrong before they were right, and both
failed in the direction that looks like data. One grepped `--help` for the
compiled-in state path, which `--version` prints — returning an empty string on
**all seven** distros, a uniform blank that reads like "no distro reports one".
The other used `awk`, which the SLES base image does not ship. A measurement
that could be explained by the harness is not yet a measurement of the subject.
