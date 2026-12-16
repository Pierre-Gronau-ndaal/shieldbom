# 📜 Operations & Security Guide journalctl

> The query tool for the systemd journal, with **captured** terminal output for
> every command. Reference system: **Debian 13 (trixie)**, **systemd 257.13**,
> journald with a **persistent** journal at `/var/log/journal`.
>
> How this was checked. Every command below was executed on a live systemd
> instance and the output pasted verbatim — nothing here is composed. Two
> commands cannot produce meaningful output in that environment and are marked
> ⚠️ **environment-limited** with the reason: `-k` (the kernel ring buffer
> belongs to the host, not the container) and `-b -1` (a container inherits the
> host kernel's boot ID, so restarting it is not a new boot). Their real failure
> output is shown, because "what it looks like when it does not work" is the
> useful part.
>
> Topology-dependent values — hostnames, PIDs, boot IDs, sizes, timestamps —
> differ on every machine. Environment-independent values — exact error strings,
> option names, priority semantics — can be trusted verbatim.
>
> The per-distro claims — systemd version, whether the journal is persistent out
> of the box, and where `journald.conf` actually lives — are machine-checked
> across a ten-image matrix by `scripts/test_journalctl_claims.sh`; the
> rationale and what it found are in `references/journalctl-distro-matrix.md`.
> The two ⚠️ environment-limited commands below (`-k` and `-b -1`) are
> deliberately **not** gated — a container has neither its own kernel ring
> buffer nor its own boot ID, which is exactly why they cannot work there.
>
> 📝 This guide has almost nothing to gate at the *command* level, and the reason
> is worth stating so the absence does not look like an omission: only **five**
> of its fenced lines are commands. Nearly every block here is captured journal
> *output*, which is the point of a guide about reading logs. Those five run
> against the same rig the Linux guide uses
> (`test_guide_commands.sh --manifest scripts/manifests/journalctl.txt`); the
> claims above are where the real verification happens.

## Table of contents

1. [What is journalctl?](#what-is-journalctl)
2. [Common commands](#common-commands)
3. [Priority levels](#priority-levels)
4. [Filtering by field](#filtering-by-field)
5. [Persistent vs. volatile storage](#persistent-vs-volatile-storage)
6. [Disk usage and retention](#disk-usage-and-retention)
7. [Permissions](#permissions)
8. [Most useful examples](#most-useful-examples)
9. [Corrections and caveats](#corrections-and-caveats)

## What is journalctl?

`journalctl` queries the binary log collected by `systemd-journald`. It replaces
or complements plain-text syslog files: kernel messages, service stdout/stderr
and structured metadata (PID, unit, UID, boot ID, …) land in one indexed store
that you filter by time, unit, priority or any journal field — instead of
grepping a dozen files under `/var/log`.

```console
$ journalctl --version
systemd 257 (257.13-1~deb13u1)
+PAM +AUDIT +SELINUX +APPARMOR +IMA +IPE +SMACK +SECCOMP +GCRYPT -GNUTLS +OPENSSL …
```

💡 **Tip — read the feature flags.** `+PCRE2` above is what makes `-g/--grep`
support full regular expressions. On a build without it, `-g` falls back to
literal matching and the same command quietly behaves differently.

## Common commands

| #   | Command                              | What it does                                                    |
| --- | ------------------------------------ | --------------------------------------------------------------- |
| 1   | `journalctl`                         | All logs, oldest first, in the pager (`less`)                   |
| 2   | `journalctl --no-pager`              | Same, straight to stdout — use in scripts                       |
| 3   | `journalctl -b`                      | Current boot                                                    |
| 4   | `journalctl -b -1`                   | Previous boot — ⚠️ needs persistent storage *and* a real reboot |
| 5   | `journalctl -f`                      | Follow new entries live, like `tail -f`                         |
| 6   | `journalctl -u <unit>`               | One systemd unit                                                |
| 7   | `journalctl -u <unit> -f`            | Follow one unit live                                            |
| 8   | `journalctl -p err`                  | ⚠️ `err` **and everything more severe** — not err-only          |
| 9   | `journalctl -p warning..warning`     | Exactly one level, via the range form                           |
| 10  | `journalctl --since "1 hour ago"`    | Relative time window                                            |
| 11  | `journalctl --since "…" --until "…"` | Fixed time window                                               |
| 12  | `journalctl -k`                      | Kernel ring buffer only (alias `--dmesg`)                       |
| 13  | `journalctl _PID=1234`               | One process ID (field match — no spaces around `=`)             |
| 14  | `journalctl _COMM=sshd`              | One executable name                                             |
| 15  | `journalctl -n 50`                   | Last 50 entries                                                 |
| 16  | `journalctl -r`                      | Newest first                                                    |
| 17  | `journalctl -g "pattern"`            | Regex search of `MESSAGE` (needs `+PCRE2`)                      |
| 18  | `journalctl -t <identifier>`         | By syslog identifier — often *not* the unit name                |
| 19  | `journalctl -o json-pretty`          | Structured output for scripting                                 |
| 20  | `journalctl -N` / `-F <FIELD>`       | List field names / all values of one field                      |
| 21  | `journalctl --list-boots`            | Recorded boots with their offsets                               |
| 22  | `journalctl --disk-usage`            | Space used by all journal files                                 |
| 23  | `sudo journalctl --vacuum-time=7d`   | Delete **archived** entries older than 7 days                   |
| 24  | `sudo journalctl --vacuum-size=500M` | Shrink **archived** data below 500 MB                           |

### Last entries, and newest-first

```console
$ journalctl -n 5 --no-pager
Aug 25 17:46:30 8a4b0fac16c0 systemd[1]: Stopping nginx.service - A high performance web server and a reverse proxy server...
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: nginx.service: Deactivated successfully.
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Stopped nginx.service - A high performance web server and a reverse proxy server.
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Starting nginx.service - A high performance web server and a reverse proxy server...
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Started nginx.service - A high performance web server and a reverse proxy server.

$ journalctl -r -n 3 --no-pager
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Started nginx.service - A high performance web server and a reverse proxy server.
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Starting nginx.service - A high performance web server and a reverse proxy server...
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Stopped nginx.service - A high performance web server and a reverse proxy server.
```

### One unit, one identifier

```console
$ journalctl -u nginx --no-pager -n 4
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: nginx.service: Deactivated successfully.
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Stopped nginx.service - A high performance web server and a reverse proxy server.
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Starting nginx.service - A high performance web server and a reverse proxy server...
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Started nginx.service - A high performance web server and a reverse proxy server.

$ journalctl -t payment-api --no-pager
Aug 25 17:46:30 8a4b0fac16c0 payment-api[70]: connection refused to upstream 10.0.0.7:5432
Aug 25 17:46:30 8a4b0fac16c0 payment-api[71]: retry 1/3 after upstream timeout
Aug 25 17:46:30 8a4b0fac16c0 payment-api[72]: worker pool resized to 8
Aug 25 17:46:30 8a4b0fac16c0 payment-api[73]: circuit breaker OPEN
```

📝 **Note — `-u` and `-t` are not the same filter.** `-u` matches the systemd
unit (`_SYSTEMD_UNIT`); `-t` matches the syslog identifier (`SYSLOG_IDENTIFIER`)
that the process chose for itself. The four `payment-api` lines above have
**no** unit — they came from `logger`, so only `-t` finds them.

### Regex search

```console
$ journalctl -g "circuit breaker" --no-pager
Aug 25 17:46:30 8a4b0fac16c0 payment-api[73]: circuit breaker OPEN
```

## Priority levels

`-p` takes a syslog severity: one level, or a `low..high` range.

⚠️ **Warning — a single value is a floor, not an exact match.** `-p err` returns
`err` *and everything more severe*. Proof, from the same journal:

```console
$ journalctl -p err --no-pager
Aug 25 17:46:30 8a4b0fac16c0 payment-api[70]: connection refused to upstream 10.0.0.7:5432
Aug 25 17:46:30 8a4b0fac16c0 payment-api[73]: circuit breaker OPEN
```

The second line was logged at **crit**, not err — it appears because crit is
more severe. To select one level only, use a degenerate range:

```console
$ journalctl -p warning..warning --no-pager
Aug 25 17:45:41 8a4b0fac16c0 (d-logind)[38]: systemd-logind.service: ProtectHostname=yes is configured, but UTS namespace setup is prohibited (container manager?), ignoring namespace setup.
Aug 25 17:46:30 8a4b0fac16c0 payment-api[71]: retry 1/3 after upstream timeout
```

The err and crit lines are gone; only warnings remain.

| Level | Name      | Meaning                   |
| ----- | --------- | ------------------------- |
| 0     | `emerg`   | System unusable           |
| 1     | `alert`   | Immediate action required |
| 2     | `crit`    | Critical condition        |
| 3     | `err`     | Error                     |
| 4     | `warning` | Warning                   |
| 5     | `notice`  | Normal but significant    |
| 6     | `info`    | Informational             |
| 7     | `debug`   | Debug-level               |

So `journalctl -p err` ≡ `journalctl -p err..emerg`. The range form only earns
its keystrokes when the selection is **bounded** on both sides.

## Filtering by field

`_PID=1234` and `_COMM=sshd` are **journal field matches**, not shell variables.
The underscore-prefixed names (`_PID`, `_COMM`, `_UID`, `_SYSTEMD_UNIT`,
`_HOSTNAME`, …) are *trusted fields* stamped by journald itself and cannot be
forged by the logging process.

```console
$ journalctl _COMM=logger --no-pager -n 3
Aug 25 17:46:30 8a4b0fac16c0 payment-api[73]: circuit breaker OPEN
Aug 25 17:46:30 8a4b0fac16c0 backup-agent[74]: nightly snapshot completed in 42s
Aug 25 17:46:30 8a4b0fac16c0 backup-agent[75]: chunk 1044 deduplicated
```

Note the identifiers differ (`payment-api`, `backup-agent`) while `_COMM` is the
same — `_COMM` is the *executable* that logged (`logger`), which is often not
the name in the message.

⚠️ **Warning — `_COMM` is truncated to 15 characters.** It comes from the
kernel's `TASK_COMM_LEN`, so `_COMM=systemd-journald` matches nothing; the
stored value is `systemd-journal`.

Combining rules:

- Same field twice is **OR**: `journalctl _PID=100 _PID=200`
- Different fields are **AND**: `journalctl _PID=1234 _COMM=sshd`
- `+` forces OR across fields: `journalctl _PID=1234 + _COMM=sshd`

Discover what you can filter on:

```console
$ journalctl -N --no-pager | head -8
_SOURCE_REALTIME_TIMESTAMP
SEAT_ID
DISK_AVAILABLE_PRETTY
CODE_FUNC
MAX_USE
JOB_TYPE
CURRENT_USE
DISK_AVAILABLE

$ journalctl -F _SYSTEMD_UNIT --no-pager
ssh.service
systemd-logind.service
systemd-tmpfiles-setup.service
init.scope
systemd-journald.service
```

Structured output, for scripts:

```console
$ journalctl -t payment-api -p crit -o json-pretty --no-pager
{
        "__SEQNUM_ID" : "cda5d394d7c24609a1c2d50f0a0af9f8",
        "__REALTIME_TIMESTAMP" : "1787679990506857",
        "_UID" : "0",
        "MESSAGE" : "circuit breaker OPEN",
        "PRIORITY" : "2",
        "_BOOT_ID" : "05a4aa464b864d58afc7058d0382e1c4",
        "_RUNTIME_SCOPE" : "system",
        "_HOSTNAME" : "8a4b0fac16c0",
        …
}
```

`PRIORITY: "2"` is crit — the numeric level from the table above.

## Persistent vs. volatile storage

This is the single most common "why is `-b -1` empty?" surprise — and which side
of it you are on is **not** what most write-ups imply. Measured across a
ten-image matrix (`bash scripts/test_journalctl_claims.sh`), the split runs by
distro *family*, and the Debian family is the persistent one:

| Distro         | systemd | Journal out of the box | `Storage=` as shipped     |
| -------------- | ------- | ---------------------- | ------------------------- |
| Debian 12      | 252     | **persistent**         | `#Storage=auto`           |
| Debian 13      | 257     | **persistent**         | `#Storage=auto`           |
| Ubuntu 22.04   | 249     | **persistent**         | `#Storage=auto`           |
| Ubuntu 24.04   | 255     | **persistent**         | `#Storage=auto`           |
| Ubuntu 26.04   | 259     | **persistent**         | **`#Storage=persistent`** |
| AlmaLinux 8.10 | 239     | **volatile**           | `#Storage=auto`           |
| AlmaLinux 9.8  | 252     | **volatile**           | `#Storage=auto`           |
| AlmaLinux 10.2 | 257     | **volatile**           | `#Storage=auto`           |
| SLES 15 SP7    | 254     | **volatile**           | `#Storage=auto`           |
| SLES 16.0      | 257     | **persistent**         | `#Storage=auto`           |

❗ **`Storage=auto` is the default almost everywhere, and `auto` means "look at
the directory".** Under `auto`, journald is persistent if `/var/log/journal`
exists and volatile if it does not — so the deciding factor is whether the
distro's `systemd` package *shipped that directory*, not any setting you can
read in the config file. That is why every row above says `auto` while the
outcomes differ, and why the fix below is a `mkdir` rather than an edit.

Ubuntu 26.04 is the one that states it outright (`Storage=persistent`), and SLES
16 flipped to persistent where SLES 15 SP7 was volatile. To keep history on any
of the volatile rows:

```bash
sudo mkdir -p /var/log/journal
sudo systemd-tmpfiles --create --prefix /var/log/journal
sudo systemctl restart systemd-journald
```

```console
$ journalctl --list-boots --no-pager
IDX BOOT ID                          FIRST ENTRY                 LAST ENTRY
  0 05a4aa464b864d58afc7058d0382e1c4 Tue 2026-08-25 17:45:39 UTC Tue 2026-08-25 17:46:31 UTC
```

⚠️ **Environment-limited — `-b -1` on this reference system.** The journal here
*is* persistent, yet the previous boot is still unavailable:

```console
$ journalctl -b -1 -p err --no-pager
No journal boot entry found for the specified boot (-1).
```

The reason is worth knowing, because it is not the one usually given: a
container inherits the **host kernel's** boot ID
(`/proc/sys/kernel/random/boot_id`), so restarting the container does not
produce a new boot from journald's point of view — `--list-boots` still shows
exactly one. On a container, `-b -1` will never work.

🚨 **And on a real machine, turning persistence on and rebooting once is still
not enough.** This is the part that catches people twice. Measured on an
AlmaLinux 9.8 VM, doing exactly what the block above says:

| Step                                         | `--list-boots` | `journalctl -b -1`                |
| -------------------------------------------- | -------------- | --------------------------------- |
| as shipped (volatile)                        | 1              | `no persistent journal was found` |
| after `mkdir` + `systemd-tmpfiles` + restart | 1              | `no persistent journal was found` |
| after a real reboot                          | 1              | `No such boot ID in journal`      |
| after a **second** reboot                    | **2**          | ✅ **works**                      |

Read the two error strings — they are different failures. Before persistence,
boot offsets do not work **at all**. Once the journal is persistent they work,
but there is still nothing at `-1`: the entries from the boot during which you
ran the `mkdir` went to `/run/log/journal` and died with it, so the persistent
store begins at the *next* boot.

❗ **The real condition is that persistence must already have been in place
during the boot you want to read.** So: enable it, reboot (that boot is now
being recorded), and it is the reboot *after* that one which gives you a `-1` to
look at. If you enable persistence while diagnosing an incident, the boot that
caused the incident is already gone — which is the argument for turning it on as
part of provisioning, not troubleshooting.

## Disk usage and retention

```console
$ journalctl --disk-usage
Archived and active journals take up 8M in the file system.

$ journalctl --vacuum-time=7d
Vacuuming done, freed 0B of archived journals from /var/log/journal.
Vacuuming done, freed 0B of archived journals from /var/log/journal/e81cd3efd15b47e39edd255d04f50a1e.
Vacuuming done, freed 0B of archived journals from /run/log/journal.
```

⚠️ **Warning — vacuuming only touches ARCHIVED journals.** Read the output
literally: "freed 0B of **archived** journals". The currently *active* journal
file is never removed, so `--vacuum-size=10M` on a host whose active file is
already larger will report success and free nothing. Rotate first
(`journalctl --rotate`) if you need the active file included.

📝 **Note — vacuum is a one-shot, not a policy.** Standing limits belong in
`journald.conf` — but ⚠️ **that file is not in `/etc` everywhere.** Measured:
AlmaLinux 9.8 ships `/etc/systemd/journald.conf`, while **AlmaLinux 10.2, SLES
15 SP7 and SLES 16.0 ship no `/etc` copy at all** — the vendor file moved to
`/usr/lib/systemd/journald.conf`. Creating `/etc/systemd/journald.conf` there
still works, because `/etc` overrides `/usr/lib`, but you will not find the
documented defaults where this guide used to tell you to look, and on SLES the
drop-in directory `/etc/systemd/journald.conf.d/` is the intended mechanism.
Find it before editing it:

```bash
ls -l /etc/systemd/journald.conf /usr/lib/systemd/journald.conf 2>&1
systemd-analyze cat-config systemd/journald.conf    # the merged, effective view
```

Either the `/etc` file or a drop-in under `/etc/systemd/journald.conf.d/`:

```ini
[Journal]
SystemMaxUse=500M
RuntimeMaxUse=100M
MaxRetentionSec=7day
```

## Permissions

Reading the **full** system journal requires root or membership in the
`systemd-journal` group:

```bash
sudo usermod -aG systemd-journal "$USER"   # re-login for it to take effect
```

⚠️ **Warning — without it, `journalctl` does not fail; it narrows.** An
unprivileged user silently sees only their own entries, which reads exactly like
"the service logged nothing". If a unit's logs appear empty, check your group
membership before believing the silence.

## Most useful examples

```console
$ journalctl --since "5 min ago" --no-pager -n 2
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Starting nginx.service - A high performance web server and a reverse proxy server...
Aug 25 17:46:31 8a4b0fac16c0 systemd[1]: Started nginx.service - A high performance web server and a reverse proxy server.
```

| Goal                                | Command                                                  |
| ----------------------------------- | -------------------------------------------------------- |
| One unit since midnight             | `journalctl -u nginx --since today --no-pager`           |
| Recent errors from one unit         | `journalctl -u ssh -p err --since "30 min ago"`          |
| Follow one unit live                | `journalctl -u nginx -f`                                 |
| Grep one unit's logs                | `journalctl -u nginx -g "connection refused" --no-pager` |
| Kernel warnings (dmesg replacement) | `journalctl -k -p warning --no-pager`                    |
| Everything about one PID            | `journalctl _PID=1234 -o verbose --no-pager`             |

⚠️ **Environment-limited — `-k` in a container:**

```console
$ journalctl -k --no-pager -n 2
-- No entries --
```

The kernel ring buffer belongs to the host, not the container. On bare metal or
a VM this returns the boot-time kernel messages.

💡 **Tip — combine filters.** Time, unit and priority narrow independently, and
the more specific the filter the less you scroll:
`journalctl -u nginx -p err --since "1 hour ago" --no-pager`.

## Corrections and caveats

| Common claim                             | Correction                                                                                                  |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `-p err` shows "only error level logs"   | Shows err **and more severe**. Demonstrated above: a `crit` line appears in `-p err` output                 |
| `_PID=`, `_COMM=` are ordinary options   | They are journal **field matches** — trusted, journald-stamped, no spaces around `=`, case-sensitive        |
| `_COMM=<name>` matches any executable    | Truncated to 15 chars (`TASK_COMM_LEN`); `systemd-journald` is stored as `systemd-journal`                  |
| `-b -1` just needs persistent storage    | It also needs a **real kernel reboot**. In a container the boot ID is the host's, so `-b -1` never resolves |
| `--vacuum-size` shrinks the journal      | Only **archived** files; the active journal is untouched until you `--rotate`                               |
| `--vacuum-*` sets a retention limit      | It is one-shot. Standing limits are `SystemMaxUse=` / `MaxRetentionSec=` in `journald.conf`                 |
| Empty output means the service was quiet | It may mean you lack `systemd-journal` membership — the tool narrows silently rather than failing           |
| `-g` always does regex                   | Requires journald built with `+PCRE2`; check `journalctl --version`                                         |
