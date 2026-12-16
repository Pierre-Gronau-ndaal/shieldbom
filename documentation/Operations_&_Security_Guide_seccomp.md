# 🧬 Operations & Security Guide seccomp

> 🧭 **A practical field guide for seccomp-BPF syscall filtering on Linux.**
>
> 🔍 **Observe** → 🧠 **Analyse** → 🎯 **Isolate** → 🔧 **Fix** →\
> 🧪 **Verify** → 📡 **Monitor** → 📝 **Document**
>
> ⚖️ seccomp is the last line between a compromised process and the kernel. The
> safest filter is an allow-list developed under `SCMP_ACT_LOG` — and the
> deadliest bug is a profile that answers a *new* syscall with the *wrong*
> errno.
>
> 🤝 Companion to
> [`Operations_&_Security_Guide_ssh.md`](Operations_&_Security_Guide_ssh.md)
> (OpenSSH's own seccomp sandbox) and
> [`Operations_&_Security_Guide_SELinux.md`](Operations_&_Security_Guide_SELinux.md).
> Where SELinux mediates **what a process may touch**, seccomp mediates **which
> kernel calls it may make at all** — the layers stack, they do not compete.

## 🧭 How to read this guide

| If you…                                                      | Go to                                                          |
| ------------------------------------------------------------ | -------------------------------------------------------------- |
| 🚨 A process dies with SIGSYS / weird `EPERM` in a container | [§3 First 60 seconds](#3--first-60-seconds)                    |
| 🔎 Have an `audit: type=SECCOMP` record to decode            | [§17 Reading seccomp events](#17--reading-seccomp-events)      |
| 🐳 Docker/Podman profile questions                           | [§10 Container runtimes](#10--container-runtimes-dockerpodman) |
| 🛞 Kubernetes `seccompProfile`                               | [§11 Kubernetes](#11--kubernetes)                              |
| 🧩 Harden a systemd service                                  | [§12 systemd units](#12--systemd-units)                        |
| 🧾 Write a filter in code                                    | [§5 libseccomp](#5--writing-filters-with-libseccomp)           |
| 🧨 App broke after a glibc/runtime update                    | [§15 ENOSYS rule](#15--the-enosys-rule-and-syscall-evolution)  |
| 🗺️ Symptom → action table                                    | [§19 Troubleshooting matrix](#19--troubleshooting-matrix)      |
| 📋 Closing checklist                                         | [§23 Final checklist](#23--final-checklist)                    |
| 🧪 What in here was actually measured                        | [§24 Verification status](#24--verification-status)            |

## 🎨 Emoji legend

Same conventions as the companion guides.

| Icon | Meaning                                                              |
| ---- | -------------------------------------------------------------------- |
| 🧠   | Concept / mental model                                               |
| 🔍   | Observation, read-only diagnosis                                     |
| 🧪   | Test / verification step                                             |
| ✅   | Recommended practice                                                 |
| ❌   | Anti-pattern — do not do this                                        |
| ⚠️   | Caution: easy to get wrong                                           |
| 🛑   | Danger: kills processes or breaks fleets                             |
| 🔛   | Action / policy switch                                               |
| 🧰   | Tooling                                                              |
| 📝   | Documentation duty                                                   |
| 🆕   | Kernel-version-dependent behaviour                                   |
| 🐳   | Container runtimes                                                   |
| 🛞   | Kubernetes                                                           |
| 🧩   | systemd                                                              |
| 📐   | Measured on this repo's matrix — see [§24](#24--verification-status) |

## 0. 🎯 Scope and safety model

This guide covers **seccomp-BPF** (mode 2 filters) as deployed on modern Linux:
hand-written filters via **libseccomp**, and the places where seccomp reaches
production without you writing a line — 🐳 container runtimes, 🛞 Kubernetes, 🧩
systemd, and hardened applications (OpenSSH, browsers, Flatpak/bubblewrap). Raw
BPF assembly is shown once for understanding; day-to-day work belongs in
libseccomp and declarative profiles.

**Out of scope:** classic strict mode beyond a mention
([§1](#1--what-seccomp-actually-is)), eBPF/LSM-BPF programs (a different
facility), and kernel development of seccomp itself.

### 🧬 Kernel and ecosystem versions that matter 🆕

| Milestone                                            | Since       |
| ---------------------------------------------------- | ----------- |
| Filter mode (`SECCOMP_MODE_FILTER`, prctl)           | Linux 3.5   |
| `seccomp()` syscall proper                           | 3.17        |
| `SECCOMP_RET_KILL_PROCESS` and `SECCOMP_RET_LOG`     | 4.14        |
| User-space notification (`SECCOMP_RET_USER_NOTIF`)   | 5.0         |
| `SECCOMP_IOCTL_NOTIF_ADDFD` (supervisor injects FDs) | 5.9         |
| `Seccomp_filters:` count in `/proc/PID/status`       | 5.9         |
| systemd `SystemCallLog=`                             | v247        |
| Kubernetes `seccompProfile` GA / `SeccompDefault` GA | 1.19 / 1.27 |

📐 Per-distro libseccomp and systemd versions are measured, not quoted — see
[§24](#24--verification-status) and `references/seccomp-distro-matrix.md`.

### 🚦 Change safety levels

| Level                        | Examples                                                                     | Typical risk |
| ---------------------------- | ---------------------------------------------------------------------------- | ------------ |
| 🟢 **READ-ONLY**             | `/proc/PID/status`, `ausearch -m SECCOMP`, reading profiles                  | Low          |
| 🔵 **DIAGNOSTIC**            | `SCMP_ACT_LOG` filters, `strace`, one container with `seccomp=unconfined`    | Low–medium   |
| 🟡 **RUNTIME CHANGE**        | Custom profile on one container / one unit                                   | Medium       |
| 🟠 **POLICY CHANGE**         | Editing fleet-default profiles, `SystemCallFilter=` on services              | High         |
| 🔴 **INIT/AUTH-PATH CHANGE** | Filters on PID 1 children, login/auth daemons, kubelet defaults              | Very high    |
| ⛔ **DESTRUCTIVE**           | `seccomp=unconfined` as fleet default, deny-lists on `execve`-critical calls | Critical     |

### 🥇 Golden rules

> 🛑 **1. Allow-list, developed from observation — never a deny-list from
> imagination.** A deny-list is obsolete the day the kernel adds a syscall; an
> allow-list fails closed.
>
> 🛑 **2. Unknown syscalls get `ENOSYS`, not `EPERM`.** Libraries probe for new
> syscalls and fall back gracefully on `ENOSYS`; `EPERM` convinces them the call
> exists and is forbidden — that is the bug that broke fleets when glibc
> 2.33/2.34 arrived ([§15](#15--the-enosys-rule-and-syscall-evolution)).
>
> 🛑 **3. A filter is irrevocable for the life of the process.** There is no
> unload, and children inherit it. Test under `SCMP_ACT_LOG` first — the kill
> you configure is the kill you get.

For 🟠/🔴 changes: baseline → observe the real workload (`strace -c`,
`SCMP_ACT_LOG`) → one logical change → verify positive **and** negative → 📡
monitor a full workload cycle → 📝 document, with the profile in version control.

## Part I — 🧠 Mental model

### 1. 🧩 What seccomp actually is

seccomp attaches a **BPF program to a process** that runs on **every syscall
entry**, deciding the syscall's fate from its number, its raw arguments and the
architecture — before any kernel code for the call executes.

```text
   🧑 process (filter installed, inherited by all children — forever)
        │  syscall: mkdir("/tmp/x", 0755)
        ▼
 ┌──────────────────────────────────────────────────────┐
 │ 🧬 seccomp-BPF filter(s) — newest first, most        │
 │    restrictive result of ALL filters wins            │
 │    input: arch, syscall nr, args as raw u64 values   │
 └───────────────┬──────────────────────────────────────┘
                 ▼  verdict (action)
   ALLOW ──► ✅ syscall runs
   LOG ────► ✅ syscall runs + audit record          (dev mode)
   ERRNO ──► ❌ syscall never runs; returns errno    (EPERM/ENOSYS…)
   TRAP ───► ❌ SIGSYS to the thread (si_code=SYS_SECCOMP)
   KILL_THREAD / KILL_PROCESS ─► ☠️ immediate kill, coredump
   USER_NOTIF ─► ❓ ask a supervisor process (§8)
   TRACE ──► 🔬 hand to ptrace tracer
```

🧠 **Consequences to internalise:**

- **Two modes exist.** Mode 1 "strict" (only `read`/`write`/`_exit`/ `sigreturn`
  survive) is a museum piece; everything below is mode 2 **filter**.
- **Filters see values, not memory.** A filter gets syscall number + six raw
  arguments; it **cannot dereference pointers** — so no filtering by path, by
  string, by struct contents. That is deliberate (TOCTOU: memory could change
  between check and use) and it is why path policy belongs to AppArmor/SELinux,
  not seccomp ([§7](#7--argument-filtering-and-its-limits)).
- **Installation is one-way and inherited.** No removal, no loosening;
  `fork`/`execve` children keep it. Stacking another filter can only tighten.
- **Unprivileged installation requires `no_new_privs`.** Without
  `CAP_SYS_ADMIN`, you must first `prctl(PR_SET_NO_NEW_PRIVS, 1)` — which also
  permanently disables setuid escalation for the process tree.
  `SECCOMP_FILTER_FLAG_TSYNC` extends the filter to all existing threads.
- **The architecture field is part of the decision** — a filter that checks
  syscall numbers without checking `arch` first can be bypassed via compat/x32
  syscalls with different numbering ([§6](#6--architectures-and-numbering)).

### 2. 📏 Establish the baseline

```bash
# 🔍 Is THIS process filtered? (0=none, 1=strict, 2=filter)
grep -E 'Seccomp|NoNewPrivs' /proc/self/status
grep -E 'Seccomp' "/proc/$(pgrep -of myservice)/status"
#   Seccomp:          2
#   Seccomp_filters:  1        ← count of stacked filters (kernel ≥ 5.9)

# 🔍 Fleet-relevant question: what is ALREADY filtered on this host?
for p in /proc/[0-9]*/status; do
  s=$(awk '/^Seccomp:/{print $2}' "$p" 2>/dev/null)
  [ "$s" = "2" ] && awk '/^Name:/{n=$2} END{print n}' "$p"
done 2>/dev/null | sort | uniq -c | sort -rn | head

# 🔛 Which actions does the kernel log?
cat /proc/sys/kernel/seccomp/actions_logged        # e.g. kill_process kill_thread trap errno user_notif log
cat /proc/sys/kernel/seccomp/actions_avail         # what this kernel supports

# 🐳 Container context: which profile is a container running?
docker inspect CTR --format '{{ .HostConfig.SecurityOpt }}' 2>/dev/null
podman inspect CTR --format '{{ .HostConfig.SecurityOpt }}' 2>/dev/null
# empty/[] = the runtime default profile, NOT "no seccomp"
```

📝 **Record before any change:** the profile file (in version control!), which
processes carry filters (`Seccomp: 2`), the `actions_logged` setting, kernel and
libseccomp/runtime versions — and the syscall inventory of the real workload:

```bash
# 🧪 The observation that every allow-list starts from
strace -f -c -o /tmp/syscalls.txt ./myservice --selftest     # counts per syscall
awk 'NR>2 {print $NF}' /tmp/syscalls.txt | sort -u            # the raw candidate list
```

⚠️ One `--selftest` run is a **floor, not a profile**: error paths, log
rotation, `mallopt` thresholds crossing into `mmap`, DNS failovers and month-end
jobs all add syscalls. Observe the real workload, long enough
([§14](#14--profile-development-workflow)).

## Part II — 🚨 Triage

### 3. 🚑 First 60 seconds

Something fails oddly — in a container, under a hardened unit, after an image or
glibc update. Prove or eliminate seccomp fast:

```bash
# 1️⃣ Is the victim even filtered?
grep Seccomp /proc/PID/status               # Seccomp: 0 → it's not seccomp, stop here

# 2️⃣ Did the kernel log a seccomp event at the failure time?
sudo ausearch -m SECCOMP -ts recent 2>/dev/null
sudo journalctl -k --since "10 minutes ago" | grep -iE 'audit.*type=1326|SECCOMP'
sudo dmesg | grep -i seccomp | tail -10

# 3️⃣ Did it die of SIGSYS? (the seccomp signature signal)
journalctl --since "10 min ago" | grep -iE 'SIGSYS|signal=31'
coredumpctl list --since "10 min ago" 2>/dev/null | tail -5
coredumpctl info PID 2>/dev/null | grep -iE 'signal|si_code'   # si_code=SYS_SECCOMP

# 4️⃣ 🐳 The container differential test — DIAGNOSTIC ONLY, never the fix:
docker run --security-opt seccomp=unconfined --rm myimage mycmd
#   works?        → the profile is the cause; find the syscall (step 5), extend the profile
#   still broken? → seccomp is innocent (check AppArmor/SELinux/caps next)

# 5️⃣ Name the blocked syscall
strace -f -e trace=all -Z ./mycmd 2>&1 | tail -20      # -Z = show failing calls
strace -f ./mycmd 2>&1 | grep -E 'EPERM|ENOSYS' | tail -10
```

| Finding                                                     | Conclusion                                                                                                     |
| ----------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `Seccomp: 0`                                                | 🟢 Not seccomp — look at capabilities, AppArmor/SELinux, DAC                                                   |
| `type=SECCOMP` audit record                                 | 🎯 Cause found — record names `syscall=` and `comm=` ([§17](#17--reading-seccomp-events))                      |
| Died with SIGSYS                                            | 🎯 A `TRAP`/`KILL` action fired — coredump has the syscall in `si_syscall`                                     |
| `EPERM` on a syscall that "should work", only in containers | 🐳 Profile returns EPERM — often the ENOSYS-rule violation ([§15](#15--the-enosys-rule-and-syscall-evolution)) |
| Works with `seccomp=unconfined`                             | 🎯 Profile too tight — extend it; **do not ship unconfined**                                                   |
| Fails identically unconfined                                | 🟢 Not seccomp                                                                                                 |
| No audit record despite blocking                            | ⚠️ `ERRNO` actions are quiet unless in `actions_logged`; also check a *parent* filter (`Seccomp_filters: 2`)   |

⚠️ **Blocked ≠ logged.** `SCMP_ACT_ERRNO` denials do not appear in the audit log
unless `errno` is listed in `kernel.seccomp.actions_logged` — silence proves
nothing. The differential test (step 4) is the reliable discriminator.

## Part III — 📜 Filter language

### 4. 🔛 Actions and precedence

| Action (libseccomp name)       | Effect                               | Use for                                                                                                                     |
| ------------------------------ | ------------------------------------ | --------------------------------------------------------------------------------------------------------------------------- |
| `SCMP_ACT_ALLOW`               | ✅ Run the syscall                   | The allow-list body                                                                                                         |
| `SCMP_ACT_LOG` 🆕4.14          | ✅ Run **and** audit-log             | Development / candidate rules ([§14](#14--profile-development-workflow))                                                    |
| `SCMP_ACT_ERRNO(n)`            | ❌ Return errno `n`, call never runs | Graceful denial — `ENOSYS` for unknown, `EPERM` for known-and-forbidden ([§15](#15--the-enosys-rule-and-syscall-evolution)) |
| `SCMP_ACT_TRAP`                | ❌ `SIGSYS` to the thread            | Processes with a SIGSYS handler / debugging                                                                                 |
| `SCMP_ACT_KILL_THREAD`         | ☠️ Kill the offending thread         | ⚠️ Legacy `SCMP_ACT_KILL`; can leave multi-threaded processes half-alive                                                    |
| `SCMP_ACT_KILL_PROCESS` 🆕4.14 | ☠️ Kill the whole process, coredump  | ✅ The kill you usually mean                                                                                                |
| `SCMP_ACT_NOTIFY` 🆕5.0        | ❓ Delegate to a supervisor          | Privileged-op brokering ([§8](#8--user-space-notification))                                                                 |
| `SCMP_ACT_TRACE(msg)`          | 🔬 Hand to a ptrace tracer           | Tooling                                                                                                                     |

🧠 **Precedence with stacked filters:** every attached filter runs; the **most
restrictive** verdict wins (KILL_PROCESS > KILL_THREAD > TRAP > ERRNO

> USER_NOTIF > TRACE > LOG > ALLOW). A container process under runtime-profile +
> language-runtime-filter + your filter is judged by all three.

### 5. 🧾 Writing filters with libseccomp

The reference form — an allow-list skeleton with graceful denial:

```c
/* filter_demo.c — allow-list skeleton with libseccomp
 * build: gcc filter_demo.c -o filter_demo $(pkg-config --cflags --libs libseccomp)
 * (NOT a bare -lseccomp: SUSE ships the header under /usr/include/libseccomp/,
 *  so #include <seccomp.h> does not resolve there -- measured, see §24)     */
#include <seccomp.h>
#include <stdio.h>
#include <errno.h>
#include <sys/stat.h>
#include <unistd.h>

int main(void) {
    /* 🥇 default action first: unknown/unlisted syscalls fail gracefully   */
    scmp_filter_ctx ctx = seccomp_init(SCMP_ACT_ERRNO(EPERM));
    if (!ctx) return 1;

    /* the allow-list — from observation (§14), not imagination            */
    int allow[] = { SCMP_SYS(read),  SCMP_SYS(write), SCMP_SYS(exit),
                    SCMP_SYS(exit_group), SCMP_SYS(brk), SCMP_SYS(fstat),
                    SCMP_SYS(newfstatat) };
    for (unsigned i = 0; i < sizeof(allow)/sizeof(*allow); i++)
        if (seccomp_rule_add(ctx, SCMP_ACT_ALLOW, allow[i], 0) < 0) goto fail;

    /* 🎯 argument-filtered rule: only allow write() to stdout/stderr       */
    seccomp_rule_add(ctx, SCMP_ACT_ALLOW, SCMP_SYS(write), 1,
                     SCMP_A0(SCMP_CMP_LE, 2));

    /* 📝 review artifact: human-readable dump of the compiled policy      */
    seccomp_export_pfc(ctx, fileno(stderr));

    if (seccomp_load(ctx) < 0) goto fail;   /* sets no_new_privs implicitly */
    seccomp_release(ctx);                    /* frees memory; filter STAYS  */

    /* 🧪 prove the negative: mkdir is not on the list → EPERM             */
    if (mkdir("/tmp/seccomp_demo_dir", 0755) < 0 && errno == EPERM)
        fprintf(stderr, "OK: mkdir blocked with EPERM as designed\n");
    return 0;
fail:
    seccomp_release(ctx);
    return 1;
}
```

📐 This program is compiled and executed by the matrix
([§24](#24--verification-status)) — it is not an illustration that has never
been near a compiler.

Key API facts: `seccomp_init(default_action)` → `seccomp_rule_add(…)` →
`seccomp_load()` (this is the point of no return); `seccomp_load` sets
`no_new_privs` automatically when needed; add
`seccomp_attr_set(ctx, SCMP_FLTATR_CTL_TSYNC, 1)` **before** load to cover
already-running threads. Python bindings (`python3-seccomp`) mirror the API 1:1.

⚠️ `seccomp_release()` frees the *userspace* context only — the kernel filter is
permanent. And rules are per-**syscall-number**, resolved for every enabled
architecture by libseccomp (`scmp_sys_resolver -a` shows the numbers).

### 6. 🧱 Architectures and numbering

Syscall numbers differ per architecture, and one process can invoke **several
tables**: native x86-64, i386-compat (int 0x80), and x32 — each with its own
numbering. A raw-BPF filter that checks numbers without checking `arch` first is
bypassable; libseccomp handles this, raw BPF must do it by hand.

```bash
scmp_sys_resolver mkdir            # 83   (x86-64)
scmp_sys_resolver -a x86 mkdir     # 39   (i386 — same name, different number!)
scmp_sys_resolver -a aarch64 mkdir # negative pseudo-number: the syscall does
                                   # not exist there — it is mkdirat
```

📐 Those three numbers are asserted by the matrix, including the sign of the
aarch64 answer ([§24](#24--verification-status)) — the exact value of a
pseudo-syscall number is a libseccomp implementation detail and has changed
between releases, so the gate checks that it is negative rather than pinning a
magic constant.

✅ Practical defences: in libseccomp, `seccomp_arch_add()` only for architectures
you actually serve; in systemd, one line kills the whole class:
`SystemCallArchitectures=native` ([§12](#12--systemd-units)); in container
profiles, the `architectures`/`archMap` field. ⚠️ aarch64 has **no**
`mkdir`/`open`/`fork` — only the `*at`/`clone` forms: an x86-authored allow-list
breaks on ARM images unless built per-arch (this is why profiles list
`SCMP_ARCH_*` sets).

### 7. 🎯 Argument filtering and its limits

Filters can compare the six raw argument registers:

```c
/* allow socket() for UNIX domain only */
seccomp_rule_add(ctx, SCMP_ACT_ALLOW, SCMP_SYS(socket), 1,
                 SCMP_A0(SCMP_CMP_EQ, AF_UNIX));
/* allow ioctl only for TCGETS */
seccomp_rule_add(ctx, SCMP_ACT_ALLOW, SCMP_SYS(ioctl), 1,
                 SCMP_A1(SCMP_CMP_EQ, TCGETS));
/* block unshare() creating new user namespaces */
seccomp_rule_add(ctx, SCMP_ACT_ERRNO(EPERM), SCMP_SYS(unshare), 1,
                 SCMP_A0(SCMP_CMP_MASKED_EQ, CLONE_NEWUSER, CLONE_NEWUSER));
```

🛑 **What argument filtering cannot do:** dereference pointers.
`open("/etc/shadow")` passes a *pointer*; the filter sees only its numeric
value. No path rules, no string rules, no struct inspection — by design, because
user memory can change between filter check and kernel use (TOCTOU). Path policy
= AppArmor/SELinux; string-dependent brokering = user-space notification
([§8](#8--user-space-notification)) — and even a supervisor must re-read
arguments carefully to avoid the same TOCTOU.

### 8. 📮 User-space notification

`SCMP_ACT_NOTIFY` (🆕 5.0) turns "deny" into "**ask**": the syscall suspends, a
supervisor process receives the event on an fd, inspects, and answers — allow,
errno, or (🆕 5.9, `SECCOMP_IOCTL_NOTIF_ADDFD`) **inject a file descriptor** it
opened on the target's behalf.

```text
 target: connect(fd, 10.0.0.5:443) ──suspend──►  supervisor (holds notify fd)
                                                    │ reads args, policy decision
             ◄── verdict: allow / errno / ADDFD ────┘  e.g. opens the socket itself
```

Real users: container runtimes brokering `mount`/device calls, Flatpak portals,
network brokers. ⚠️ Supervisor rules: pin the target's memory read via
`/proc/PID/mem` *after* validating the notification id
(`SECCOMP_IOCTL_NOTIF_ID_VALID`), treat every pointer argument as hostile
(TOCTOU), and remember the supervisor is now part of your TCB — a bug there is a
sandbox escape.

### 9. 🔬 Inspecting and exporting filters

```bash
# From code: emit review artifacts
#   seccomp_export_pfc(ctx, fd)   → human-readable pseudo-filter code
#   seccomp_export_bpf(ctx, fd)   → the raw BPF program

# From a running process: how many filters, which mode
grep -E 'Seccomp' /proc/PID/status

# Dump a process's actual filters (root; needs CONFIG_CHECKPOINT_RESTORE)
sudo grep -r . /proc/PID/seccomp 2>/dev/null || true
# ptrace-based dump where available:
#   PTRACE_SECCOMP_GET_FILTER — used by tools like criu; no universal CLI

# 🐳 What does a container runtime ACTUALLY apply? Ask the runtime, not the JSON:
docker inspect CTR --format '{{ json .HostConfig.SecurityOpt }}'
crictl inspect CTR 2>/dev/null | grep -iA3 seccomp
```

✅ Treat `seccomp_export_pfc` output as the **code-review artifact** for
hand-written filters — commit it next to the source so a reviewer sees the
policy, not just the API calls.

## Part IV — 🔌 Where seccomp reaches production

### 10. 🐳 Container runtimes (Docker/Podman)

Every container you run is **already** seccomp-filtered — the runtime default
profile is an allow-list JSON blocking a few dozen of the 300+ syscalls
(`mount`, `reboot`, `init_module`, `ptrace` variants, `open_by_handle_at`, …).

| Runtime        | Default profile                                                                 | Override                                              |
| -------------- | ------------------------------------------------------------------------------- | ----------------------------------------------------- |
| Docker/moby    | built-in `default.json` (moby/profiles)                                         | `--security-opt seccomp=/path/profile.json`           |
| Podman / CRI-O | `/usr/share/containers/seccomp.json` (override: `/etc/containers/seccomp.json`) | same flag                                             |
| ⛔ Off         | —                                                                               | `--security-opt seccomp=unconfined` — diagnostic only |

📐 That Podman path is measured per distro, and the result is a caveat rather
than a confirmation: it exists on AlmaLinux 9/10 and Fedora, where
`containers-common` installs. On the Debian 13, Ubuntu 24.04 and SLES 16 base
images `containers-common` is **not in the default repositories at all**, so the
matrix measures the image rather than those distributions' podman packaging
([§24](#24--verification-status)). ⚠️ Do not hard-code the path in a script:
read it from the runtime, because a documented default that the local package
does not ship fails silently.

Profile JSON anatomy (a **valid, minimal** custom profile):

```json
{
  "defaultAction": "SCMP_ACT_ERRNO",
  "defaultErrnoRet": 1,
  "architectures": ["SCMP_ARCH_X86_64", "SCMP_ARCH_AARCH64"],
  "syscalls": [
    {
      "names": ["read", "write", "readv", "writev", "close", "fstat",
                "newfstatat", "brk", "mmap", "munmap", "mprotect",
                "rt_sigaction", "rt_sigreturn", "futex", "nanosleep",
                "clock_nanosleep", "exit", "exit_group",
                "openat", "getdents64", "lseek", "dup3", "pipe2",
                "epoll_create1", "epoll_ctl", "epoll_pwait",
                "execve", "arch_prctl", "set_tid_address", "set_robust_list",
                "prlimit64", "getrandom", "rseq"],
      "action": "SCMP_ACT_ALLOW"
    },
    {
      "names": ["clone3"],
      "action": "SCMP_ACT_ERRNO",
      "errnoRet": 38,
      "comment": "ENOSYS so glibc >= 2.34 falls back to clone (§15)"
    },
    {
      "names": ["socket"],
      "action": "SCMP_ACT_ALLOW",
      "args": [{"index": 0, "value": 1, "op": "SCMP_CMP_EQ"}]
    }
  ]
}
```

🧠 The default profile's own shape (worth knowing when you extend it):
`defaultAction: SCMP_ACT_ERRNO` with **`defaultErrnoRet: 1` (EPERM)** — plus a
targeted `clone3 → ENOSYS(38)` rule, and runc's **ENOSYS stub** rewriting the
filter so syscalls *unknown to the runtime's libseccomp* return `ENOSYS` instead
of `EPERM`. That three-part construction is the practical implementation of
Golden rule 2 ([§15](#15--the-enosys-rule-and-syscall-evolution)).

```bash
# ✅ Extend, don't replace: start from the shipped default
cp /usr/share/containers/seccomp.json myprofile.json   # Podman/CRI-O
python3 -m json.tool myprofile.json >/dev/null && echo "✅ valid JSON"    # 🧪 always
docker run --security-opt "seccomp=$(pwd)/myprofile.json" --rm myimage mycmd

# 🔍 Which syscall does the workload need that the default blocks?
docker run --security-opt seccomp=unconfined --rm myimage \
  strace -f -c mycmd 2>&1 | tail -30       # diagnose, then add THAT syscall, then re-confine
```

⚠️ `--privileged` silently implies `seccomp=unconfined` (plus far worse). And an
empty `SecurityOpt` in `docker inspect` means "runtime default", not "no
filter".

### 11. 🛞 Kubernetes

```yaml
# Pod-level (applies to all containers) — GA since 1.19
apiVersion: v1
kind: Pod
metadata:
  name: hardened-app
spec:
  securityContext:
    seccompProfile:
      type: RuntimeDefault          # ✅ the sensible default for everything
  containers:
    - name: app
      image: registry.example.com/app:1.2.3
      securityContext:
        allowPrivilegeEscalation: false
        seccompProfile:
          type: Localhost           # per-container override
          localhostProfile: profiles/app.json   # under <kubelet-root>/seccomp/
```

| `type`                           | Meaning                                                                                                                         |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `RuntimeDefault`                 | ✅ The container runtime's default profile                                                                                      |
| `Localhost` + `localhostProfile` | Custom JSON under `<kubelet-root>/seccomp/` (typically `/var/lib/kubelet/seccomp/`) on **every** node that can schedule the pod |
| `Unconfined`                     | ⛔ No filter — and the *historical implicit default*, which is why old clusters run everything unfiltered                       |

🆕 **`SeccompDefault`** (kubelet config `seccompDefault: true`, GA 1.27) flips
the implicit default from Unconfined to RuntimeDefault node-wide — the single
highest-leverage seccomp change in a cluster. 🚢 Roll it out per node pool with
the [§21](#21--safe-rollout) ring discipline; workloads that legitimately need
more (strace-in-pod, profilers, some databases doing `io_uring`) get explicit
per-pod profiles instead of holding the fleet back.

```bash
# 🔍 Who is Unconfined today? (audit before flipping the default)
kubectl get pods -A -o json | python3 -c '
import json,sys
for p in json.load(sys.stdin)["items"]:
    sp=(p["spec"].get("securityContext") or {}).get("seccompProfile",{}).get("type")
    if sp not in ("RuntimeDefault","Localhost"):
        print(p["metadata"]["namespace"], p["metadata"]["name"], sp or "UNSET(=Unconfined)")'
```

⚠️ `Localhost` profiles are a **node provisioning** concern: a pod scheduled
onto a node missing the JSON fails with `CreateContainerError`. Ship profiles
with your node config management, not by hand.

### 12. 🧩 systemd units

systemd builds seccomp filters from declarative unit options — the easiest
production seccomp you will ever deploy:

```text
# /etc/systemd/system/myservice.service.d/hardening.conf
[Service]
SystemCallFilter=@system-service          # ✅ allow-list: the curated "normal service" set
SystemCallFilter=~@privileged @resources  # then subtract dangerous groups (~ = deny)
SystemCallErrorNumber=EPERM               # deny with errno instead of SIGSYS kill
SystemCallArchitectures=native            # 🧱 kill compat/x32 tables outright (§6)
SystemCallLog=~@system-service            # 🆕 v247: audit-log everything OUTSIDE the allow-list
NoNewPrivileges=yes                       # implied by SystemCallFilter, but be explicit
```

```bash
systemd-analyze syscall-filter                 # 📖 all groups and their members
systemd-analyze syscall-filter @privileged     # one group
systemctl show myservice -p SystemCallFilter   # effective value
```

| Group             | Contains (shape)                                  |
| ----------------- | ------------------------------------------------- |
| `@system-service` | ✅ The curated baseline for daemons — start here  |
| `@basic-io`       | read/write/close & friends                        |
| `@network-io`     | sockets                                           |
| `@privileged`     | ⚠️ reboot, module loading, kexec, … — subtract it |
| `@mount`          | mount/umount/pivot_root                           |
| `@resources`      | rlimit/nice/ioprio adjustments                    |
| `@obsolete`       | dead syscalls — subtract free of charge           |

📐 That those group names exist — and that `SystemCallLog=` is understood at all
— is measured per distro ([§24](#24--verification-status)). A `SystemCallLog=`
on a systemd older than v247 is not an error you will see: systemd logs
`Unknown key` and carries on, so the unit ships unlogged.

🧪 Verify like any other filter: `grep Seccomp /proc/$MAINPID/status` → `2`, then
run the service's real workload, then prove the negative
(`systemd-run -p SystemCallFilter=@system-service -t bash -c 'chroot /'` →
`Operation not permitted`).

⚠️ Without `SystemCallErrorNumber=`, a violating allow-list kills the process
with SIGSYS — correct for high-assurance, surprising for "I just wanted
hardening". Choose the failure mode consciously.

### 13. 🔒 Applications that bring their own filter

- 🔐 **OpenSSH**: the pre-auth path runs under a seccomp-BPF sandbox — and 🆕
  since OpenSSH 10.4, failure to enable seccomp or `no_new_privs` is **fatal**,
  not a warning. A too-old kernel or an outer filter blocking `seccomp()` itself
  now stops `sshd` — a genuinely new cross-layer failure mode (SSH guide §21).
- 🌐 **Browsers** (Chromium/Firefox): renderer processes under tight filters —
  `SIGSYS` crashes in browser crash reporters are seccomp verdicts, not memory
  bugs.
- 📦 **Flatpak/bubblewrap, Snap**: sandbox with seccomp + namespaces; portals are
  `USER_NOTIF`-style brokering in spirit.
- ☁️ **gVisor / Firecracker**: both wrap *their own* emulation/VMM layer in host
  seccomp filters — defence in depth for the sandbox itself.
- 🧬 **Language runtimes** (Go, glibc, OpenJDK) are filter *consumers*: they
  probe new syscalls (`clone3`, `rseq`, `faccessat2`, `io_uring`) and fall back
  on `ENOSYS` — which is exactly why Golden rule 2 exists
  ([§15](#15--the-enosys-rule-and-syscall-evolution)).

⚠️ **Filters stack** ([§4](#4--actions-and-precedence)): app-own filter +
container profile + systemd unit + your addition all apply. When debugging,
`Seccomp_filters:` in `/proc/PID/status` tells you how many layers you are
actually arguing with.

## Part V — 🔧 Development

### 14. 🔄 Profile development workflow

```bash
# 1️⃣ OBSERVE the real workload — long enough to see rare paths
strace -f -c -o /tmp/sc.txt ./myservice --full-integration-run
awk 'NR>2 && $NF!~/^-/ {print $NF}' /tmp/sc.txt | sort -u > /tmp/observed.list

# 2️⃣ DRAFT the allow-list from observation (+ the boring baseline glibc needs:
#    rt_sigreturn, exit_group, brk, mmap/munmap/mprotect, futex, getrandom, rseq…)

# 3️⃣ LOG-MODE dry run: default action SCMP_ACT_LOG (or SystemCallLog=, or a
#    container profile with "defaultAction": "SCMP_ACT_LOG")
#    → run production-shaped traffic for a full cycle (cron! month-end!)
sudo ausearch -m SECCOMP -ts recent -i | grep -oP 'syscall=\K\S+' | sort | uniq -c
#    every hit here is a syscall your draft would have broken

# 4️⃣ ENFORCE with graceful denial (ERRNO default + ENOSYS stub for unknown, §15)

# 5️⃣ 🧪 VERIFY both directions
./myservice --selftest && echo "✅ positive"
grep Seccomp "/proc/$(pgrep -of myservice)/status"       # mode 2, expected filter count
# negative: a syscall you deliberately excluded must fail the intended way
```

✅ Wire step 3 into CI: run the integration suite under the candidate profile in
LOG mode and **fail the build on any SECCOMP audit hit** — profiles rot silently
otherwise; this is the drift detector.

### 15. 🧨 The ENOSYS rule and syscall evolution

The most instructive seccomp fleet-breakage in history, in three acts:

1. glibc 2.33/2.34 started **probing** new syscalls (`faccessat2`, `clone3`)
   with an `ENOSYS`-means-fallback contract.
2. Older container profiles answered unknown syscalls with **`EPERM`** — "exists
   but forbidden".
3. glibc believed them, did **not** fall back, and applications died on fully
   patched, correctly configured hosts — the profile itself was the bug.

The contract, stated once: **`ENOSYS` = "this kernel doesn't have that syscall"
→ caller falls back. `EPERM` = "you may not" → caller gives up.** A filter that
answers *unknown* syscalls with `EPERM` lies, and the lie compounds with every
kernel release.

✅ Implementation patterns:

- 🐳 Containers: keep runtimes current (runc's ENOSYS stub handles syscalls newer
  than its libseccomp) and copy the default profile's construction —
  `defaultErrnoRet: EPERM` for the *known-and-rejected*, explicit `ENOSYS` rules
  for the *newer-than-profile* (`clone3` being the canonical example).
- 🧾 libseccomp: `seccomp_init(SCMP_ACT_ERRNO(EPERM))` for a closed world you
  fully enumerated **this year**; add explicit `SCMP_ACT_ERRNO(ENOSYS)` rules
  for syscalls you know exist but choose not to support.
- 📅 Process: every glibc/runtime/kernel major update re-runs the
  [§14](#14--profile-development-workflow) LOG-mode pass. `io_uring`, `rseq`,
  `clone3`, `faccessat2`, `openat2`, `statx` each broke *somebody's* profile on
  arrival.

### 16. 🪦 Debugging SIGSYS crashes

```bash
# Which syscall killed it? The coredump knows:
coredumpctl info PID | grep -iE 'signal|syscall'
coredumpctl debug PID --debugger-arguments='-batch -ex "p $_siginfo._sifields._sigsys"' 2>/dev/null
#   si_syscall = the number; si_arch = the table; translate:
scmp_sys_resolver -t NUMBER

# No coredump? Reproduce under TRAP+handler or strace:
strace -f -e trace=all ./mycmd 2>&1 | grep -B2 SIGSYS | tail
```

✅ For your own binaries, prefer `SCMP_ACT_KILL_PROCESS` over `KILL_THREAD`
(whole-process coredump, no zombie half-state), and log `si_syscall` in a
`SIGSYS` handler during development builds — it turns "mystery crash" into a
one-line fix.

## Part VI — 📊 Logging

### 17. 🔎 Reading seccomp events

```bash
sudo ausearch -m SECCOMP -ts recent -i        # -i translates syscall nr & uid
sudo journalctl -k | grep 'type=1326'         # without auditd
```

Anatomy (audit record `type=SECCOMP` / 1326):

```text
type=SECCOMP msg=audit(1756...): auid=1000 uid=1000 pid=4242 comm="myservice"
  exe="/usr/local/bin/myservice" sig=31 arch=c000003e syscall=83 compat=0
  ip=0x7f... code=0x80000000
```

| Field               | Meaning                                                                                    |
| ------------------- | ------------------------------------------------------------------------------------------ |
| `syscall=`          | The number — translate with `scmp_sys_resolver -t 83` (⚠️ per-arch!)                       |
| `arch=` / `compat=` | Which table — `compat=1` means the i386 path fired ([§6](#6--architectures-and-numbering)) |
| `sig=31`            | SIGSYS delivered (0 for LOG/errno actions)                                                 |
| `code=`             | The action that fired, as a `SECCOMP_RET_*` value                                          |
| `comm=`/`exe=`      | Who — note interpreter vs script distinction                                               |

⚠️ Which actions log at all is gated by `kernel.seccomp.actions_logged`
([§2](#2--establish-the-baseline)) — `errno` is typically **not** in the default
set: quietly-denied is the norm, which keeps [§3](#3--first-60-seconds)'s
differential test the tool of record.

### 18. 📣 Continuous monitoring

```bash
sudo aureport | grep -i syscall                              # volume trend
sudo ausearch -m SECCOMP -ts today -i \
  | grep -oP '(comm=\S+).*?(syscall=\S+)' | sort | uniq -c | sort -rn | head
# SIEM rule: alert on NEW (exe, syscall, arch) tuples; volume alerts drown in
# browser-renderer noise. And alert HARD on: sshd + seccomp failure (OpenSSH
# >= 10.4 treats it as fatal — §13), kubelet flips to Unconfined,
# actions_logged changes.
```

## Part VII — 🧯 Troubleshooting and rollout

### 19. 📊 Troubleshooting matrix

| Symptom                                            | Evidence to collect                                             | Next action                                                                                                                                |
| -------------------------------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Process killed by SIGSYS                           | `coredumpctl info` → `si_syscall`                               | Translate ([§16](#16--debugging-sigsys-crashes)), extend the allow-list                                                                    |
| Mystery `EPERM` only inside containers             | Works with `seccomp=unconfined`                                 | Profile too tight / ENOSYS-rule violation ([§10](#10--container-runtimes-dockerpodman), [§15](#15--the-enosys-rule-and-syscall-evolution)) |
| App broke after glibc / base-image update          | New syscall probed (`clone3`, `faccessat2`, `rseq`, `io_uring`) | Update runtime + profile; ENOSYS for unknown ([§15](#15--the-enosys-rule-and-syscall-evolution))                                           |
| Works on x86 image, fails on ARM                   | `arch=`/`compat=` in the audit record; `*at` syscall variants   | Per-arch profile ([§6](#6--architectures-and-numbering))                                                                                   |
| Suspicion but zero log entries                     | `actions_logged` lacks `errno`; stacked parent filter           | Differential test ([§3](#3--first-60-seconds)); check `Seccomp_filters:` count                                                             |
| systemd service dies instantly at start            | `journalctl -u` shows SIGSYS / status=31                        | `SystemCallFilter` too tight; add `SystemCallErrorNumber=` + `SystemCallLog=` to see what ([§12](#12--systemd-units))                      |
| 🛞 Pod `CreateContainerError` on some nodes only   | Localhost profile missing on those nodes                        | Ship profiles via node config management ([§11](#11--kubernetes))                                                                          |
| 🛞 Workload broke after enabling `SeccompDefault`  | Previously ran Unconfined                                       | Per-pod profile for the outlier, keep the default ([§11](#11--kubernetes))                                                                 |
| `sshd` refuses to start after kernel/filter change | OpenSSH >= 10.4: seccomp/NNP failure is fatal                   | Outer filter must permit `seccomp()`/`prctl` ([§13](#13--applications-that-bring-their-own-filter))                                        |
| strace/gdb/perf fail inside container              | `ptrace`/`perf_event_open` blocked by default profile           | Debug variant profile for the session — not unconfined in prod                                                                             |
| `mkdir`/`open`/`fork` "missing" on aarch64         | They don't exist there                                          | Allow the `*at`/`clone` forms ([§6](#6--architectures-and-numbering))                                                                      |
| Filter refuses to install (`EACCES`/`EINVAL`)      | No `no_new_privs`, no CAP_SYS_ADMIN; or bad BPF                 | `prctl(PR_SET_NO_NEW_PRIVS,1)` first ([§1](#1--what-seccomp-actually-is))                                                                  |
| Multi-threaded app: one thread dies, rest hang     | `KILL_THREAD` action                                            | Use `KILL_PROCESS`; TSYNC at install ([§4](#4--actions-and-precedence), [§5](#5--writing-filters-with-libseccomp))                         |

### 20. ❌ Anti-patterns

```bash
--security-opt seccomp=unconfined        # 🛑 as the permanent "fix" for one denial
--privileged                             # 🛑 implies unconfined + everything else
```

- ❌ **Deny-list from imagination** — obsolete at the next kernel release,
  bypassed by the syscall you forgot. Allow-lists only (Golden rule 1).
- ❌ **`EPERM` for unknown syscalls** — the fleet-breaking lie; `ENOSYS` for
  anything newer than the profile (Golden rule 2,
  [§15](#15--the-enosys-rule-and-syscall-evolution)).
- ❌ **Profile built from one `strace` run of the happy path** — error paths,
  rotation and month-end add syscalls; observe a full cycle
  ([§14](#14--profile-development-workflow)).
- ❌ **Filtering by syscall number without arch pinning** in raw BPF —
  compat-table bypass ([§6](#6--architectures-and-numbering)).
- ❌ **Trying to filter paths/strings in seccomp** — impossible by design; that
  is AppArmor/SELinux's job ([§7](#7--argument-filtering-and-its-limits)).
- ❌ **`KILL_THREAD` on multi-threaded services** — half-dead processes;
  `KILL_PROCESS` ([§4](#4--actions-and-precedence)).
- ❌ **Copy-pasting a "hardened profile" from a blog** — someone else's
  workload's syscall inventory, minus the syscalls yours needs, plus stale
  numbering.
- ❌ **Treating an empty `SecurityOpt` as "no seccomp"** — it means *default
  profile*; the absence of configuration is not the absence of policy
  ([§2](#2--establish-the-baseline)).
- ❌ **Never re-testing after glibc/runtime/kernel updates** — profiles rot; the
  LOG-mode CI pass is the antidote ([§14](#14--profile-development-workflow)).

### 21. 🚢 Safe rollout

1. 📏 **Baseline:** who is filtered today (`Seccomp: 2` census), current profiles
   in version control, audit noise level, `actions_logged`.
2. 🔍 **Observe** the real workload (`strace -c`, full cycle).
3. 🧾 **One profile change**, JSON/unit-file in version control, syntax-validated
   (`python3 -m json.tool`, `systemd-analyze verify`).
4. 🔛 **LOG mode** first (`SCMP_ACT_LOG` / `SystemCallLog=` / LOG-default
   profile) — a full workload cycle; every hit is a break you just avoided.
5. 🚀 **Enforce** with the chosen failure mode (ERRNO vs KILL — decide, don't
   default).
6. 🧪 **Verify both directions:** workload clean + a deliberately excluded
   syscall fails as designed.
7. 📡 **Monitor** new (exe, syscall) tuples; wire the LOG-mode pass into CI as
   the drift detector.
8. 🌍 **Fleets:** canary node/pool → ring → estate. 🛞 `SeccompDefault` per node
   pool; 🛑 never the auth path (sshd nodes, IdP) in the first ring.
9. 📝 **Document:** profile diff, observed-syscall evidence, rollback (previous
   profile file — rollback of a *filter on a running process* does not exist;
   only redeploy).

## Part VIII — 📚 Quick reference

### 22. 🧰 Commands worth memorising

```bash
# 🔍 State
grep -E 'Seccomp|NoNewPrivs' /proc/PID/status     # mode, filter count, NNP
cat /proc/sys/kernel/seccomp/actions_avail
cat /proc/sys/kernel/seccomp/actions_logged
docker inspect CTR --format '{{ .HostConfig.SecurityOpt }}'

# 🔎 Events
sudo ausearch -m SECCOMP -ts recent -i
sudo journalctl -k | grep type=1326
coredumpctl info PID | grep -iE 'signal|syscall'

# 🧮 Numbers ↔ names
scmp_sys_resolver mkdir            # name → number (per arch: -a aarch64)
scmp_sys_resolver -t 83            # number → name

# 🐳 Containers
docker run --security-opt seccomp=profile.json ...
docker run --security-opt seccomp=unconfined ...    # 🔵 diagnosis only
python3 -m json.tool profile.json >/dev/null        # validate before shipping

# 🧩 systemd
systemd-analyze syscall-filter [@group]
systemctl show SVC -p SystemCallFilter
systemd-run -p SystemCallFilter=@system-service -t bash   # sandbox playground

# 🧪 Observation & testing
strace -f -c CMD                                    # syscall inventory
strace -f -Z CMD                                    # only failing calls
grep Seccomp "/proc/$(pgrep -of SVC)/status"        # is it actually filtered?
```

### 23. 📋 Final checklist

Before declaring a seccomp change complete:

#### 🔛 Policy state

- ☐ Profile is an **allow-list** with graceful denial (`ENOSYS` for unknown —
  [§15](#15--the-enosys-rule-and-syscall-evolution))
- ☐ Architectures covered for every platform the workload ships on
- ☐ Failure mode chosen consciously (ERRNO vs KILL_PROCESS) — and `KILL_THREAD`
  nowhere
- ☐ Profile files in version control; JSON/unit syntax validated
- ☐ No `unconfined`/`--privileged` left behind from diagnosis

#### 🧪 Behaviour

- ☐ Full workload cycle ran clean under the enforced profile (cron, rotation,
  error paths)
- ☐ LOG-mode pass produced zero unexplained hits before enforcement
- ☐ The negative is proven: an excluded syscall fails exactly as designed
- ☐ Target processes actually filtered (`Seccomp: 2`, expected
  `Seccomp_filters:` count)
- ☐ Auth path unaffected — `sshd` starts and a fresh login works (OpenSSH
  > = 10.4 fatality, [§13](#13--applications-that-bring-their-own-filter))

#### 📊 Observability & closure

- ☐ SECCOMP events monitored; alerting on new (exe, syscall) tuples
- ☐ LOG-mode CI pass wired in as the drift detector for the next glibc/kernel
  bump
- ☐ Rollback = previous profile redeployable (and you know a live filter itself
  cannot be removed)
- ☐ 📝 Change documented: profile diff, observation evidence, who verified

### 24. 🧪 Verification status

A bare "verified" is worth nothing without its scope, so here is exactly what
was measured, what was merely executed, and what this repository cannot
establish at all.

#### 📐 Measured — the claim gate

`scripts/test_seccomp_claims.sh` runs **7 rows** against a real container of
each distribution and asserts:

| Asserted                                                      | Why it rots                                                                                                                                    |
| ------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| The §5 C example compiles **and blocks `mkdir` with `EPERM`** | A filter example that has never been near a compiler is the easiest thing in a seccomp document to get wrong — and the most confidently copied |
| `scmp_sys_resolver mkdir` = 83 (x86-64), 39 (i386)            | Numbers are per-architecture; an x86-authored allow-list silently breaks on ARM                                                                |
| The aarch64 answer is **negative**                            | `mkdir` does not exist there at all — only `mkdirat`                                                                                           |
| Every systemd `@`-group the guide names exists                | A unit naming an unknown group is **not rejected**: systemd logs `Unknown key` and ships it                                                    |
| libseccomp version, systemd version, Podman profile path      | Recorded per row, so a change is visible rather than assumed                                                                                   |

The C source is **extracted from this guide at run time**, not kept as a
separate copy — so the code that is tested and the code you read cannot drift
apart. Row outcomes and measured values: `references/seccomp-distro-matrix.md`.

🧠 Two of those assertions are shaped deliberately rather than obviously:

- The demo gate does not stop at "it compiled". **A filter that silently allows
  everything compiles just as cleanly** as a correct one, so the gate requires
  the program to *report* that its forbidden call was refused.
- The aarch64 gate asserts the **sign**, not the number. libseccomp returns a
  negative pseudo-value for a syscall an architecture lacks, and it has changed
  that value between releases. Pinning the constant would turn a library bump
  into a red gate for no behavioural reason; pinning the sign tests the claim
  the guide actually makes.

#### 🧪 Executed — the command lane

`scripts/manifests/seccomp.txt` runs **19 of this guide's own command lines**:
the `/proc/PID/status` reads, `scmp_sys_resolver` in both directions, the
`systemd-analyze syscall-filter` queries, profile-JSON validation (valid **and**
invalid), and the C example built and run.

**19 of 19 exited clean, none missing**, and the row that matters is the one
that runs the compiled filter: its recorded output is
`OK: mkdir blocked with EPERM as designed`. The guide's program was taken from
this page, built with the build line printed on this page, and reported refusing
the call it was written to refuse.

A clean exit proves a command parses and runs. It does not prove the surrounding
advice is right.

⚠️ Three rows of this manifest were **wrong when first written**, and none of
the three announced itself:

- The build row read `gcc ... | head -5; echo "build-exit=$?"`, which reports
  **head's** exit status. A failed compile was recorded as a success — the exact
  pipeline trap this guide documents elsewhere.
- The row that runs the compiled binary named `/tmp/filter_demo` directly. The
  runner probes every row's first word for presence *before any row executes*,
  so a binary built by an earlier row is recorded `MISSING` and skipped. It now
  runs through `sh`.
- The build line used a bare `-lseccomp`, so the lane was not exercising the
  `pkg-config` form the guide now tells readers to use.

The first two were caught by a contradiction, not by review: the build row said
`build-exit=0` while the run row said the binary was missing. Both cannot be
true.

#### 🚫 Not established here — and why

A container **shares the host kernel**. Everything under
`/proc/sys/kernel/seccomp/` therefore describes the host, not the image, and no
filter behaviour observed inside a container is a property of that distribution.
So the following is documented from upstream sources rather than measured:

- **Kernel-version milestones** — `SECCOMP_RET_KILL_PROCESS` in 4.14,
  `USER_NOTIF` in 5.0, `ADDFD` and `Seccomp_filters:` in 5.9. Read from the
  host's kernel, which is one kernel, not a matrix.
- **The container runtimes' default profiles as actually applied** — the gate
  checks whether Podman's documented profile path exists, not what Docker or
  CRI-O enforce at runtime.
- **Everything Kubernetes** ([§11](#11--kubernetes)) — `RuntimeDefault`,
  `Localhost`, and the `SeccompDefault` kubelet flip need a cluster.
- **The ENOSYS fleet-breakage**
  ([§15](#15--the-enosys-rule-and-syscall-evolution)) — a historical account of
  glibc 2.33/2.34 against older profiles, not something reproduced here.
- **`SIGSYS` crash forensics** ([§16](#16--debugging-sigsys-crashes)) — the
  `coredumpctl` path needs a real coredump pipeline.
- **OpenSSH >= 10.4 treating a seccomp failure as fatal**
  ([§13](#13--applications-that-bring-their-own-filter)) — from upstream release
  notes; verifying it needs an sshd on a kernel that cannot give it what it asks
  for.

⚠️ And one limit that is easy to misread as a result: every row of this matrix
runs on the **same** host kernel, so agreement between rows on any
kernel-derived value is evidence about the harness, not about the distributions.

> ## 🎯 The point of all this
>
> **seccomp work is not "block the scary syscalls".**
>
> The goal is a process that can reach **exactly the kernel surface its job
> requires** — an allow-list grown from observation, failing closed for the
> unknown *without lying about why* — so that when the process is compromised,
> the kernel it faces is a few dozen calls wide instead of a few hundred.

Field guide — verify kernel-version behaviour against your own `uname -r` and
`seccomp(2)`. Companion to
[`Operations_&_Security_Guide_ssh.md`](Operations_&_Security_Guide_ssh.md) and
[`Operations_&_Security_Guide_SELinux.md`](Operations_&_Security_Guide_SELinux.md).
