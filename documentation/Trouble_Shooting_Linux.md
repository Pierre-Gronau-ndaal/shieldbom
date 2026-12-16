# 🐧 Trouble Shooting Linux

> A practical Linux troubleshooting and performance field guide, with example
> terminal output for every command. Reference systems: **Debian 12/13**,
> **Ubuntu 22.04/24.04/26.04**, **AlmaLinux/RHEL/Rocky 8, 9 and 10**, **SLES 15
> SP7 / 16.0** (SLES 12 SP5: see §0). EL-family differences are tabulated in §0;
> distro-specific notes are marked inline.
>
> How this was checked — and how to read the output blocks. Two kinds of output
> appear here: **captured** (run live on an Ubuntu 24.04 / kernel 6.18 test
> system) and **representative** (composed for tools this environment lacks:
> EL-family behaviour, real hardware, destructive commands — but verified
> against vendor documentation and man pages). The rule for telling them apart:
> environment-independent values — sysctl defaults, exact error strings, option
> names — come from live runs and can be trusted verbatim; topology-dependent
> output (disks, NICs, PIDs, services, sizes) is illustrative and will differ on
> every machine. Wherever a specific observed value carries the argument (an
> empty `ping_group_range`, PSI absent, `CONFIG_PSI_DEFAULT_DISABLED=y`), the
> prose says explicitly that it was measured on the test system.
>
> Since the EL-family notes were the ones composed rather than captured, §0's
> **packaging** claims — the distro minors, and every package name this guide
> tells you to install — are now machine-checked across a thirteen-image
> container matrix on Debian 12/13, Ubuntu 22.04/24.04/26.04, AlmaLinux 8/9/10
> and SLES 15/16 (§0 "Verified against a container matrix"). Kernel-level claims
> are explicitly **not** in that matrix, because a container shares the host
> kernel and would contradict them; the same section says which ones and why.
> Those are verified in a VM lane instead, and §3's and §23's storage commands
> in a third lane — a two-disk rig with a real RAID1 + LVM stack carrying ext4,
> XFS, btrfs and nilfs2, where **196 of this guide's 257 commands run clean**.
> All three lanes, and what each one cannot establish, are in that section.

**Golden rule (diagnosis):** Observe → Analyse → Isolate → Fix → Verify →
Monitor.

**Change-safety model (the fix half):** observe the baseline → correlate — one
change at a time, timestamp noted → change → verify against that baseline → keep
a prepared rollback (§4 "Before you restart anything", §13). A change you cannot
verify or undo is a gamble, not a fix.

**Markers used in this guide.** One glyph per meaning, from the canonical set,
paired always with a text label — never a bare glyph carrying the meaning on its
own. Emoji presentation is used throughout: every base character whose Unicode
`Emoji_Presentation` property is `No` (U+26A0, U+2139) carries **U+FE0F**, and
every character that is already colour by default (U+1F6A8, U+26D4, U+2757) does
**not** — appending it there would be a bug, not a nicety. No marker is added
inside a code block: captured terminal output stays byte-for-byte reproducible
and column-aligned.

Verify both halves mechanically rather than by eye — `sed` cannot do it,
`\uFE0F` is not a `sed` escape:

```bash
# a text-presentation base character MISSING its U+FE0F
perl -CSD -ne 'print "$ARGV:$.: $_" if /[\x{2139}\x{23F1}\x{2699}\x{26A0}\x{1F3D7}\x{1F5A5}\x{1F5C4}](?!\x{FE0F})/' \
  Trouble_Shooting_Linux.md
```

| Marker | Meaning                                                               |
| ------ | --------------------------------------------------------------------- |
| ⚠️     | Warning — surprising behaviour, easy to get wrong                     |
| 🚨     | Critical — data loss, an outage, or an irreversible/persistent change |
| ⛔     | Do not run this as written                                            |
| ❗     | Important — the point people miss                                     |
| 💡     | Tip                                                                   |
| 📝     | Note / distro-specific detail                                         |
| ℹ️     | Background                                                            |

Emoji appearing *inside* output blocks (`🖴` from `hostnamectl`, `😨`/`🙂` from
`systemd-analyze security`) are the tools' own output, reproduced as captured —
which is why `🖴` is not from the set above and may render as tofu in your
terminal exactly as it may in ours.

> 📝 **Unicode floor: 12.0, accepted deliberately.** The risk scale below uses
> `🟢` U+1F7E2 and `🟡` U+1F7E1, which are Unicode **12.0** (2019), alongside `🔴`
> U+1F534 and `⚪` U+26AA from 6.0. On a font stack older than 12.0 the red and
> white circles render while the green and yellow become tofu — a *partial*
> failure, which reads worse than none. The four-level scale is kept because no
> green or yellow circle exists below 12.0, so the alternative would be
> abandoning the colour metaphor entirely. If you render this guide into a
> locked-down image, check those two glyphs first; the text label beside each
> one (`READ-ONLY`, `CHANGE`) carries the meaning on its own if they fail.

**Command risk classes used in this guide:**

| Class          | Meaning                                                                        | Examples                                                                      |
| -------------- | ------------------------------------------------------------------------------ | ----------------------------------------------------------------------------- |
| 🟢 READ-ONLY   | Observes state, changes nothing                                                | `ss`, `df`, `journalctl`, `perf stat`                                         |
| ⚪ LOW-RISK    | Writes only its own scratch data                                               | `logger`, `ncdu -o file`, creating a test file                                |
| 🟡 CHANGE      | Alters config or runtime state, reversible via a defined step                  | `sysctl -w`, `systemctl reload`, `nft add rule`                               |
| 🔴 DISRUPTIVE  | Interrupts service or evicts processes/users even when it works                | `systemctl restart`, `pkill`, `umount -f`, `fuser -k`                         |
| ⛔ DESTRUCTIVE | Can lose data or make the system unbootable — needs backup + prepared rollback | `fsck -fy`, `xfs_repair -L`, `mkfs`, `chmod -R`, benchmarks on shared storage |

Unmarked commands here are READ-ONLY or LOW-RISK; the ⚠️ markers flag CHANGE and
above, and anything DISRUPTIVE or DESTRUCTIVE says so explicitly at the point of
use.

## First five minutes: capture the evidence

Before changing anything, freeze the facts — they are the baseline that "verify"
compares against, and what the postmortem needs. This runs in seconds and is
entirely READ-ONLY apart from its own output directory:

```bash
D=/var/tmp/incident-$(date +%Y%m%d-%H%M); mkdir -p "$D"; cd "$D"
{ date -Is; uptime; } | tee 00-when.txt
uname -a > 01-kernel.txt
dmesg -T | tail -50 > 02-dmesg.txt
journalctl -p warning --since '-30 min' --no-pager > 03-journal.txt 2>&1
df -h > 04-df.txt; free -h > 05-free.txt
ps aux --sort=-%cpu | head -20 > 06-ps.txt
ss -tulnpe > 07-sockets.txt 2>&1
ip -br a > 08-net.txt 2>&1; cp /etc/resolv.conf 09-resolv.txt
grep . /proc/pressure/* > 10-psi.txt 2>&1
tar czf "$D.tar.gz" -C "$D" . && echo "baseline: $D.tar.gz"
```

```text
baseline: /var/tmp/incident-20260821-0152.tar.gz
```

💡 An incident that starts with captured evidence can be reasoned about and
reproduced; one that starts with a restart cannot. Capture again after the fix —
the diff *is* the verification.

**Don't panic.** Follow the process, check the facts, find the root cause, fix
it right. Outputs below are illustrative — exact values, UUIDs and PIDs differ
on every machine.

## Contents

**Part I — triage: is it broken?**

- [0. Before you start](#0-before-you-start)
- [1. System health — quick checks](#1-system-health--quick-checks)
- [2. CPU and memory](#2-cpu-and-memory)
- [3. Disk and I/O](#3-disk-and-io)
- [4. Processes and services](#4-processes-and-services)
- [5. Logs — where truth lives](#5-logs--where-truth-lives)
- [6. Network and connectivity](#6-network-and-connectivity)
- [7. Permissions and security](#7-permissions-and-security)
- [8. Configuration checks](#8-configuration-checks)
- [9. Boot and kernel issues](#9-boot-and-kernel-issues)
- [10. Common problems — quick playbooks](#10-common-problems--quick-playbooks)
- [11. Handy one-liners](#11-handy-one-liners)
- [12. Containers — Docker, Podman, Kubernetes runtimes](#12-containers--docker-podman-kubernetes-runtimes)
- [13. Best practices](#13-best-practices)

**Part II — performance: why is it slow?**

- [14. Methodologies — start with questions, not tools](#14-methodologies--start-with-questions-not-tools)
- [15. Tool types and their risk](#15-tool-types-and-their-risk)
- [16. The first 60 seconds](#16-the-first-60-seconds)
- [17. Further observability tools](#17-further-observability-tools)
- [18. Profiling — where is the CPU time going?](#18-profiling--where-is-the-cpu-time-going)
- [19. Tracing — answering questions no counter answers](#19-tracing--answering-questions-no-counter-answers)
- [20. Benchmarking — and why most results are wrong](#20-benchmarking--and-why-most-results-are-wrong)
- [21. Tuning — change one thing, and prove it](#21-tuning--change-one-thing-and-prove-it)
- [22. Static performance tuning — check the config before the crisis](#22-static-performance-tuning--check-the-config-before-the-crisis)
- [23. Filesystems with their own rules — Btrfs, ZFS and nilfs2](#23-filesystems-with-their-own-rules--btrfs-zfs-and-nilfs2)
- [24. Source and further reading](#24-source-and-further-reading)

> In a hurry? Go straight to
> [10. Common problems](#10-common-problems--quick-playbooks) for a symptom →
> command → fix table, or [16. The first 60 seconds](#16-the-first-60-seconds)
> for the standard opening sequence.

## 0. Before you start

| Rule                               | Why                                                                    |
| ---------------------------------- | ---------------------------------------------------------------------- |
| Change one thing at a time         | Otherwise you cannot tell what fixed (or broke) it                     |
| Note the timestamp of the incident | Every log query below is time-scoped                                   |
| Prefer read-only commands first    | `df`, `ps`, `journalctl` cannot make it worse                          |
| Know your init system              | `systemctl`/`journalctl` need systemd; containers usually have neither |
| Know your distro family            | `apt`/`syslog`/`ufw` vs. `dnf`/`messages`/`firewalld`                  |

### Package prerequisites

Several commands are **not** installed by default:

```bash
# Debian / Ubuntu
sudo apt install sysstat iotop-c lsof procps iproute2 dnsutils traceroute mtr-tiny atop inxi
sudo apt install needrestart debian-goodies   # which services still run old libraries (§4)

# RHEL / Rocky / AlmaLinux  (atop and inxi need EPEL; iotop is iotop-c on EL 10)
sudo dnf install sysstat iotop lsof procps-ng iproute bind-utils traceroute mtr
sudo dnf install epel-release && sudo dnf install atop inxi

# SLES 15/16  (mtr, perf, atop, inxi are NOT in the free SLE_BCI repo — see below)
sudo zypper install sysstat iotop lsof procps iproute2 bind-utils traceroute net-tools
# zypper ps -s needs no package — it is built into zypper (§4)
```

`sysstat` provides `mpstat`, `pidstat`, `iostat` and `sar`. On Debian,
historical collection must be enabled explicitly in `/etc/default/sysstat`
(`ENABLED="true"`).

### AlmaLinux 8 / 9 / 10 (and RHEL, Rocky, Oracle) — what differs

AlmaLinux is binary-compatible with RHEL, so every RHEL note in this guide
applies. But the three live majors differ enough that a command which works on
Alma 9 can be missing on 8 or gone on 10. Current as of writing: **8.10** (final
minor, maintenance to 2029-03-01), **9.8**, **10.2**.

| Area                 | Alma 8 (EL8)                 | Alma 9 (EL9)                             | Alma 10 (EL10)                                       |
| -------------------- | ---------------------------- | ---------------------------------------- | ---------------------------------------------------- |
| Kernel               | 4.18 (heavily backported)    | 5.14                                     | 6.12                                                 |
| cgroups              | **v1 by default**, v2 opt-in | v2                                       | **v2 only** — v1 is gone                             |
| PSI `/proc/pressure` | needs `psi=1`                | needs `psi=1`                            | needs `psi=1`                                        |
| Firewall             | firewalld (nft backend)      | firewalld; `iptables-nft` **deprecated** | firewalld/nft; iptables module **absent by default** |
| Flat logs            | rsyslog, `/var/log/messages` | rsyslog, `/var/log/messages`             | rsyslog, `/var/log/messages`                         |
| Package manager      | dnf 4 (`yum` = dnf)          | dnf 4                                    | dnf 4 — **not** dnf 5 (measured: 4.20.0)             |
| Network config       | ifcfg files                  | ifcfg deprecated → keyfiles              | keyfiles only (`nmcli`, `nmstatectl`)                |
| Frame pointers       | off                          | off                                      | on in Alma's own builds — verify (§18)               |
| CPU baseline         | x86-64-v2                    | x86-64-v2                                | v3 upstream; **Alma also ships a v2 build**          |

Confirm which cgroup version you are actually on before trusting anything in §2
or §12:

```bash
stat -fc %T /sys/fs/cgroup        # cgroup2fs = v2, tmpfs = v1
cat /etc/almalinux-release; uname -r
```

```text
cgroup2fs
AlmaLinux release 9.8 (Sapphire Caracal)
5.14.0-570.12.1.el9_6.x86_64
```

> 📝 **cgroup v1 on Alma 8 changes real behaviour**, not just paths: there are no
> `memory.pressure` / `cpu.pressure` files per unit, `MemoryMax=` maps to the
> older `memory.limit_in_bytes`, and container runtimes behave differently.
> Switch a host to v2 with
> `sudo grubby --update-kernel=ALL --args="systemd.unified_cgroup_hierarchy=1 psi=1"`
> and reboot — the same `grubby` line enables PSI, which is off by default
> across all three.
>
> 📝 **On Alma 10, do not reach for `iptables`.** The `ip_tables` kernel module
> is not part of the default kernel package set, so `modprobe ip_tables` fails
> out of the box even though userspace packages (`iptables-nft`,
> `iptables-services`, `iptables-utils`) still exist. Tools depending on it
> (older fail2ban/CSF setups, some Docker paths) break on a stock install. The
> legacy netfilter modules moved to the **`kernel-modules-extra`** package — the
> el10 iptables package even lists it as a weak dependency — so
> `dnf install kernel-modules-extra` plus `modprobe ip_tables` restores them.
> But that resurrects a deprecated path; treat it as a migration stopgap, not a
> design. `nft list ruleset` and `firewall-cmd` are the supported views — see
> §7.
>
> 📝 **AlmaLinux builds its 10 packages with frame pointers enabled** (upstream
> RHEL 10 does not), so `perf record -g` usually yields usable stacks for
> Alma-built binaries. Do not treat that as universal: EPEL, third-party repos,
> container images and statically linked software follow their own build flags,
> and a rebuilt or older package may differ. Verify on the box instead of
> assuming:
>
> ```bash
> rpm -E '%optflags' | tr ' ' '\n' | grep -i frame-pointer
> ```
>
> ```text
> -fno-omit-frame-pointer
> -mno-omit-leaf-frame-pointer
> ```
>
> No output (as on upstream RHEL 10) means the distro default omits frame
> pointers — use the §18 table's per-runtime fallbacks.
>
> If a machine refuses to boot the Alma 10 installer with an ISA error, it is
> the x86-64-v3 baseline. Alma publishes a separate **x86-64-v2** build for
> older CPUs (Nehalem/Bulldozer era) — but third-party and standard EPEL
> packages target v3, so that variant suits hosts living on the base package
> set.

### Package prerequisites on the EL family

The tool names differ from the Debian column in the table above:

```bash
sudo dnf install sysstat lsof procps-ng iproute bind-utils traceroute mtr \
     nvme-cli smartmontools nftables tuned
sudo dnf install iotop            # EL 8/9 — on EL 10 the package is iotop-c
sudo dnf install yum-utils dnf-plugins-core            # needs-restarting (§4) — BOTH, see §4
sudo dnf install bcc-tools bpftrace perf trace-cmd     # tracing/profiling (9/10; limited on 8)
sudo systemctl enable --now sysstat                    # historical sar data is NOT on by default

# atop and inxi are NOT in the EL default repos (8, 9 or 10) — they need EPEL:
sudo dnf install epel-release && sudo dnf install atop inxi
```

> `ufw` does not exist here — use `firewall-cmd`. `netstat` needs `net-tools`,
> which is not installed and is deprecated; use `ss`. `apt`-only names in this
> guide map across as follows — note that the I/O monitor is **not** one name
> for the whole family:
>
> | Debian / Ubuntu                                                                    | EL 8         | EL 9         | EL 10                                              | SLES 15/16                         |
> | ---------------------------------------------------------------------------------- | ------------ | ------------ | -------------------------------------------------- | ---------------------------------- |
> | `iotop-c`                                                                          | `iotop`      | `iotop`      | **`iotop-c`** — no `iotop` in EL10's default repos | `iotop`                            |
> | `bpfcc-tools`                                                                      | `bcc-tools`  | `bcc-tools`  | `bcc-tools`                                        | **not in SLE_BCI**                 |
> | `linux-perf` on Debian & Ubuntu 26.04; `linux-tools-generic` on Ubuntu 22.04/24.04 | `perf`       | `perf`       | `perf`                                             | **not in SLE_BCI**                 |
> | `dnsutils`                                                                         | `bind-utils` | `bind-utils` | `bind-utils`                                       | `bind-utils`                       |
> | `procps`                                                                           | `procps-ng`  | `procps-ng`  | `procps-ng`                                        | `procps` (16.0 also has `procps4`) |
> | `iproute2`                                                                         | `iproute`    | `iproute`    | `iproute`                                          | `iproute2`                         |
>
> ⚠️ **`dnf` on Alma 10 is DNF 4, not dnf5.** A stock AlmaLinux 10.2 ships
> `dnf-4.20.0`, with `/usr/bin/dnf` → `dnf-3` and `/usr/bin/dnf4` beside it;
> `dnf5` is in **none** of the default repos (baseos, appstream, crb, extras).
> dnf5 is the Fedora 41+ default, not EL10's. `dnf --version` on the box is the
> only answer worth trusting:
>
> ```bash
> dnf --version | head -1; readlink -f "$(command -v dnf)"; rpm -q dnf
> ```
>
> ```text
> 4.20.0
> /usr/bin/dnf-3
> dnf-4.20.0-22.el10_2.alma.1.noarch
> ```
>
> ⚠️ **`linux-perf` is not one answer across Ubuntu — it changes every LTS.**
> Measured:
>
> | Release      | `apt install linux-perf`                                    | Use                                          |
> | ------------ | ----------------------------------------------------------- | -------------------------------------------- |
> | Debian 12/13 | works — real package                                        | `linux-perf`                                 |
> | Ubuntu 22.04 | fails — name does not exist                                 | `linux-tools-common` + `linux-tools-generic` |
> | Ubuntu 24.04 | fails — **virtual** name only                               | `linux-tools-common` + `linux-tools-generic` |
> | Ubuntu 26.04 | works — real package again (`7.0.0-31.31`, `Source: linux`) | either                                       |
>
> `linux-tools-common` plus `linux-tools-generic` (or `linux-tools-$(uname -r)`
> for the running kernel) is installable on **all three** Ubuntu LTS releases,
> so it is the portable choice if you script this.
>
> 24.04 is the trap: `linux-perf` exists there as a virtual name, so a presence
> check passes while the install fails. `apt-cache show linux-perf` exits **0
> with empty output**, and `apt install linux-perf` then says "Package
> 'linux-perf' has no installation candidate". Test installability, not
> presence:
>
> ```bash
> apt-get -s install linux-perf > /dev/null 2>&1 \
>   && echo "linux-perf installable" || echo "use linux-tools-common + linux-tools-generic"
> ```

<!-- -->

> 💡 Minimal cloud images and containers ship almost none of these tools. The
> practical paths: bake the crisis tools into the base image, keep a debug
> sidecar image ready (`kubectl debug -it node/<name> --image=<your-toolbox>` on
> Kubernetes), or drive the container from the host with `nsenter` (§12) so the
> host's tools do the work.

### SLES 12 / 15 / 16 — what differs, and what is not verifiable

SUSE is a **hybrid** of the two naming schemes above, so neither column
transfers cleanly: it takes `iproute2` from the Debian side and `bind-utils`
from the EL side. Verified on SLE 15 SP7 and 16.0.

| Area                    | SLES 12 SP5                        | SLES 15 SP7         | SLES 16.0                  |
| ----------------------- | ---------------------------------- | ------------------- | -------------------------- |
| Package manager         | zypper 1.13                        | zypper 1.14         | zypper 1.14                |
| `VERSION_ID`            | `12.5`                             | `15.7`              | `16.0`                     |
| Process tools           | `procps`                           | `procps`            | `procps` **and** `procps4` |
| Container image         | `registry.suse.com/suse/sles12sp5` | `bci/bci-base:15.7` | `bci/bci-base:16.0`        |
| Free repo in that image | **none** — needs SUSEConnect       | `SLE_BCI`           | `SLE_BCI`                  |

> ⚠️ **Four tools this guide names are absent from the free `SLE_BCI` repo**:
> `mtr` (§6), `perf` (§18), `atop` and `inxi`, plus `bpftrace`/`bcc-tools`. They
> live behind subscription modules or the Package Hub, so a plain
> `zypper install mtr` fails on a stock SLES box. Add the module first, or use
> the alternatives already in this guide — `ss` and `traceroute` for §6,
> `trace-cmd` (which *is* in `SLE_BCI`) for tracing.
>
> `ufw` does not exist on SLES either — SLES 15/16 use `firewalld`, same as the
> EL family, so §7's `firewall-cmd` guidance applies unchanged.

<!-- -->

> 🚨 **No claim in this section about SLES 12 SP5 is machine-verified, and it
> cannot be from a container.** SLE 12 predates BCI: the
> `registry.suse.com/suse/sles12sp5` image ships **zero** repositories and
> refreshes `container-suseconnect-zypp` to nothing, so `zypper install` answers
> "Nothing can be installed" for every package. The matrix therefore carries
> SLES 12 as a **negative control** — it proves the gate notices a package
> manager with no repository behind it, which is a different failure from
> Alpine's "no package manager at all".
>
> To turn it into a real verification you need a **registered** system —
> SUSEConnect credentials in the container, or a subscribed VM. Until then,
> treat the SLES 12 column above as documented-but-unproven: the `VERSION_ID`
> and zypper version are measured, the package names are not.

### Verified against a container matrix — and what a container cannot verify

Everything §0 claims about **packaging** — the minor releases named above, which
package name gives you which tool, which names simply do not exist on a family —
is asserted by a gate, not left as prose that nobody re-checks:

```bash
bash scripts/test_troubleshooting_claims.sh                    # all thirteen rows
bash scripts/test_troubleshooting_claims.sh --only almalinux-10
```

It boots each image under Podman and runs three gates per image: `os-release`
(the minor matches what this section names), `pkg-names` (every package listed
above resolves **in the default repos**, and every name called absent really is
absent), and `bare-image` (the 💡 claim above — that minimal images ship almost
none of these tools).

| Label                 | Image               | Measured       | Gate      |
| --------------------- | ------------------- | -------------- | --------- |
| `debian-12`           | `debian:12`         | 12 (bookworm)  | pass      |
| `debian-13`           | `debian:13`         | 13 (trixie)    | pass      |
| `ubuntu-22-04`        | `ubuntu:22.04`      | 22.04.5 LTS    | pass      |
| `ubuntu-24-04`        | `ubuntu:24.04`      | 24.04.4 LTS    | pass      |
| `ubuntu-26-04`        | `ubuntu:26.04`      | 26.04.1 LTS    | pass      |
| `almalinux-8`         | `almalinux:8`       | **8.10**       | pass      |
| `almalinux-9`         | `almalinux:9`       | **9.8**        | pass      |
| `almalinux-10`        | `almalinux:10`      | **10.2**       | pass      |
| `sles-15`             | `bci/bci-base:15.7` | **15.7** (SP7) | pass      |
| `sles-16`             | `bci/bci-base:16.0` | **16.0**       | pass      |
| `alpine`              | `alpine:latest`     | 3.24           | **XFAIL** |
| `el-claims-on-debian` | `debian:13`         | 13 (trixie)    | **XFAIL** |
| `sles-12`             | `suse/sles12sp5`    | **12.5** (SP5) | **XFAIL** |

The last three rows are negative controls, not portability targets — `alpine`
has no package manager this guide covers, `el-claims-on-debian` resolves the
**EL** package names through `apt` so the name assertions have to bite, and
`sles-12` has zypper but no repository behind it. Each fails for a *different*
reason, which is the point: no package manager, wrong names, no repos. If any
ever passes, the gate stopped checking. That is also how the four packaging
errors listed in `references/distro-matrix.md` were found — each one was in a
command on this page that would have failed on a stock host.

> 🚨 **A container cannot answer a kernel question about the distro in the
> image.** It shares the host kernel. Under Podman on macOS, `almalinux:8`,
> `almalinux:9` and `debian:13` containers *all* report `cgroup2fs`, a populated
> `/proc/pressure` and a loaded `ip_tables` — because that is the container
> host's kernel talking, not the image. Those three readings **contradict** the
> AlmaLinux 8/9/10 table earlier in this section (Alma 8 is cgroup v1 by
> default; PSI needs `psi=1`; Alma 10 has no `ip_tables`), and the container is
> the one that is wrong about the distro.
>
> So that table's cgroup-version, PSI and `ip_tables` rows are **not**
> container-testable. The container gate measures them, prints them under a loud
> `env-limited` heading and never gates on them. If you "verify" them inside a
> container, you have measured your container host, not your distro. §2
> ("Per-service PSI on cgroup v2") and §12 ("Container limits and pressure")
> make the same point about reading cgroup and pressure files from inside a
> container.
>
> ✅ **They are verified — in a VM, where they can be.**
> `scripts/verify_kernel_claims_vagrant.sh` boots a real kernel per distro and
> asserts exactly these rows. Measured:
>
> | VM                 | Kernel       | cgroup                              | `/proc/pressure` | `modprobe ip_tables` |
> | ------------------ | ------------ | ----------------------------------- | ---------------- | -------------------- |
> | AlmaLinux 8.10     | 4.18.0-553   | **v1** (`tmpfs`, 12 v1 controllers) | absent           | succeeds             |
> | AlmaLinux 9.8      | 5.14.0-687   | v2 (`cgroup2fs`)                    | absent           | succeeds             |
> | AlmaLinux 10.2     | 6.12.0-211   | v2 (`cgroup2fs`)                    | absent           | **fails**            |
> | openSUSE Leap 15.6 | 6.4.0-150600 | v2 (`cgroup2fs`)                    | absent           | succeeds (preloaded) |
>
> Every row above matches this section's table. PSI is off on all four for the
> reason §2 gives — `CONFIG_PSI=y` with **`CONFIG_PSI_DEFAULT_DISABLED=y`**, so
> it is compiled in and waiting for `psi=1`. And `modprobe ip_tables` failing on
> 10.2 while succeeding on 8.10 and 9.8 is the EL10 claim above, confirmed
> rather than asserted.
>
> ⚠️ Leap 15.6 stands in for SLES because **no official SUSE Vagrant box
> exists**. It is evidence about kernel defaults only — Leap resolves packages
> SLES gates behind subscription modules — and it is one service pack below the
> SLES 15 SP7 the container matrix measures.

<!-- -->

> 📝 **A third lane, because §3 and §23 need real block devices.** A container
> has no storage stack to inspect, and the kernel lane above boots a single disk
> — so every `pvs`, `mdadm`, `cryptsetup`, `btrfs` and `nilfs-tune` example on
> this page was documented but never once executed. A two-disk rig closes that
> gap: `vagrant/harness/` provisions Debian 13 with ext4, XFS, btrfs and nilfs2
> (carrying `/var/log`) layered over RAID1 + LVM, plus a LUKS container, and
> `scripts/test_guide_commands.sh` then runs every command on this page against
> it.
>
> ```bash
> ( cd vagrant/harness && vagrant up )       # build the two-disk rig
> sudo bash scripts/test_guide_commands.sh   # run all 257 documented commands
> ```
>
> The same runner drives the SSH guide from `scripts/manifests/ssh.txt` via
> `--manifest`, so a new guide costs a data file rather than a second copy of
> the harness.
>
> Measured on that rig — **206 of 257 commands run clean**:
>
> | Outcome                | Count | What it means                                                     |
> | ---------------------- | ----- | ----------------------------------------------------------------- |
> | ✅ ran, exit 0         | 206   |                                                                   |
> | skipped as destructive | 28    | documented but deliberately never run (`mkfs`, `fsck`, `balance`) |
> | ❌ not installed here  | 10    | see the EL and SUSE lanes below — most of these now run elsewhere |
> | non-zero exit          | 8     | limits of the VM, not of the command — see below                  |
> | needs a terminal       | 5     | interactive (`top`, `watch`)                                      |
>
> 📝 **"Not installed here" was doing too much work.** An earlier revision of
> this table read 17, described as "EL/SUSE-only or ZFS tools — absent on Debian
> by definition". Eight of those were installable all along and failed for a
> reason in the harness rather than in Debian: the provisioner installs
> `systemd-resolved` (because §6 documents `resolvectl`), which takes over
> `/etc/resolv.conf` with the stub resolver on a box that is not
> networkd-managed — so DNS died mid-install and every later package silently
> failed to download. `apt-get -s install` still answered "installable", because
> simulation reads the cached lists and never fetches. The rig now captures the
> upstream resolver before installing, repairs it afterwards, and retries
> anything not installed, so a name that failed on DNS is no longer filed as an
> unavailable package.
>
> The genuinely EL- and SUSE-native commands are not written off either — they
> run where they exist, driven by the same runner:
>
> ```bash
> podman run --rm -v "$PWD:/repo:ro" almalinux:10 \
>   bash /repo/scripts/test_guide_commands.sh --manifest /repo/scripts/manifests/el.txt
> podman run --rm -v "$PWD:/repo:ro" registry.suse.com/bci/bci-base:16.0 \
>   bash /repo/scripts/test_guide_commands.sh --manifest /repo/scripts/manifests/suse.txt
> ```
>
> | Lane                               | Rows | Result                                                                                                                                           |
> | ---------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
> | `el.txt` on `almalinux:10`         | 13   | 10 clean, **0 missing** — `dnf`, `rpm`, `needs-restarting`, `grubby`, `lsinitrd`, `sestatus`, `getenforce`, `tuned-adm`, `firewall-cmd`, `lastb` |
> | `suse.txt` on `opensuse/leap:15.6` | 4    | 2 clean, **0 missing** — `zypper ps -s` and `crictl`                                                                                             |
> | `ubuntu.txt` on the ZFS VM         | 8    | 7 clean, **0 missing** — every §23 ZFS row, including a real `zpool scrub`                                                                       |
>
> ⚠️ **The ZFS lane is a VM, and that is the whole point.** Installing
> `zfsutils` in a *container* produces the binaries, so the count reads
> `missing=0` — and then all seven commands fail with `failed to open /dev/zfs`,
> because a container has no kernel module. That is a lane which reports a
> comfortable number while measuring nothing, so `vagrant/ubuntu/` boots a
> kernel and its provisioner refuses to continue if the module does not load.
> Measured there: `zfs 2.2.2`, a file-backed **mirror** pool with one lz4
> dataset — a mirror because §23's example shows a `mirror-0` vdev, which
> `zpool status -v` prints only for a real one.
>
> 📝 The EL and SUSE lanes are containers, so they have no running systemd: rows
> needing a live daemon (`firewall-cmd --list-all`, `tuned-adm active`,
> `crictl ps -a` with no CRI runtime) report the daemon absent rather than
> returning clean. The binary being present is still what the Debian rig could
> not show at all.
>
> 📝 `crictl` took five images to place honestly. It is packaged by neither
> Debian 13, Ubuntu 24.04, AlmaLinux 10 + EPEL, nor the free SLE_BCI repo
> (`zypper se cri-tools` there finds nothing) — the same subscription-module
> split this section already records for `mtr`, `perf`, `atop` and `inxi`.
> openSUSE Leap has it, so that is where the row runs; read it as evidence about
> the SUSE **ecosystem** rather than about what a subscribed SLES ships. Alpine
> packages it too and is deliberately **not** used: Alpine is this matrix's
> negative control, and turning a red row green with an unsupported distro would
> be gaming the number rather than measuring it.
>
> ⚠️ **Three things this rig does *not* establish**, stated here rather than
> left for a reader to discover:
>
> - **LUKS is verified on a loop device, not on the RAID/LVM stack.** The four
>   LVs consume every extent of the 2 GiB array (`vg_free` = 0), and a fourth
>   partition is impossible while p1 is mounted and p2/p3 are live RAID members
>   — `sfdisk` refuses to repartition a busy disk. So
>   `cryptsetup status cryptdata` and its output shape are real, but the
>   LUKS-on-LVM-on-RAID *layering* in §3's example is not exercised.
> - **ZFS is absent entirely.** `zpool` and `zfs` are two of the 17: Debian
>   ships them only through contrib + DKMS. §23's ZFS figures were measured
>   separately on Ubuntu 24.04.
> - **The 10 non-zero results are the environment, not the commands** — no SMART
>   on a virtual disk (`smartctl` exits 4), no EFI variables for `mokutil`, no
>   `/var/log/messages` on a journald-only Debian 13, and no OOM in the last
>   hour for `journalctl -k -g` to match.

### Troubleshooting flow

1. **Identify the problem** — what is not working, exact error text, when did it
   start?
2. **Check system status** — is the host up, is load or latency abnormal?
3. **Check resources** — CPU, memory, disk, inodes, file descriptors exhausted?
4. **Check services** — is the required unit running and healthy?
5. **Check logs** — errors or warnings around the incident timestamp?
6. **Check configuration** — what changed recently? Any misconfiguration?
7. **Check network** — link, address, route, DNS, port reachable?
8. **Check security** — permissions, firewall, SELinux/AppArmor denials?
9. **Root cause found and resolved** — document, monitor, improve.

## 1. System health — quick checks

### `uptime`

Uptime and 1/5/15-minute load averages.

```text
 19:40:18 up 12 days,  3:04,  2 users,  load average: 0.42, 0.68, 0.71
```

> Compare the load average against `nproc`. A load of 4.0 is idle on 16 cores
> and critical on 2. Load counts processes in **D state** (uninterruptible I/O)
> as well, so high load with low CPU usually means disk or NFS trouble.

### `nproc` and `cat /proc/loadavg`

Core count and raw load values — the denominator for the line above.

```text
8
0.42 0.68 0.71 2/438 21507
```

### `hostnamectl`

Hostname, machine ID, virtualisation, OS and kernel in one view.

```text
 Static hostname: web01
       Icon name: computer-vm
         Chassis: vm 🖴
      Machine ID: 4d1c0a1f9f2c4d8fa0c6e0a1b2c3d4e5
         Boot ID: 9f1e2d3c4b5a6978a1b2c3d4e5f60718
  Virtualization: kvm
Operating System: Debian GNU/Linux 13 (trixie)
          Kernel: Linux 6.12.48-amd64
    Architecture: x86-64
```

> Fails inside non-systemd containers with `Failed to connect to bus`. Use
> `cat /etc/os-release; uname -a` there.

### `date` / `timedatectl`

System time, time zone and clock synchronisation state. Clock skew breaks TLS,
Kerberos, backups and log correlation.

```text
Wed Aug 19 19:40:18 UTC 2026
```

```text
               Local time: Wed 2026-08-19 19:40:18 UTC
           Universal time: Wed 2026-08-19 19:40:18 UTC
                 RTC time: Wed 2026-08-19 19:40:17
                Time zone: Etc/UTC (UTC, +0000)
System clock synchronized: yes
              NTP service: active
```

> Add `chronyc sources -v` or `timedatectl show-timesync --all` when
> synchronisation is `no`.

### `who -r` ⚠️ legacy

Prints the SysV runlevel from `utmp`.

```text
         run-level 5  2026-08-07 16:36
```

> 💡 **Better on systemd:** `systemctl get-default` (target) and
> `systemctl is-system-running` (state: `running`, `degraded`, `starting`,
> `maintenance`). `degraded` means at least one unit failed — check
> `systemctl --failed` immediately.

```text
graphical.target
degraded
```

### `w`

Logged-in users, their origin, idle time and current command.

```text
 19:40:18 up 12 days,  3:04,  2 users,  load average: 0.42, 0.68, 0.71
USER     TTY      FROM             LOGIN@   IDLE   JCPU   PCPU WHAT
alice    pts/0    10.0.3.17        18:02    1:12m  0.04s  0.04s -bash
bob      pts/1    10.0.3.42        19:38    2.00s  0.11s  0.02s w
```

### `last reboot` ⚠️ increasingly unreliable

Reboot history from `/var/log/wtmp`.

```text
reboot   system boot  6.12.48-amd64    Fri Aug  7 16:36   still running
reboot   system boot  6.12.44-amd64    Tue Jul 22 09:14 - 16:35 (16+07:21)

wtmp begins Fri Apr 10 02:20:03 2026
```

> `wtmp`/`utmp` support was dropped in systemd 257 and util-linux 2.40, so on
> Debian 13 and similar releases this list can be empty. **Use instead:**
> `uptime -s` (boot timestamp) or `journalctl --list-boots`.

```text
2026-08-07 16:36:41
```

```text
IDX BOOT ID                          FIRST ENTRY                 LAST ENTRY
 -2 3a9c1e...                        Tue 2026-07-22 09:14:02 UTC Tue 2026-07-22 16:35:58 UTC
 -1 7b2d40...                        Wed 2026-07-23 08:01:11 UTC Thu 2026-08-07 16:35:12 UTC
  0 9f1e2d...                        Fri 2026-08-07 16:36:41 UTC Wed 2026-08-19 19:40:18 UTC
```

### `dmesg -T | tail`

Kernel ring buffer — hardware errors, OOM kills, filesystem remounts, link
flaps.

```text
[Wed Aug 19 18:22:04 2026] EXT4-fs (vda1): mounted filesystem with ordered data mode
[Wed Aug 19 19:03:51 2026] Out of memory: Killed process 3187 (java) total-vm:4821932kB, anon-rss:3901244kB
[Wed Aug 19 19:12:07 2026] e1000e 0000:00:1f.6 eno1: NIC Link is Down
```

> A bare `dmesg | tail` prints raw seconds-since-boot; `-T` gives wall-clock
> time. Debian/Ubuntu set `kernel.dmesg_restrict=1`, so unprivileged users get
> `dmesg: read kernel buffer failed: Operation not permitted` — use
> `sudo dmesg -T` or `journalctl -k`.

## 2. CPU and memory

### `top`

Live process view. `1` = per-core, `M` = sort by memory, `P` = by CPU, `e` =
unit toggle.

```text
top - 19:41:02 up 12 days,  3:05,  2 users,  load average: 0.42, 0.68, 0.71
Tasks: 198 total,   2 running, 196 sleeping,   0 stopped,   0 zombie
%Cpu(s):  7.3 us,  2.1 sy,  0.0 ni, 88.9 id,  1.4 wa,  0.0 hi,  0.3 si,  0.0 st
MiB Mem :   7936.0 total,   1102.4 free,   4281.9 used,   2551.7 buff/cache
MiB Swap:   2048.0 total,   1997.2 free,     50.8 used.   3298.1 avail Mem

    PID USER      PR  NI    VIRT    RES    SHR S  %CPU  %MEM     TIME+ COMMAND
   3187 tomcat    20   0 4821932 891244  18220 S  62.3  11.0  418:22.71 java
    830 www-data  20   0  152344  12088   6604 S   1.7   0.1    3:11.02 nginx
```

> `%Cpu(s)` fields worth knowing: **wa** = waiting on I/O, **st** = steal
> (hypervisor took the CPU — a VM sizing problem, not yours), **si** = softirq
> (often network interrupt load). `htop` is the interactive alternative; add
> `-d 10` to slow refresh on busy boxes.

### `mpstat -P ALL 1`

Per-core utilisation. Reveals a single saturated core hidden behind a low
average.

```text
Linux 6.12.48-amd64 (web01)   19.08.2026   _x86_64_   (8 CPU)

19:41:10     CPU    %usr   %nice    %sys %iowait    %irq   %soft  %steal  %idle
19:41:11     all    7.12    0.00    2.01    1.38    0.00    0.25    0.00   89.24
19:41:11       0   98.02    0.00    1.98    0.00    0.00    0.00    0.00    0.00
19:41:11       1    1.01    0.00    0.00    0.00    0.00    0.00    0.00   98.99
```

### `pidstat 1`

Per-process CPU over time — steadier than one `top` snapshot. Useful variants:
`pidstat -d 1` (disk I/O per process), `pidstat -r 1` (memory / page faults),
`pidstat -w 1` (context switches).

```text
19:41:20      UID       PID    %usr %system  %guest   %wait    %CPU   CPU  Command
19:41:21     1001      3187   58.00    4.00    0.00    0.00   62.00     0  java
19:41:21       33       830    1.00    0.00    0.00    0.00    1.00     3  nginx
```

### `free -h`

Memory usage. Read the **available** column, not `free`.

```text
               total        used        free      shared  buff/cache   available
Mem:           7.8Gi       4.2Gi       1.1Gi       112Mi       2.5Gi       3.2Gi
Swap:          2.0Gi        50Mi       1.9Gi
```

> Large `buff/cache` is healthy — the kernel caches files and releases the
> memory on demand. Alarm signals: `available` near zero, or swap **used**
> climbing while `si/so` in `vmstat` stay non-zero (active swapping, not just
> parked pages).

### `vmstat 1`

System-wide memory, swap, I/O and CPU per second.

```text
procs -----------memory---------- ---swap-- -----io---- -system-- -------cpu-------
 r  b   swpd   free   buff  cache   si   so    bi    bo   in   cs us sy id wa st
 1  0  52016 1128432 141160 2612040    0    0    12     8  716  1902  7  2 89  2  0
 2  1  52016 1121088 141160 2613112    0    0  4096   184 1204  3311 11  3 78  8  0
```

> Ignore the first line — it is an average since boot. Watch **r** (runnable >
> cores = CPU saturation), **b** (blocked on I/O), **si/so** (swap in/out ≠ 0 =
> memory pressure), **wa** (I/O wait).

### `ps aux --sort=-%cpu | head`

Top CPU consumers, one snapshot.

```text
USER       PID %CPU %MEM    VSZ   RSS TTY      STAT START   TIME COMMAND
tomcat    3187 62.3 11.0 4821932 891244 ?      Sl   Aug07 418:22 /usr/bin/java -Xmx4g -jar app.jar
root      1122  4.1  0.3 712004  28112 ?       Ssl  Aug07  31:05 /usr/bin/containerd
```

### `ps aux --sort=-%mem | head`

Top memory consumers (RSS in KiB).

```text
USER       PID %CPU %MEM    VSZ   RSS TTY      STAT START   TIME COMMAND
tomcat    3187 62.3 11.0 4821932 891244 ?      Sl   Aug07 418:22 /usr/bin/java -Xmx4g -jar app.jar
postgres  1470  0.6  6.4 2410880 518104 ?      Ss   Aug07  12:44 postgres: checkpointer
```

> More readable for reports:
> `ps -eo pid,ppid,user,%cpu,%mem,rss,etime,stat,cmd --sort=-%mem | head`.
> `STAT` codes: `D` uninterruptible I/O, `Z` zombie, `T` stopped, `R` running,
> `S` sleeping.

### `pmap -x <PID>` — where one process's memory went

Breaks RSS down by mapping: heap, stack, each shared library, each mapped file.
The fastest way to tell a heap leak from a runaway mmap or a pile of loaded
libraries.

```bash
pmap -x $(pgrep -o nginx) | tail -5
pmap -X $(pgrep -o nginx) | head        # more columns, incl. per-mapping RSS/PSS
grep -E '^(Rss|Pss|Private_Dirty)' /proc/$(pgrep -o nginx)/smaps_rollup
```

```text
Address           Kbytes     RSS   Dirty Mode  Mapping
00007f2a1c000000  132096  118204  118204 rw---   [ anon ]
00007f2a24021000    8192    4102       0 r-x-- libc.so.6
---------------- ------- ------- -------
total kB          891244  412008  388102
```

> `[ anon ]` growing over successive samples is the heap — an application leak.
> `Private_Dirty` in `smaps_rollup` is the memory that would actually be freed
> if the process exited, which is the number to compare across samples.

### `watch` — turn any snapshot command into a live view

```bash
watch -n1 'ps aux --sort=-%cpu | head'
watch -d -n1 'ss -s'                    # -d highlights what changed since the last refresh
watch -n5 -d 'grep . /proc/pressure/*'
watch -n1 -d 'cat /proc/net/dev'
```

> `-d` is what makes it a diagnostic rather than a wall of text: only the
> changing numbers are highlighted. `watch` needs a terminal — it will not run
> in a script or a CI job.

### Pressure Stall Information (PSI) — a direct saturation signal

PSI measures the **time tasks were stalled waiting for a resource**, which is
exactly the "saturation" term of the USE Method (§14) and something no
utilisation percentage can express. On cgroup v2 systems it is often the
earliest *usable* warning of resource starvation, typically rising well before
an OOM kill or user-visible latency — though the lead time depends entirely on
how fast the pressure builds; a sudden allocation storm can outrun any
early-warning metric.

```bash
cat /proc/pressure/cpu             # run-queue starvation
cat /proc/pressure/io              # storage stalls
cat /proc/pressure/memory          # reclaim/thrash stalls, long before an OOM kill
grep . /proc/pressure/*            # all three at once
```

```text
/proc/pressure/cpu:some avg10=1.42 avg60=0.98 avg300=0.31 total=41029183
/proc/pressure/io:some avg10=18.02 avg60=12.44 avg300=8.91 total=910294412
/proc/pressure/io:full avg10=14.77 avg60=10.02 avg300=7.13 total=712004221
/proc/pressure/memory:some avg10=0.00 avg60=0.12 avg300=0.31 total=41029183
```

Reading it:

- **some** — at least one task was stalled on this resource (the sensitive early
  signal)
- **full** — *every* runnable task was stalled, i.e. the machine did nothing
  useful
- **avg10/60/300** — percentage of wall-clock time stalled over the last 10 s,
  60 s, 300 s
- `/proc/pressure/cpu` has no `full` line by definition — a stalled CPU still
  runs something

Per-service PSI on cgroup v2 narrows it to the culprit without guessing:

```bash
stat -fc %T /sys/fs/cgroup          # must print cgroup2fs; tmpfs = cgroup v1, no per-unit PSI
cat /sys/fs/cgroup/system.slice/nginx.service/{cpu,io,memory}.pressure

# rank every service by 10-second memory stall
for f in /sys/fs/cgroup/system.slice/*/memory.pressure; do
  awk -v u="$(basename "$(dirname "$f")")" \
      '/^some/{split($2,a,"="); printf "%6.2f  %s\n", a[2], u}' "$f"
done | sort -rn | head
```

```text
cgroup2fs
```

```text
some avg10=0.00 avg60=0.00 avg300=0.00 total=0
some avg10=22.31 avg60=17.84 avg300=9.02 total=118204331
some avg10=41.09 avg60=33.12 avg300=21.44 total=402118904
```

```text
 41.09  mysql.service
  3.21  nginx.service
  0.00  cron.service
```

> `systemd-cgtop` cannot sort by pressure — its ordering flags are `-p` (path),
> `-t` (tasks), `-c`, `-m`, `-i`, and `-P` means "count userspace processes
> instead of tasks", not "pressure". Use the loop above, or `systemd-cgtop -m`
> for plain memory usage. Accounting caveat: `systemd-cgtop` shows incomplete
> data unless `MemoryAccounting=1` and `IOAccounting=1` are set for the units;
> the `*.pressure` files are always accurate.

<!-- -->

> ⚠️ ~20% sustained `memory.pressure` is a rough heuristic, not a hard threshold
> — weigh the `avg60`/`avg300` values over an `avg10` spike, and calibrate
> against the workload's own latency. A unit living at that level is thrashing
> its reclaim path and is a strong OOM candidate: raise `MemoryMax`/`MemoryHigh`
> or fix the leak before the kill, not after it. `io.pressure` climbing while
> `%util` looks fine is the standard NVMe/RAID case where `%util` lies (§3).

#### If `/proc/pressure` does not exist

Do not assume PSI is available — verify it, because a compiled-in feature can
still be off:

```bash
ls /proc/pressure/ || echo "PSI unavailable"
grep CONFIG_PSI /boot/config-$(uname -r)      # or: zgrep CONFIG_PSI /proc/config.gz
```

```text
cat: /proc/pressure/cpu: No such file or directory
```

```text
CONFIG_PSI=y
CONFIG_PSI_DEFAULT_DISABLED=y
```

> That pair is the common trap, and it is what the container this guide was
> tested in reports: PSI **is** compiled in, but `CONFIG_PSI_DEFAULT_DISABLED=y`
> keeps it off until the kernel is booted with `psi=1`. Add it to
> `GRUB_CMDLINE_LINUX_DEFAULT` and run `update-grub`. Debian and Ubuntu ship it
> disabled-by-default this way. **AlmaLinux/RHEL 8, 9 and 10 all require `psi=1`
> as well** — set it with `sudo grubby --update-kernel=ALL --args="psi=1"` and
> reboot. On Alma 8 add `systemd.unified_cgroup_hierarchy=1` in the same
> command, or the per-unit `*.pressure` files will still be absent because the
> host is on cgroup v1. Kernel ≥ 4.20 is required either way.
>
> Inside a Docker/Podman container this matters twice over: depending on how the
> runtime mounts `/proc`, `/proc/pressure/*` may report **host-wide** stalls,
> which look alarming and have nothing to do with your container. Read the
> cgroup files for anything container-scoped:
>
> ```bash
> cat /sys/fs/cgroup/memory.pressure     # inside the container: its own cgroup
> cat /sys/fs/cgroup/cpu.pressure /sys/fs/cgroup/io.pressure
> ```
>
> With a private cgroup namespace the container's own cgroup appears at the
> `/sys/fs/cgroup` root, so these paths work unchanged inside the container —
> provided the host runs cgroup v2.

### OOM forensics

```bash
journalctl -k -g "out of memory" --since "1 hour ago"   # -g is case-insensitive for lowercase patterns
journalctl -u nginx -g 'oom|Killed'
systemd-cgtop                      # resource usage per service/slice
```

```text
Aug 19 19:03:51 web01 kernel: Out of memory: Killed process 3187 (java) total-vm:4821932kB, anon-rss:3901244kB
Aug 19 19:03:51 web01 systemd[1]: nginx.service: A process of this unit has been killed by the OOM killer.
```

> The kernel line names the process it killed and its RSS at the time; the
> systemd line names the **unit** it belonged to. If the victim is not the
> culprit — a small process killed because something else exhausted the machine
> — rank by `memory.pressure` above, or set `OOMPolicy=` / `MemoryMax=` on the
> real offender so the kernel picks it next time.

## 3. Disk and I/O

### `df -h`

Filesystem usage in human-readable units.

```text
Filesystem      Size  Used Avail Use% Mounted on
udev            3.9G     0  3.9G   0% /dev
tmpfs           794M  1.1M  793M   1% /run
/dev/vda1        49G   46G  1.1G  98% /
/dev/vdb1       197G   88G  100G  47% /var/lib/docker
tmpfs           3.9G     0  3.9G   0% /dev/shm
```

> Add `-x tmpfs -x devtmpfs` to hide virtual filesystems. `-T` shows the
> filesystem type.

### `df -i`

Inode usage. A filesystem can be **100% full with plenty of free bytes** if a
directory is flooded with small files (mail spools, session files, cache
directories). Whether inodes can be *added* is filesystem-specific: ext4's count
is fixed when the filesystem is created; XFS allocates them dynamically while
space (and `imaxpct`) allows; Btrfs has no static inode table at all.

```text
Filesystem      Inodes  IUsed  IFree IUse% Mounted on
/dev/vda1      3211264 3211264      0  100% /
/dev/vdb1     13107200  481022 12626178   4% /var/lib/docker
```

### `du -xh --max-depth=1 / | sort -h`

Largest directories on **one** filesystem.

```text
25M	/tmp
201M	/var
924M	/opt
2.9G	/home
4.7G	/usr
8.6G	/
```

> A bare `du -sh /*` descends into `/proc`, `/sys` and every mounted NFS/CIFS
> share, which is slow and produces misleading totals. `-x` stays on one device;
> `--max-depth=1` lets you walk down level by level. Fastest on XFS/ext4 with
> quotas enabled: `xfs_quota` / `repquota`. To characterise the device itself
> rather than find what filled it, see §20 (`fio`).

### `ncdu -x /` and `duf` — faster, quieter alternatives

For any investigation deeper than one level, `ncdu` beats a chain of `du` calls:
it scans once, then lets you navigate the tree interactively and delete from
inside it. `duf` replaces `df` with a grouped, colour-coded view that hides
pseudo-filesystems by default.

```bash
sudo apt install ncdu duf          # or: sudo dnf install ncdu duf
ncdu -x /                          # -x = stay on one filesystem
ncdu -x -o /tmp/scan.json /var     # scan once on a busy box, browse the dump later
ncdu -f /tmp/scan.json
duf
duf --only local                   # skip tmpfs, overlay, network mounts
```

```text
--- /var ----------------------------------------------------
   88.1 GiB [##########] /lib
    4.1 GiB [          ] /log
  612.0 MiB [          ] /cache
```

```text
╭──────────────────────────────────────────────────────────╮
│ 2 local devices                                          │
├────────────┬────────┬────────┬───────┬──────────────────┤
│ MOUNTED ON │   SIZE │   USED │ AVAIL │ USE%             │
├────────────┼────────┼────────┼───────┼──────────────────┤
│ /          │  49.0G │  46.0G │  1.1G │ [#########..] 94 │
│ /var/lib/… │ 197.0G │  88.0G │ 100G  │ [####.......] 47 │
╰────────────┴────────┴────────┴───────┴──────────────────╯
```

> Scanning a large filesystem still costs I/O — on an already-struggling host
> use `ncdu -o` to write the scan to a file once, then browse the dump instead
> of re-scanning.

### `lsblk -f`

Block devices, filesystem type, label, UUID and mountpoint.

```text
NAME   FSTYPE FSVER LABEL UUID                                 FSAVAIL FSUSE% MOUNTPOINTS
vda
├─vda1 ext4   1.0   root  3f1b8c2e-9a44-4c7d-9f31-1a2b3c4d5e6f    1.1G    94% /
└─vda2 swap   1           7c9e1d2a-4b5f-4a1c-8d3e-2f4a6b8c0d1e                [SWAP]
vdb
└─vdb1 xfs          data  b4e2a1c7-3d5f-4e9a-8b2c-6d7e8f901a2b     100G    45% /var/lib/docker
```

> Useful columns: `lsblk -o NAME,SIZE,ROTA,SCHED,MODEL,MOUNTPOINTS` (`ROTA=0`
> means SSD). `blkid` prints the same UUIDs in `/etc/fstab` syntax.

### `findmnt`

Mount tree with the actual mount options — the fastest way to spot a filesystem
that the kernel remounted **read-only** after an I/O error.

```text
TARGET  SOURCE    FSTYPE OPTIONS
/       /dev/vda1 ext4   rw,relatime,errors=remount-ro
/var/lib/docker
        /dev/vdb1 xfs    ro,relatime,attr2,inode64        <-- read-only!
```

```bash
findmnt -t ext4,xfs,btrfs        # only real filesystems
findmnt --verify --verbose       # validate /etc/fstab before rebooting
mount | grep ' ro,'              # quick read-only check
```

### The storage stack: LVM, RAID, LUKS

`lsblk -f` shows the tree, but each layer has its own status command — and "disk
full" or a failed boot often turns out to be one layer below the filesystem.

```bash
lsblk -o NAME,SIZE,TYPE,FSTYPE,MOUNTPOINTS
sudo pvs; sudo vgs; sudo lvs           # LVM: physical / volume group / logical volumes
sudo vgs -o +vg_free                   # is there room left to extend?
sudo lvextend -L +10G -r /dev/vg0/data # extend LV and resize the filesystem in one step
sudo dmsetup ls --tree                 # device-mapper hierarchy, incl. LUKS and multipath
cat /proc/mdstat                       # RAID at a glance — no root needed
sudo mdadm --detail /dev/md0
sudo cryptsetup status cryptdata       # LUKS: takes the MAPPER NAME, not a device path
sudo cryptsetup luksDump /dev/vdb1
```

```text
  PV         VG  Fmt  Attr PSize   PFree
  /dev/vdb1  vg0 lvm2 a--  200.00g 12.00g
  LV    VG  Attr       LSize   Pool Origin Data%
  data  vg0 -wi-ao--- 188.00g
```

```text
Personalities : [raid1]
md0 : active raid1 vdb1[0] vdc1[2](F)
      209584128 blocks super 1.2 [2/1] [U_]
```

> `[U_]` with an `(F)` marks a **degraded array** — one member has failed and
> there is no redundancy left. Replace it before touching anything else.
> `cryptsetup status /dev/mapper/*` (as it is often written) breaks: the command
> takes a single mapper *name*, so a glob matching several devices errors out.
> Loop instead:
> `for m in /dev/mapper/*; do sudo cryptsetup status "$(basename "$m")"; done`.
> A thin pool at `Data% 100` freezes every volume on it — check `lvs` before
> blaming the filesystem.

### Btrfs, ZFS and nilfs2 — `df` lies on all three

None of them reports free space the way `df` assumes: Btrfs ignores metadata
allocation and RAID profiles, ZFS ignores compression, snapshots and
reservations, and nilfs2 counts checkpoint blocks the cleaner has not reclaimed
yet. The quick commands are below;
[§23](#23-filesystems-with-their-own-rules--btrfs-zfs-and-nilfs2) covers each
filesystem's own accounting, consistency model and repair story — including why
`btrfs check`, `zpool import -F` and a nilfs2 checkpoint rollback are not
interchangeable.

```bash
# ⚠️ These take a btrfs MOUNT POINT.  `/` is right only where the root itself is
# btrfs — the SLES/openSUSE default — and exits 1 with "not a btrfs filesystem"
# on a Debian/Ubuntu/EL root.  Substitute your btrfs mount point.
sudo btrfs filesystem usage /               # the honest view: data vs metadata vs unallocated
sudo btrfs filesystem df /                  # allocation by chunk type
sudo btrfs device stats /                   # per-device I/O error counters, online
sudo btrfs scrub start -B /                 # verify checksums (foreground)
```

```text
Overall:
    Device size:                 200.00GiB
    Device allocated:            188.02GiB
    Free (estimated):              9.98GiB      (min: 9.98GiB)
Metadata,DUP: Size:3.00GiB, Used:2.41GiB (80.33%)
```

```text
[/dev/vdb1].write_io_errs    0
[/dev/vdb1].corruption_errs  12
```

> ⚠️ Non-zero `corruption_errs` means checksums failed — the disk is returning
> bad data. "No space left on device" with free bytes in `df` is the Btrfs
> classic: metadata is full while data has room.
> `btrfs balance start -dusage=50 /` reclaims it.

```bash
zpool status -v                             # pool health, errors, resilver progress
zpool list; zfs list -o space
zfs get compressratio,quota,reservation <dataset>
```

```text
  pool: tank
 state: DEGRADED
status: One or more devices has been taken offline by the administrator.
	NAME        STATE     READ WRITE CKSUM
	  mirror-0  DEGRADED     0     0     0
	    vdb     ONLINE       0     0     0
	    vdc     OFFLINE      0     0     0
```

> ZFS is outside the Debian/EL default install (Proxmox, Ubuntu with
> `zfsutils-linux`, TrueNAS), but if it is there, `zpool status` is the first
> command — not `df`.

### NFS mounts — the usual cause of "high load, low CPU"

A hung NFS server puts every process touching the mount into uninterruptible `D`
state, which inflates load average while the CPU sits idle. It also makes `df`
itself hang.

```bash
findmnt -t nfs,nfs4                         # NFS mounts only — never hangs
nfsstat -m                                  # mount options actually negotiated
df -h -x nfs -x nfs4                        # local filesystems only, so df cannot hang
ps -eo state,pid,wchan:20,cmd | awk '$1=="D"'
```

```text
TARGET     SOURCE                FSTYPE OPTIONS
/mnt/data  nfs01:/export/data    nfs4   rw,relatime,vers=4.2,hard,proto=tcp,timeo=600
```

> ℹ️ `hard` (the default and the right choice for data integrity) means I/O
> retries forever — that is why the process never returns. `soft` returns errors
> instead and risks silent corruption. Add `_netdev` in `/etc/fstab`, and be
> aware that a `hard` mount to a dead server can block shutdown. Server-side
> reachability from the client (§6): `rpcinfo -p <server>` and
> `showmount -e <server>` — both rely on rpcbind/mountd, so on a pure NFSv4
> server they may return nothing even though the export works; test the mount
> itself with `mount -t nfs4 -o vers=4.2 <server>:/export /mnt/test`. Recovering
> a hung mount without a reboot: `sudo umount -f -l /mnt/data` (lazy detach).

### `iostat -xz 1`

Per-device I/O. `-x` extended, `-z` hides idle devices.

```text
Device  r/s     rkB/s  w/s     wkB/s  r_await  w_await  aqu-sz  %util
vda     12.00   480.0  310.00  8420.0    0.42    28.71    9.12   99.60
vdb      0.00     0.0    4.00    128.0    0.00     1.02    0.01    2.10
```

> `-z` suppresses devices with no activity in the interval, so a device you
> expected and cannot find in the output is simply idle — drop `-z` to confirm
> rather than assuming the tool missed it. `%util` near 100 with high `w_await`
> = the device is the bottleneck. On NVMe and RAID, `%util` is unreliable
> (parallel queues) — trust `await` and `aqu-sz` instead. Historical data:
> `sar -d -p 1 3` or `sar -d -f /var/log/sysstat/sa19`.

### `iotop -o` (root)

Processes currently doing I/O. `-o` hides idle ones, `-a` accumulates, `-b -n 3`
for logging.

```text
Total DISK READ:        0.00 B/s | Total DISK WRITE:      8.42 M/s
Current DISK READ:      0.00 B/s | Current DISK WRITE:    7.91 M/s
    TID  PRIO  USER   DISK READ  DISK WRITE  SWAPIN     IO>    COMMAND
   1470  be/4  postgres 0.00 B/s   6.12 M/s  0.00 %  71.02 %  postgres: writer
   3187  be/4  tomcat   0.00 B/s   1.79 M/s  0.00 %  12.44 %  java -Xmx4g -jar app.jar
```

> Requires root **and** delay accounting. On kernels ≥ 5.14 it is off by
> default: `sudo sysctl -w kernel.task_delayacct=1`, otherwise all values stay
> zero. Debian ships it as the package `iotop-c`.

### `find / -xdev -type f -size +1G -exec ls -lh {} +`

Find single large files.

```text
-rw-r--r-- 1 root  root  4.2G Aug 19 03:14 /var/log/journal/9f1e2d/system@0005.journal
-rw-r--r-- 1 mysql mysql 2.8G Aug 19 19:31 /var/lib/mysql/ibdata1
```

> `-exec ls -lh {} \;` runs one `ls` process **per file**; `{} +` batches them.
> `-xdev` keeps `find` off `/proc`, `/sys` and network mounts.
> Deleted-but-still-open files (space not freed until the process exits) are
> invisible to `find` — use `sudo lsof +L1`.

### `lsof +L1`

The classic "`df` says full, `du` says empty" case.

```text
COMMAND   PID USER   FD   TYPE DEVICE  SIZE/OFF NLINK  NODE NAME
nginx     830 www-data 3w  REG  254,1 9812345678     0 26214 /var/log/nginx/access.log (deleted)
```

> Fix without a restart: `: > /proc/830/fd/3` — or restart the service properly.

### `fdisk -l` / `parted -l`

Partition tables (root required for full output).

```text
Disk /dev/vda: 50 GiB, 53687091200 bytes, 104857600 sectors
Disklabel type: gpt

Device      Start       End   Sectors Size Type
/dev/vda1    2048 100663295 100661248  48G Linux filesystem
/dev/vda2 100663296 104857566   4194271   2G Linux swap
```

> `fdisk` handles GPT fine these days, but `parted -l` and `lsblk` are
> friendlier.

### Disk health — `smartctl` for SATA/SAS, `nvme-cli` for NVMe

```bash
sudo smartctl -H -A /dev/sda           # SATA/SAS (package: smartmontools)
sudo smartctl -a /dev/nvme0            # smartmontools also speaks NVMe
sudo nvme list                         # package: nvme-cli
sudo nvme smart-log /dev/nvme0
```

```text
Node                  SN            Model                   Namespace Usage
--------------------- ------------- ----------------------- --------- ---------------------
/dev/nvme0n1          S4EVNF0N12345 Samsung SSD 980 PRO 1TB 1         412.08 GB / 1.00 TB
```

```text
critical_warning                    : 0
temperature                         : 41 C
available_spare                     : 100%
available_spare_threshold           : 10%
percentage_used                     : 7%
media_errors                        : 0
unsafe_shutdowns                    : 12
```

> NVMe wear is reported as **`percentage_used`** (endurance consumed, may exceed
> 100%), not as SATA-style attributes. Act on `critical_warning != 0`,
> `available_spare` approaching `available_spare_threshold`, or rising
> `media_errors`. Note the naming split: `nvme0n1` is the namespace (what
> `lsblk`/`iostat` show), `nvme0` the controller (what most `nvme-cli`
> subcommands want) — a common source of "No such file or directory".

## 4. Processes and services

### `ps aux`

All running processes.

```text
USER       PID %CPU %MEM    VSZ   RSS TTY      STAT START   TIME COMMAND
root         1  0.0  0.1 168904 12440 ?       Ss   Aug07   1:42 /sbin/init
www-data   831  0.1  0.1 152876 11204 ?       S    Aug07   3:11 nginx: worker process
```

> `ps -ef --forest` or `pstree -ap` shows the parent/child tree — essential when
> you need to know **who started** the runaway process.

### `pgrep -af <pattern>`

Find processes by name or full command line. `-a` prints the command line too.

```text
3187 /usr/bin/java -Xmx4g -jar /opt/app/app.jar --spring.profiles.active=prod
```

> `pgrep -u alice`, `pgrep -P 1122` (children of a PID), `pgrep -c nginx` (count
> only).

### `pidof <program>`

Returns the PIDs of a **running program by exact binary name**. It does **not**
kill anything, and it has no `-f` option.

```text
831 830
```

### `pkill -f <pattern>` — the "kill by name" command

Signals processes by name or command-line pattern.

```bash
pkill -f 'java.*app.jar'          # SIGTERM — graceful
pkill --signal SIGKILL -f 'app.jar'   # SIGKILL — last resort, no cleanup
pgrep -af 'app.jar'               # ALWAYS dry-run the pattern first
```

> `pkill` matches only the process **name** unless you pass `-f`; with `-f` a
> sloppy pattern can match far more than you intended. `killall <name>` is the
> exact-name equivalent.

### `systemctl list-units --type=service`

All loaded service units and their state.

```text
UNIT                    LOAD   ACTIVE SUB     DESCRIPTION
cron.service            loaded active running Regular background program processing daemon
nginx.service           loaded active running A high performance web server
postgresql@17-main.service loaded active running PostgreSQL Cluster 17-main
ssh.service             loaded active running OpenBSD Secure Shell server
```

> Add `--all` to include inactive units, `--state=failed` to filter. Installed
> but not loaded: `systemctl list-unit-files --type=service`.

### `systemctl status <service>`

State, PID, cgroup and the last log lines of one unit.

```text
● nginx.service - A high performance web server and a reverse proxy server
     Loaded: loaded (/usr/lib/systemd/system/nginx.service; enabled; preset: enabled)
     Active: failed (Result: exit-code) since Wed 2026-08-19 19:12:44 UTC; 2min 3s ago
    Process: 4102 ExecStartPre=/usr/sbin/nginx -t -q -g daemon on; (code=exited, status=1/FAILURE)
        CPU: 12ms

Aug 19 19:12:44 web01 nginx[4102]: nginx: [emerg] bind() to 0.0.0.0:443 failed (98: Address already in use)
Aug 19 19:12:44 web01 systemd[1]: nginx.service: Control process exited, code=exited, status=1/FAILURE
Aug 19 19:12:44 web01 systemd[1]: Failed to start nginx.service.
```

> Read three fields: **Loaded** (enabled at boot?), **Active** (state + reason),
> **Process** (exit code). `status` truncates long lines — use
> `journalctl -u nginx -xe` for the full text.

### `journalctl -u <service> -xe`

Beware the double-dash form: `--xe` does not exist
(`journalctl: unrecognized option '--xe'`). The correct form is the combined
short options `-x -e`: `-x` adds explanatory hints, `-e` jumps to the end.

```text
Aug 19 19:12:44 web01 nginx[4102]: nginx: [emerg] bind() to 0.0.0.0:443 failed (98: Address already in use)
Aug 19 19:12:44 web01 systemd[1]: nginx.service: Failed with result 'exit-code'.
-- Subject: Unit failed
-- Defined-By: systemd
-- The unit nginx.service has entered the 'failed' state with result 'exit-code'.
```

More precise variants:

```bash
journalctl -u nginx --since "19:00" --until "19:20"
journalctl -u nginx -f                    # follow live
journalctl -u nginx -p err -b             # errors from this boot only
journalctl -u nginx -o cat                # message text only, no metadata
```

### `systemctl --failed`

All units in the failed state — the single best first command after any
incident.

```text
  UNIT          LOAD   ACTIVE SUB    DESCRIPTION
● nginx.service loaded failed failed A high performance web server

1 loaded units listed.
```

### `systemctl reload` vs. `restart`

On a production service, `restart` tears the process down and drops every
established connection. `reload` sends the unit's `ExecReload` command instead,
so the daemon re-reads its configuration while existing connections continue.

```bash
nginx -t && sudo systemctl reload nginx      # validate first, then reload
sudo systemctl reload-or-restart <unit>      # reload if supported, otherwise restart
systemctl show <unit> -p ExecReload          # does this unit support reload at all?
```

```text
ExecReload={ path=/bin/kill ; argv[]=/bin/kill -s HUP $MAINPID ; ignore_errors=no }
```

| Change                                          | Correct action                                                                                                |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| nginx/Apache config, TLS certificate renewal    | `reload` — no dropped requests                                                                                |
| `sshd_config`                                   | `reload` — **your current SSH session survives**; a restart risks locking you out if the new config is broken |
| Unit file, `Environment=`, `ExecStart=` changes | `daemon-reload`, then `restart` — reload cannot change these                                                  |
| Binary upgraded by the package manager          | `restart`                                                                                                     |

> `systemctl daemon-reload` and `systemctl reload <unit>` are different things:
> the first re-reads **unit files** for systemd itself, the second tells the
> **service** to re-read its own config. Package upgrades usually need both. If
> a unit has no `ExecReload`, `systemctl reload` fails outright with
> `Job type reload is not applicable for unit x.service` — use
> `reload-or-restart`.

### Which services still run the old binary — `needrestart` and friends

A library upgrade replaces the file on disk, but every process that already had
the old shared object mapped keeps using it **from the deleted inode** until it
restarts. `apt` and `dnf` both report success, the package database says
patched, an SBOM generated from that database says patched — and the process is
still executing the old code. §3 uses the same deleted-inode fact to explain
disk space that never comes back; this is the security half of it, and it is the
reason the table above says `restart` for "binary upgraded by the package
manager".

| Distro          | Command                     | Package (measured)       |
| --------------- | --------------------------- | ------------------------ |
| Debian / Ubuntu | `sudo needrestart -b`       | `needrestart`            |
| Debian / Ubuntu | `sudo checkrestart`         | `debian-goodies`         |
| EL 8/9/10       | `sudo dnf needs-restarting` | `dnf-plugins-core`       |
| EL 8/9/10       | `sudo needs-restarting -s`  | **`yum-utils`**          |
| SLES 15/16      | `sudo zypper ps -s`         | none — built into zypper |

> ⚠️ **On the EL family the two invocation forms come from two different
> packages.** The `dnf needs-restarting` *subcommand* works with
> `dnf-plugins-core` alone; the standalone `/usr/bin/needs-restarting` *binary*
> is shipped by **`yum-utils`** — measured on AlmaLinux 8.10, 9.8 and 10.2,
> where installing `dnf-plugins-core` on its own leaves no `needs-restarting` in
> `PATH` at all. A script that calls the bare binary therefore works on the
> admin's workstation and fails on a minimal image. Install `yum-utils` if you
> script it.

```bash
# Debian / Ubuntu — batch mode is the parsable one; plain needrestart is interactive
sudo needrestart -b                  # NEEDRESTART-SVC lines = units to restart
sudo needrestart -r l                # list only, never act

# EL — services, then the separate question of whether the kernel needs a reboot
sudo needs-restarting -s
sudo needs-restarting -r; echo "exit=$?"   # 0 = no reboot needed, 1 = reboot needed

# SLES
sudo zypper ps -s
```

```text
exit=0
```

> 💡 **The reboot question is not the same question.** `needs-restarting -r` (EL)
> and the presence of `/var/run/reboot-required` (Debian/Ubuntu) answer "does
> the *kernel* or another un-restartable component need a boot", which no
> service restart can fix. Check both: a host can have zero services needing a
> restart and still be running a superseded kernel.

Nothing above is needed on a distro that has none of these tools installed — the
fact they report is readable directly from `/proc`, which works everywhere
including containers:

```bash
# every process still mapping a deleted shared object
sudo lsof +c0 -d DEL 2>/dev/null | awk '$NF ~ /\.so/ {print $1, $2}' | sort -u

# same question without lsof
sudo grep -l 'deleted' /proc/[0-9]*/maps 2>/dev/null | cut -d/ -f3 \
  | while read -r pid; do printf '%s\t%s\n' "${pid}" "$(cat "/proc/${pid}/comm" 2>/dev/null)"; done
```

### Masked units — `systemctl is-enabled <service>`

A masked unit is symlinked to `/dev/null` and **cannot** be started by anything
— not manually, not as a dependency, not by socket activation. Masking is often
left behind by a migration or by a package that was replaced (a classic:
`rsyslog` or `firewalld` masked in favour of something else, then someone tries
to start it a year later).

```bash
systemctl is-enabled nginx
systemctl list-unit-files --state=masked
sudo systemctl unmask nginx && sudo systemctl enable --now nginx
```

```text
masked
```

```text
Failed to start nginx.service: Unit nginx.service is masked.
```

> It does not fail *silently* — the error is explicit — but it is easy to miss
> when the start happens inside a dependency chain, an Ansible run or a
> container entrypoint, where only the downstream failure is visible.
> `systemctl is-enabled` also distinguishes `static` (no `[Install]` section, so
> `enable` is a no-op), `indirect`, `generated` and `alias`, each of which
> explains a different "why won't this start at boot?".

### Service forensics

```bash
systemctl cat nginx                  # effective unit file incl. all drop-ins
systemctl show nginx -p Restart -p RestartSec -p ExecStart
systemctl show nginx --value -p Restart      # value only, no property name — for scripts
systemd-analyze verify nginx.service # syntax check before restarting
systemctl list-dependencies nginx    # what must come up first
systemctl list-timers --all          # timers instead of cron
systemd-analyze blame | head         # slowest units at boot
systemd-analyze critical-chain
```

```text
nginx.service
├─ /usr/lib/systemd/system/nginx.service
└─ /etc/systemd/system/nginx.service.d/override.conf
```

```bash
systemd-analyze security | head           # sandboxing exposure per unit: 0 (tight) … 10 (wide open)
systemd-analyze security nginx | tail -6  # every check for one unit
```

```text
UNIT                        EXPOSURE PREDICATE HAPPY
nginx.service                    9.2 UNSAFE    😨
systemd-journald.service         1.3 OK        🙂
```

> ℹ️ It scores **sandboxing directives**, not vulnerabilities — `9.2 UNSAFE`
> means the unit runs with almost no `Protect*`/`Restrict*` hardening, not that
> the software is exploitable. Useful both for hardening and, inversely, when a
> freshly hardened unit stops working: the check list names exactly which
> restriction (e.g. `ProtectHome=`, `PrivateTmp=`) is now denying the access the
> service needs.

<!-- -->

> After editing unit files: `systemctl daemon-reload`. Never edit vendor files
> under `/usr/lib/systemd/system` — use `systemctl edit <unit>`.

### `daemon-reload` vs. `daemon-reexec` vs. `edit --full`

```bash
sudo systemctl daemon-reload      # re-read unit files (after editing or installing a unit)
sudo systemctl daemon-reexec      # re-execute systemd itself (after a systemd package upgrade)
sudo systemctl edit nginx         # drop-in override in /etc/systemd/system/nginx.service.d/
sudo systemctl edit --full nginx  # full copy of the unit into /etc/systemd/system/
```

> ℹ️ Distribution package scripts normally run `daemon-reexec` themselves during
> a `systemd` upgrade, so it is rarely needed by hand. Treat it as the recovery
> step when `systemctl` misbehaves *after* such an upgrade — version-mismatch
> warnings or odd `Failed to connect to bus` errors can mean PID 1 is still
> executing the old binary.
>
> Prefer `edit` (drop-in) over `edit --full` (copy): a drop-in keeps inheriting
> upstream fixes, while a full copy freezes the vendor unit as it was and
> silently ignores every later package update. To reset a directive rather than
> add to it, a drop-in must clear it first — `ExecStart=` on its own line, then
> the new `ExecStart=…`.

### Before you restart anything on a remote box

Four steps that turn "I locked myself out" into a five-minute wait:

```bash
# 1. keep a second session open — do not close the one that still works
# 2. validate the config
sshd -t && nginx -t && sudo visudo -c
# 3. back up the config, then arm a fallback that RESTORES it if you lose access
sudo cp -a /etc/ssh/sshd_config{,.bak}
sudo systemd-run --on-active=5m --unit=sshd-rollback /bin/sh -c \
     'cp -a /etc/ssh/sshd_config.bak /etc/ssh/sshd_config && systemctl restart ssh'
# 4. do the work inside tmux/screen so an SSH timeout cannot kill it mid-way
tmux new -s maint
```

```text
Running timer as unit: sshd-rollback.timer
Will run service as unit: sshd-rollback.service
```

> A rollback that merely restarts the service would re-load the same broken file
> — it must 🚨 **restore the known-good config first**, then restart. And verify
> with a **new** connection: established sessions survive an `sshd` restart, so
> your current login proves nothing. Once the change is verified good, disarm
> it: `sudo systemctl stop sshd-rollback.timer`. The same pattern works for
> firewall rules (`--on-active=2m nft flush ruleset`) — the classic way to test
> a rule set you might be locked out by.

### File descriptor limits — check the process, not your shell

`ulimit -n` in your shell says nothing about a running service. The two
authoritative sources are the unit's configured limit and the kernel's view of
the live process:

```bash
systemctl show nginx -p LimitNOFILE -p LimitNOFILESoft    # what systemd applies
grep 'Max open files' /proc/$(pgrep -o nginx)/limits      # what the process actually has
ls /proc/$(pgrep -o nginx)/fd | wc -l                     # how many it is using now
cat /proc/sys/fs/file-nr                                  # system-wide: allocated / unused / max
ulimit -n; ulimit -Hn                                     # your shell only
```

```text
LimitNOFILE=524288
LimitNOFILESoft=1024
```

```text
Max open files            1024                 524288               files
```

> Since systemd v240 the default is `DefaultLimitNOFILE=1024:524288` — a
> **hard** limit of 512K with the **soft** limit deliberately left at 1024,
> because `select(2)` cannot handle a file descriptor above 1023. A service
> hitting "Too many open files" around 1024 fds is hitting the soft limit:
> either the program raises its own soft limit (it may, up to the hard limit,
> without privileges) or you set `LimitNOFILE=` in a drop-in.
>
> `/etc/security/limits.conf` does **not** apply to services: it is enforced by
> `pam_limits` at login, and systemd units never go through a PAM login session.
> It still governs `ssh`, `su` and `sudo` shells — which is exactly why the same
> binary gets different limits when you start it by hand versus when systemd
> starts it.

```bash
sudo systemctl edit nginx        # [Service] / LimitNOFILE=65536
sudo systemctl daemon-reload && sudo systemctl restart nginx
```

> A steadily rising fd count is a leak; raising the limit only postpones it.
> Compare `ls /proc/<pid>/fd | wc -l` over a few minutes before changing
> anything.

## 5. Logs — where truth lives

### `journalctl -xe`

Recent journal entries with explanations, jumped to the end.

```text
Aug 19 19:12:44 web01 sshd[4211]: Failed password for invalid user admin from 203.0.113.9 port 51234 ssh2
Aug 19 19:12:44 web01 systemd[1]: nginx.service: Failed with result 'exit-code'.
-- Subject: Unit failed
-- The unit nginx.service has entered the 'failed' state with result 'exit-code'.
```

### `journalctl -u <service>`

Everything one unit logged, across boots.

```text
Aug 07 16:36:52 web01 systemd[1]: Started nginx.service - A high performance web server.
Aug 19 19:12:44 web01 nginx[4102]: nginx: [emerg] bind() to 0.0.0.0:443 failed (98: Address already in use)
```

### `journalctl -p err -b`

Only errors and worse, from the current boot. Priorities:
`emerg 0, alert 1, crit 2, err 3, warning 4, notice 5, info 6, debug 7`.
`-p err` means "err **and** more severe".

```text
Aug 19 03:14:22 web01 kernel: EXT4-fs error (device vda1): ext4_journal_check_start:83: Detected aborted journal
Aug 19 19:12:44 web01 nginx[4102]: nginx: [emerg] bind() to 0.0.0.0:443 failed (98: Address already in use)
```

```bash
journalctl -p warning -b -1        # previous boot
journalctl -k -b                   # kernel messages only (= dmesg with timestamps)
journalctl --since "2026-08-19 19:00" --until "2026-08-19 19:30"
journalctl -f                      # live tail
journalctl -g 'timeout|refused'    # regex search
journalctl _COMM=sshd _PID=4211    # filter by field
journalctl --disk-usage
sudo journalctl --vacuum-time=7d   # shrink a journal that filled the disk
```

```text
Archived and active journals take up 4.1G in the file system.
```

### `dmesg -T | tail` in the log workflow

Kernel ring buffer. See §1. On systemd hosts `journalctl -k -b` is equivalent
and persistent across reboots (if `Storage=persistent` is set in
`/etc/systemd/journald.conf`).

### `tail -f /var/log/messages` (RHEL/Rocky, rsyslog)

```text
Aug 19 19:12:44 web01 nginx[4102]: nginx: [emerg] bind() to 0.0.0.0:443 failed
Aug 19 19:12:45 web01 systemd[1]: nginx.service: Failed with result 'exit-code'.
```

### `tail -f /var/log/syslog` (Debian/Ubuntu, rsyslog) ⚠️ not always present

```text
Aug 19 19:12:44 web01 CRON[4300]: (root) CMD (/usr/local/bin/backup.sh)
Aug 19 19:12:44 web01 kernel: [1043221.882] e1000e eno1: NIC Link is Down
```

> 📝 **On AlmaLinux/RHEL 8, 9 and 10 `rsyslog` is still installed by default**,
> so `/var/log/messages` exists and `tail -f` works there — this is one of the
> few places where the EL family kept the older behaviour and Debian did not.
>
> **Debian 13 (trixie) and Ubuntu 24.04+ no longer install `rsyslog` by
> default** — there is no `/var/log/syslog` on a fresh system and `tail` returns
> `cannot open '/var/log/syslog' for reading: No such file or directory`.
> Everything lives in the journal instead: `journalctl -f`. Install `rsyslog`
> explicitly only if a log shipper needs flat files.

### `grep -i error /var/log/*`

Text search across legacy log files.

```text
/var/log/mail.log:Aug 19 08:02:11 web01 postfix/smtp[2210]: connect to mx.example.net: Connection timed out
/var/log/unattended-upgrades/unattended-upgrades.log:2026-08-19 06:15:02,441 ERROR Could not fetch archive
```

```bash
grep -ril error /var/log --include='*.log'    # -r recursive, -l filenames only
zgrep -i error /var/log/syslog.*.gz           # rotated, gzipped logs
lnav /var/log/*.log                           # merged, timestamp-aware log viewer
```

> Plain `grep -i error /var/log/*` skips subdirectories, chokes on binary files
> (`/var/log/wtmp`, `/var/log/journal/*`) and misses rotated `.gz` files.

### Audit and login logs

```bash
sudo ausearch -m avc -ts recent            # SELinux denials (AppArmor: Ubuntu/SUSE only)
sudo grep 'apparmor="DENIED"' /var/log/audit/audit.log   # AppArmor on any distro
sudo ausearch -k identity -ts today        # by audit rule key
sudo aureport --failed --summary
last -x | head                             # logins, runlevel changes, shutdowns
sudo lastb | head                          # failed logins (btmp)
journalctl _COMM=sshd -p warning -b
```

```text
time->Wed Aug 19 19:12:44 2026
type=USER_AUTH msg=audit(1787166764.221:842): pid=4211 uid=0 auid=4294967295 msg='op=PAM:authentication acct="admin" exe="/usr/sbin/sshd" hostname=203.0.113.9 res=failed'
```

## 6. Network and connectivity

### `ip a` (short for `ip address show`)

Interfaces, addresses, link state.

```text
1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 qdisc noqueue state UNKNOWN group default qlen 1000
    inet 127.0.0.1/8 scope host lo
2: eno1: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500 qdisc mq state UP group default qlen 1000
    link/ether 52:54:00:9a:1b:2c brd ff:ff:ff:ff:ff:ff
    inet 10.0.3.21/24 brd 10.0.3.255 scope global dynamic eno1
       valid_lft 42891sec preferred_lft 42891sec
    inet6 fe80::5054:ff:fe9a:1b2c/64 scope link
```

> **NO-CARRIER** = cable/link down. **state DOWN** = interface administratively
> down (`ip link set eno1 up`). No `inet` line = DHCP failed. Compact overview:
> `ip -br -c a`.

```text
lo    UNKNOWN  127.0.0.1/8 ::1/128
eno1  UP       10.0.3.21/24 fe80::5054:ff:fe9a:1b2c/64
```

### `ip r` (routing table)

```text
default via 10.0.3.1 dev eno1 proto dhcp src 10.0.3.21 metric 100
10.0.3.0/24 dev eno1 proto kernel scope link src 10.0.3.21 metric 100
```

> No `default via` line = no gateway, nothing beyond the local subnet will work.
> Which route would actually be used: `ip route get 8.8.8.8`.

```text
8.8.8.8 via 10.0.3.1 dev eno1 src 10.0.3.21 uid 1000
```

### `ss -tulnp` (root for the process column)

Listening TCP/UDP sockets. `-t` TCP, `-u` UDP, `-l` listening, `-n` numeric,
`-p` process.

```text
Netid State  Recv-Q Send-Q Local Address:Port Peer Address:Port Process
tcp   LISTEN 0      511          0.0.0.0:80        0.0.0.0:*     users:(("nginx",pid=831,fd=6))
tcp   LISTEN 0      4096       127.0.0.1:5432      0.0.0.0:*     users:(("postgres",pid=1470,fd=5))
tcp   LISTEN 0      128          0.0.0.0:22        0.0.0.0:*     users:(("sshd",pid=901,fd=3))
```

> `127.0.0.1:5432` means the service is **not** reachable from outside — a very
> common "connection refused" root cause.
>
> The wildcards are three different bindings and `ss` writes them differently:
> `0.0.0.0:443` is IPv4-only, `[::]:443` (often shown as `*:443`) is IPv6 — and
> it also accepts IPv4 via mapped addresses **unless** `net.ipv6.bindv6only=1`.
> A service listening only on `[::]` while you test with `curl 127.0.0.1` is a
> recurring half-hour of confusion; test both stacks explicitly with `curl -4`
> and `curl -6`, and check `sysctl net.ipv6.bindv6only`. Established
> connections: `ss -tnp state established`. Summary: `ss -s`. Non-zero `Recv-Q`
> on a listening socket = backlog, the application is not accepting fast enough.

### Socket activation hides the real process

When a unit is socket-activated, **systemd** holds the listening socket, not the
service. `-p` then points at PID 1 and tells you nothing about the backing
binary:

```text
tcp LISTEN 0 4096 0.0.0.0:80 0.0.0.0:* users:(("systemd",pid=1,fd=42))
```

```bash
ss -tulnpe                         # -e adds the socket inode, uid and reference count
systemctl list-sockets --all       # LISTEN → UNIT → ACTIVATES: the mapping you actually want
systemctl status nginx.socket
```

```text
LISTEN            UNIT                    ACTIVATES
0.0.0.0:80        nginx.socket            nginx.service
/run/docker.sock  docker.socket           docker.service
```

> Same effect with `systemd-socket-proxyd` and with containers behind a userland
> proxy: the process holding the port is not the process serving the request. Go
> to `systemctl list-sockets` before concluding that "systemd is listening on
> port 80".

### Ephemeral port exhaustion

`Cannot assign requested address` (`EADDRNOTAVAIL`) on a busy reverse proxy or
API client is almost never a bound-port conflict. It means the host ran out of
**outbound** source ports, usually because thousands of sockets are parked in
`TIME-WAIT`.

```bash
sysctl net.ipv4.ip_local_port_range net.ipv4.tcp_tw_reuse
ss -s
ss -tan state time-wait | wc -l
ss -tan state time-wait dst 10.0.3.50 | wc -l    # all to one backend? → connection reuse is broken
```

```text
net.ipv4.ip_local_port_range = 32768	60999
net.ipv4.tcp_tw_reuse = 2
```

```text
Total: 41022
TCP:   38914 (estab 1204, closed 37102, orphaned 0, timewait 37098)
```

> 37 k sockets in `TIME-WAIT` against a range of ~28 k ports **to a single
> destination** is exhaustion: the 4-tuple space is the limit, not the port
> count alone. Fix in this order — (1) enable HTTP keep-alive / connection
> pooling in the application, this is the actual bug; (2) widen the range
> (`net.ipv4.ip_local_port_range = 10240 65535`); (3) add source addresses if it
> is a proxy fleet. Changing `tcp_tw_reuse` comes last — if at all.
>
> 💡 **Check the current value before changing it.** Since Linux 5.6 the default
> is `2`, which means "reuse `TIME-WAIT` sockets for **loopback traffic only**"
> — so a host showing `2` is *not* reusing them for the outbound connections
> that are actually exhausting your ports. `1` enables it for all outbound
> connections; `0` disables it. Treat `1` as a measured exception, not a tuning
> default: it depends on TCP timestamps at both ends, interacts badly with some
> NAT and middlebox paths, and usually papers over the real defect (missing
> connection reuse). Leave the default `2` in place unless a NAT-free,
> client-side host is still demonstrably port-bound after (1) and (2) — and
> record the change for rollback.
>
> ❗ **`tcp_tw_reuse` affects only sockets you `connect()` out of — never inbound
> connections on a listening socket.** Turning it on to cure an inbound HTTP
> connection flood does nothing at all; that is one of the most frequently
> repeated pieces of tuning folklore. Inbound floods are a backlog problem
> instead: `net.core.somaxconn`, the application's own listen backlog, and
> `nstat -az | grep -i listen` for overflows. It also requires TCP timestamps
> (`net.ipv4.tcp_timestamps=1`) at both ends. Never `tcp_tw_recycle` — it broke
> clients behind NAT and was removed in kernel 4.12.
>
> **`tcp_fin_timeout` is not the TIME-WAIT knob.** It governs `FIN-WAIT-2`, the
> state *before* TIME-WAIT. The TIME-WAIT duration is `TCP_TIMEWAIT_LEN`, a
> compile-time constant of 60 s in the kernel source — no sysctl changes it on a
> stock kernel. Lowering `tcp_fin_timeout` to "fix TIME-WAIT" is a widespread
> and ineffective ritual; it only helps when you genuinely have sockets stuck in
> FIN-WAIT-2 because the peer never sent its FIN.
>
> Behind NAT or a container network, also check the conntrack table:
> `cat /proc/sys/net/netfilter/nf_conntrack_count` against `nf_conntrack_max` —
> `nf_conntrack: table full, dropping packet` in `dmesg -T` is the same class of
> failure.

```text
net.netfilter.nf_conntrack_max = 65536
0
```

### `ping <host>`

ICMP reachability and round-trip time.

```text
PING 10.0.3.1 (10.0.3.1) 56(84) bytes of data.
64 bytes from 10.0.3.1: icmp_seq=1 ttl=64 time=0.412 ms
64 bytes from 10.0.3.1: icmp_seq=2 ttl=64 time=0.388 ms

--- 10.0.3.1 ping statistics ---
2 packets transmitted, 2 received, 0% packet loss, time 1002ms
rtt min/avg/max/mdev = 0.388/0.400/0.412/0.012 ms
```

> Many networks and cloud providers block ICMP — a failed ping does **not**
> prove the host is down. Test the actual port instead: `nc -zv host 443` or
> `curl -sSv https://host/`. Use `ping -c 4` so it terminates in scripts.

### `dig <domain>`

DNS lookup with full detail.

```text
;; ANSWER SECTION:
example.com.		3600	IN	A	93.184.216.34

;; Query time: 12 msec
;; SERVER: 10.0.3.1#53(10.0.3.1) (UDP)
```

```bash
dig +short example.com          # answer only
dig @1.1.1.1 example.com        # bypass the local resolver
dig -x 93.184.216.34            # reverse lookup
dig example.com MX +noall +answer
```

> `SERVER:` tells you **which** resolver answered — the key line when name
> resolution differs between hosts.

### `nslookup <domain>` ⚠️ legacy

Works, but `dig`/`host` give more precise output and clearer failure modes. Keep
`nslookup` for cross-platform habits only.

```text
Server:		10.0.3.1
Address:	10.0.3.1#53

Non-authoritative answer:
Name:	example.com
Address: 93.184.216.34
```

### `resolvectl status` / `resolvectl query`

On systemd-resolved hosts (Ubuntu, most Debian desktops) `/etc/resolv.conf` only
points at `127.0.0.53`; the real per-link resolvers are here.

```text
Link 2 (eno1)
    Current Scopes: DNS
         Protocols: +DefaultRoute -LLMNR -mDNS -DNSOverTLS
Current DNS Server: 10.0.3.1
       DNS Servers: 10.0.3.1 1.1.1.1
        DNS Domain: corp.example.com
```

> Also check `getent hosts <name>` — it follows the **real** NSS order
> (`/etc/nsswitch.conf`, incl. `/etc/hosts`), which `dig` deliberately ignores.

```text
93.184.216.34   example.com
```

### `traceroute <host>` / `mtr -rwc 10 <host>`

Path and per-hop latency.

```text
traceroute to 93.184.216.34 (93.184.216.34), 30 hops max, 60 byte packets
 1  10.0.3.1 (10.0.3.1)  0.412 ms  0.388 ms  0.401 ms
 2  * * *
 3  ae-1.border.example.net (198.51.100.9)  8.221 ms  8.410 ms  8.377 ms
```

> `* * *` usually means ICMP filtering, not packet loss. `traceroute -T -p 443`
> traces with TCP, which firewalls tend to allow. `mtr` combines traceroute and
> ping and is far better at showing intermittent loss.

### `netstat -tulnp` ⚠️ deprecated

Same intent as `ss -tulnp`, but from the unmaintained `net-tools` package, which
is **not installed by default** on Debian 12/13, Ubuntu 22.04+ or RHEL 9
(`netstat: command not found`). `ss` is faster and reads netlink directly.
Prefer `ss`.

### Routing policy, ARP and bridges

```bash
ip rule show                      # policy routing: which table applies to which traffic
ip route show table all | head
ip neigh show                     # ARP/NDP cache
ip neigh flush dev eno1           # clear a stale entry after a MAC change
bridge link show                  # ports of a bridge (Docker, KVM, VLANs)
bridge fdb show br0 | head
```

```text
0:	from all lookup local
32766:	from all lookup main
32767:	from all lookup default
```

```text
10.0.3.1 dev eno1 lladdr 52:54:00:12:34:56 REACHABLE
10.0.3.99 dev eno1  FAILED
```

> `FAILED` or `INCOMPLETE` in `ip neigh` means ARP got no answer — the host is
> off, on another VLAN, or blocked at layer 2; no amount of routing
> configuration will fix it. A stale `lladdr` after a VM migration or NIC swap
> is a classic five-minute outage that `ip neigh flush` ends instantly.

### Conntrack table

```bash
sudo conntrack -C                 # current entries (package: conntrack)
sysctl net.netfilter.nf_conntrack_max
sudo conntrack -L | head
sudo conntrack -S                 # per-CPU counters: insert_failed, drop, invalid
```

```text
41022
net.netfilter.nf_conntrack_max = 65536
```

> Non-zero `drop` or `insert_failed` in `conntrack -S`, or
> `nf_conntrack: table full` in `dmesg -T`, means packets are being discarded by
> the firewall layer itself. Raise `nf_conntrack_max` (and
> `nf_conntrack_buckets` with it), or exempt high-volume flows with `NOTRACK` in
> the raw table.

### Connectivity proof

```bash
curl -sS -o /dev/null -w '%{http_code} %{time_total}s\n' https://example.com/
curl -Iv https://example.com          # headers + TLS handshake detail
nc -zv 10.0.3.50 5432                 # is the port open at all?
openssl s_client -connect host:443 -servername host </dev/null | openssl x509 -noout -dates
ip -s link show eno1                  # RX/TX errors and drops
sudo tcpdump -ni eno1 port 443 -c 20  # last resort: look at the packets
```

```text
200 0.184s
```

```text
    RX: bytes  packets  errors  dropped missed  mcast
    91820044   712004   0       118     0       0
```

> Non-zero **errors** point at cabling, MTU or driver problems; **dropped**
> often means the ring buffer or `netdev_max_backlog` is too small.

## 7. Permissions and security

### `ls -l` / `ls -ld <dir>`

File and directory permissions. `-d` shows the directory itself instead of its
contents.

```text
-rw-r----- 1 root shadow  609 Apr 18 18:13 /etc/shadow
-rw-r--r-- 1 root root   1111 Apr 18 18:13 /etc/passwd
```

```text
drwxrwxrwt 6 root root 4096 Aug 19 19:40 /tmp
```

> The trailing `t` is the sticky bit, `s` would be setuid/setgid, a trailing `+`
> means extra ACLs are present (see `getfacl`), a `.` means an SELinux context
> exists. `namei -l /path/to/file` walks every component of the path — the
> fastest way to find the one parent directory that is missing `x` for the user.

### `whoami` / `id` / `groups` / `who`

Identity and group membership.

```text
uid=1001(alice) gid=1001(alice) groups=1001(alice),27(sudo),999(docker)
```

> Group changes only take effect in a **new** login session — `id` in the old
> shell still shows the old groups. That explains most "I was added to the group
> and it still fails" tickets. `sudo -l` lists what the user may actually run.

### `chmod` — ⚠️ do not blindly use `chmod -R 755`

`chmod -R 755 /path` marks **every file** executable and is a common source of
security findings and broken web roots.

```bash
# Correct recursive pattern: directories 755, files 644
find /srv/www -type d -exec chmod 755 {} +
find /srv/www -type f -exec chmod 644 {} +

# Or with symbolic modes (X = execute only where already set / on directories)
chmod -R u=rwX,go=rX /srv/www
```

```text
drwxr-xr-x 3 www-data www-data 4096 Aug 19 19:44 /srv/www
-rw-r--r-- 1 www-data www-data  612 Aug 19 19:44 /srv/www/index.html
```

> 🚨 Never run `chmod -R 777`, and never `chmod -R` on `/`, `/etc` or `/usr` — it
> will break sudo, SSH and the whole system.
>
> One subtlety with `X` and any `chmod` on files that carry ACLs: the "group"
> bits you set are applied to the ACL **mask**, not to the owning group, and the
> mask caps every named user and group entry. So `chmod -R u=rwX,go=rX` can
> silently downgrade a `user:deploy:rw-` ACL entry to effective `r--`. Check
> with `getfacl` afterwards (look for `#effective:` comments) and repair with
> `setfacl -m m::rwx <path>` rather than another `chmod`.

### `chown -R user:group /path`

Change ownership recursively.

```text
drwxr-xr-x 3 www-data www-data 4096 Aug 19 19:44 /srv/www
```

> Add `--from=olduser:oldgroup` to limit the change, and `-h`/`-P` to avoid
> following symlinks out of the tree. Dry-run with
> `find /srv/www ! -user www-data -ls` first.

### `getfacl -R /path` / `setfacl`

POSIX ACLs — the reason a file may be accessible despite the visible `rwx` bits.

```text
# file: srv/www/index.html
# owner: www-data
# group: www-data
user::rw-
user:deploy:rw-
group::r--
mask::rw-
other::r--
```

> A `+` at the end of `ls -l` mode bits is the flag that ACLs are in play.

### `sestatus` / `getenforce` (SELinux — RHEL family)

```text
SELinux status:                 enabled
SELinuxfs mount:                /sys/fs/selinux
Current mode:                   enforcing
Mode from config file:          enforcing
Policy MLS status:              enabled
```

### `sestatus -v`

The verbose flag is `-v` (process and file contexts) — there is no bare `r`
flag.

```text
Process contexts:
Current context:    unconfined_u:unconfined_r:unconfined_t:s0-s0:c0.c1023
Init context:       system_u:system_r:init_t:s0

File contexts:
/etc/passwd         system_u:object_r:passwd_file_t:s0
```

> When a service fails only with SELinux enforcing:
> `sudo ausearch -m avc -ts recent | audit2why` and `ls -Z /path` to compare
> contexts. Fix labels with `restorecon -Rv /path`, never by disabling SELinux.

### AppArmor (Debian/Ubuntu default)

```bash
sudo aa-status
sudo journalctl -k -g apparmor -b | tail
sudo aa-complain /etc/apparmor.d/usr.sbin.nginx   # troubleshoot without blocking
```

```text
apparmor module is loaded.
42 profiles are loaded.
38 profiles are in enforce mode.
   /usr/sbin/nginx
4 profiles are in complain mode.
```

```text
audit: type=1400 apparmor="DENIED" operation="open" profile="/usr/sbin/nginx" name="/srv/data/x.conf" requested_mask="r" denied_mask="r"
```

### Linux capabilities — `getcap` / `setcap`

Why an unprivileged binary can bind port 80, or why one stopped being able to
after a package upgrade replaced the file (capabilities live on the inode and do
not survive `cp`).

```bash
getcap /usr/bin/ping
sudo getcap -r /usr/bin /usr/sbin 2>/dev/null | head
sudo setcap 'cap_net_bind_service=+ep' /usr/local/bin/myapp
sudo setcap -r /usr/local/bin/myapp        # remove
grep Cap /proc/$(pgrep -o nginx)/status    # what a running process actually holds
```

```text
/usr/bin/ping cap_net_raw=ep
```

> The systemd equivalent for a service is
> `AmbientCapabilities=CAP_NET_BIND_SERVICE` together with
> `CapabilityBoundingSet=`, which is preferable to setting file capabilities: it
> survives package upgrades and is visible in `systemctl cat`. Decode the hex in
> `/proc/<pid>/status` with `capsh --decode=<value>`.
>
> ❗ **File capabilities are attached to the inode, so a package upgrade silently
> removes them** — the new RPM/deb writes a fresh file and your `setcap` is
> gone. The same happens with `cp` (use `cp --preserve=xattr`) and with most
> build/deploy pipelines. If a binary "randomly stops being allowed to bind port
> 80 after patching", this is why. Prefer the systemd directive above, or
> re-apply the capability from configuration management.
>
> `ping` is a good example of the modern alternative: on current Debian and
> Ubuntu it usually carries no capability at all, because the kernel allows
> unprivileged ICMP sockets to a group range instead:
>
> ```bash
> sysctl net.ipv4.ping_group_range      # "0 2147483647" = everyone may ping without setcap
> ```
>
> ```text
> net.ipv4.ping_group_range = 1	0
> ```
>
> `1 0` is an empty range (as on the container this guide was tested in) —
> nobody qualifies, so `ping` there needs `cap_net_raw` or root after all.

### `lsattr` / `chattr` — when `rm -f` says "Operation not permitted" as root

File attributes sit below permissions and ACLs, so root is not exempt. The
immutable flag is the usual culprit, sometimes set by hardening tools, sometimes
by an attacker.

```bash
lsattr /etc/resolv.conf
lsattr -R /etc | grep -v '^-\{20\}'      # find every file with attributes set
sudo chattr -i /etc/resolv.conf           # clear immutable
sudo chattr +a /var/log/audit/audit.log   # append-only
```

```text
----i---------e------- t.txt
```

```text
touch: cannot touch 't.txt': Operation not permitted
```

> That pair is the whole signature: `ls -l` shows normal write permission, you
> are root, and the operation still fails — because of the `i`. `a`
> (append-only) produces the same error for any 🚨 **`chattr` is a CHANGE that
> outlives you.** `+i` and `+a` survive reboots, are invisible to `ls -l`, and
> are why a root `rm` can fail with "Operation not permitted". Setting `+i` on a
> file a service rewrites (`/etc/resolv.conf`, a state file) makes that service
> fail in ways its own logs will not explain; `+a` on an actively written log
> breaks any rotation that renames or truncates. Never apply either recursively
> to a tree you have not audited — package upgrades, backups and config
> management then fail silently. Record what you set: only `lsattr` will ever
> tell you.
>
> write that is not an append. Both are cleared only with `chattr`, and both
> need `CAP_LINUX_IMMUTABLE`.

### `ufw status verbose` (Debian/Ubuntu)

```text
Status: active
Logging: on (low)
Default: deny (incoming), allow (outgoing), disabled (routed)

To                         Action      From
--                         ------      ----
22/tcp                     ALLOW IN    Anywhere
443/tcp                    ALLOW IN    Anywhere
```

### `firewall-cmd --list-all` (RHEL family)

```text
public (active)
  interfaces: eno1
  services: dhcpv6-client ssh
  ports: 443/tcp
```

### `iptables -L -nv` ⚠️ increasingly misleading

Still works via the `iptables-nft` shim, but on Debian 12/13, Ubuntu 22.04+ and
RHEL 9 the kernel backend is **nftables**. Rules created with `nft` are
invisible to `iptables -L`.

```text
Chain INPUT (policy DROP 12 packets, 1440 bytes)
 pkts bytes target     prot opt in     out     source               destination
 4821  612K ACCEPT     tcp  --  *      *       0.0.0.0/0            0.0.0.0/0   tcp dpt:443
```

```bash
sudo nft list ruleset          # the authoritative view on modern systems
sudo iptables-save             # complete iptables state incl. NAT tables
```

> `-v` gives packet/byte counters — a rule with 0 packets is never being hit,
> which usually means an earlier rule matched first.
>
> **EL family:** `iptables-nft` is deprecated on Alma/RHEL 9 — loading the
> module logs
> `Warning: iptables - this driver is not recommended for new deployments` to
> `/var/log/messages`. On **Alma/RHEL 10 the `ip_tables` module is absent from
> the default install** — the userspace packages exist, but `modprobe ip_tables`
> fails:
>
> ```bash
> modinfo ip_tables
> ```
>
> ```text
> modinfo: ERROR: Module ip_tables not found.
> ```
>
> Installing `kernel-modules-extra` (matching the running kernel) and loading
> the module is still possible, but that resurrects a deprecated path and is not
> recommended for new work — treat it as a migration stopgap only. Use
> `nft list ruleset`, or `firewall-cmd --list-all` if firewalld owns the rules
> (it does by default).

## 8. Configuration checks

### `cat /etc/os-release`

```text
PRETTY_NAME="Debian GNU/Linux 13 (trixie)"
NAME="Debian GNU/Linux"
VERSION_ID="13"
VERSION="13 (trixie)"
ID=debian
HOME_URL="https://www.debian.org/"
```

> Machine-readable: `. /etc/os-release && echo "$ID $VERSION_ID"`. Kernel and
> architecture: `uname -a` / `uname -r`.

### `cat /etc/hosts`

Static name resolution — always checked before DNS.

```text
127.0.0.1	localhost
127.0.1.1	web01.corp.example.com	web01
10.0.3.50	db01.corp.example.com	db01
```

> A stale entry here overrides correct DNS and produces "it works on that host
> only" bugs. The effective order is defined in `/etc/nsswitch.conf`
> (`hosts: files dns`).

### `cat /etc/resolv.conf`

```text
# Generated by NetworkManager
nameserver 127.0.0.53
options edns0 trust-ad
search corp.example.com
```

> `127.0.0.53` = systemd-resolved stub, so this file tells you almost nothing.
> The real servers come from `resolvectl status` (§6). The file is regenerated
> by NetworkManager, systemd-resolved or the DHCP client — manual edits are
> usually overwritten.

### `env | sort` / `printenv`

Environment of **your current shell** — not of the failing service.

```text
HOME=/root
LANG=C.UTF-8
PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
SHELL=/bin/bash
```

> Services started by systemd get a minimal environment, which is why a program
> can work in your shell and fail as a unit. Inspect the real one:

```bash
sudo tr '\0' '\n' < /proc/<PID>/environ     # environment of a running process
systemctl show <unit> -p Environment -p EnvironmentFiles
```

### Reviewing config files without the noise

The idiom strips comments and blank lines:

```bash
grep -vE '^\s*(#|;|$)' /etc/ssh/sshd_config
```

```text
Include /etc/ssh/sshd_config.d/*.conf
Port 22
PermitRootLogin prohibit-password
PasswordAuthentication no
UsePAM yes
```

### `cat /etc/ssh/sshd_config` — better: `sshd -T`

The file is only half the truth — `Include` directives, `Match` blocks and
drop-ins under `/etc/ssh/sshd_config.d/` all override it. `sshd -T` prints the
**effective** configuration (and validates the syntax; `sshd -t` checks only).

```text
port 22
permitrootlogin prohibit-password
passwordauthentication no
kexalgorithms sntrup761x25519-sha512@openssh.com,curve25519-sha256
```

> Two caveats: run it **as root** (unprivileged users get
> `sshd: no hostkeys available -- exiting` or an incomplete dump), and plain
> `sshd -T` does not evaluate `Match` blocks. To see what a specific connection
> gets, supply the connection context:
>
> ```bash
> sudo sshd -T -C user=deploy,host=build01,addr=10.0.3.42 | grep -iE 'passwordauth|forced'
> ```
>
> Same idea elsewhere: `nginx -T`, `apachectl -S`, `postconf -n`, `sysctl -a`,
> `systemctl cat <unit>`.

### `getent` and `logger` — verify NSS and the log path

`getent` queries through NSS exactly as an application would, so it proves
whether LDAP/SSSD, `/etc/passwd` or DNS is answering — `grep` on the flat file
does not.

```bash
getent passwd root
getent group root
getent passwd deploy || echo "user not resolvable via NSS"
getent hosts db01
grep -E '^(passwd|group|hosts):' /etc/nsswitch.conf
```

```text
root:x:0:0:root:/root:/bin/bash
root:x:0:
```

> An empty result for a user that exists in LDAP means the NSS chain is broken
> (`sssd` down, `nsswitch.conf` missing the source), which surfaces as
> "permission denied" and "user does not exist" in unrelated services.

`logger` writes a message through the same path your applications use — the way
to test that journald, rsyslog or a shipper is actually receiving anything:

```bash
logger -p user.err "test message from $(hostname) at $(date -Is)"
journalctl -p err -n 5 --since "1 min ago"
logger -t myapp -p local0.warning "tagged test"
```

> Exit status 0 with nothing appearing in `journalctl` isolates the fault to the
> logging pipeline rather than the application.

### What changed recently?

```bash
# Debian/Ubuntu
grep -E ' (install|upgrade|remove) ' /var/log/dpkg.log | tail -20
zless /var/log/apt/history.log
sudo debsums -c            # changed files of installed packages (package: debsums)

# RHEL family
sudo dnf history list | head
sudo dnf history info last
sudo rpm -Va | head        # verify all installed files

# Distro-independent
sudo find /etc -newermt '-2 days' -type f -ls
ls -lt /etc | head
```

```text
2026-08-19 06:15:04 upgrade nginx:amd64 1.26.0-2 1.26.2-1
2026-08-19 06:15:09 install libssl3t64:amd64 <none> 3.5.1-1
```

```bash
sudo etckeeper vcs log --oneline -5          # if /etc is under etckeeper
ansible-playbook site.yml --check --diff     # config-management drift, read-only
```

> "What changed in the last 48 hours" answers more outages than any live metric.

## 9. Boot and kernel issues

### `journalctl -xb`

Everything from the current boot. `-b -1` = previous boot — the one that
crashed.

```text
Aug 19 19:36:41 web01 kernel: Linux version 6.12.48-amd64 (debian-kernel@lists.debian.org)
Aug 19 19:36:44 web01 systemd[1]: Starting systemd-udevd.service...
Aug 19 19:37:02 web01 systemd[1]: Timed out waiting for device /dev/disk/by-uuid/3f1b8c2e-...
Aug 19 19:37:02 web01 systemd[1]: Dependency failed for /var/lib/docker.
```

> A timed-out `by-uuid` device is the classic broken-`/etc/fstab` symptom after
> a disk swap. Check persistence before relying on `-b -1`:
>
> ```bash
> [ -d /var/log/journal ] && echo persistent || echo "volatile — /run/log/journal, lost on reboot"
> journalctl --list-boots | wc -l
> systemd-analyze cat-config systemd/journald.conf | grep -i '^Storage'
> ```
>
> The default is `Storage=auto`, which means persistence depends on whether
> `/var/log/journal` **exists** — so grepping the config file alone is not
> conclusive, and a commented `#Storage=auto` line tells you nothing. Create the
> directory and `systemctl restart systemd-journald` to make it persistent.
> Persistent journals across reboots otherwise require `Storage=persistent` in
> `/etc/systemd/journald.conf` — otherwise `-b -1` returns
> `Specifying boot ID or boot offset has no effect, no persistent journal was found`.

### `dmesg -T | tail` for boot faults

Kernel messages of the running system — see §1.

### `grubby --default-kernel` (RHEL family only)

`grubby --default` alone is not a valid option.

```text
/boot/vmlinuz-5.14.0-503.11.1.el9_5.x86_64
```

```bash
sudo grubby --info=ALL | head -20        # all boot entries with args
sudo grubby --set-default /boot/vmlinuz-5.14.0-427.el9.x86_64
sudo grubby --update-kernel=ALL --args="systemd.unified_cgroup_hierarchy=1"
```

> **Debian/Ubuntu equivalent** (no `grubby` there):

```bash
grep -E '^\s*(menuentry|submenu)' /boot/grub/grub.cfg | head
sudo grub-set-default 'gnulinux-advanced-.../gnulinux-6.12.44-amd64-...'
sudoedit /etc/default/grub && sudo update-grub
```

### `lsinitramfs` / `lsinitrd`

`lsinitrd /boot` fails — `/boot` is a directory; the tools expect an image file.

```bash
# Debian / Ubuntu (initramfs-tools)
lsinitramfs /boot/initrd.img-$(uname -r) | grep -E 'nvme|virtio|crypt' | head
sudo update-initramfs -u -k all

# RHEL family (dracut)
lsinitrd                       # defaults to the running kernel's image
lsinitrd /boot/initramfs-$(uname -r).img | head
sudo dracut -f --regenerate-all
```

```text
usr/lib/modules/6.12.48-amd64/kernel/drivers/block/virtio_blk.ko
usr/lib/modules/6.12.48-amd64/kernel/drivers/nvme/host/nvme.ko
```

> A missing storage driver in the initramfs is the reason for
> `ALERT! UUID=... does not exist. Dropping to a shell!`.

### `ls -l /boot`

Kernels, initramfs images and GRUB config. A full `/boot` breaks kernel upgrades
silently.

```text
-rw-r--r-- 1 root root  8.4M Aug  7 16:31 initrd.img-6.12.48-amd64
-rw-r--r-- 1 root root  6.1M Jul 22 09:02 initrd.img-6.12.44-amd64
-rw-r--r-- 1 root root  9.2M Aug  7 16:30 vmlinuz-6.12.48-amd64
drwxr-xr-x 5 root root  4.0K Aug  7 16:36 grub
```

```bash
df -h /boot                                  # frequently 100% full
dpkg --list 'linux-image-*' | grep ^ii       # which kernels are installed
sudo apt autoremove --purge                  # remove obsolete kernels (Debian/Ubuntu)
```

### `fsck -fy <device>` ⚠️ dangerous as written

Never run `fsck` on a **mounted** filesystem — it can destroy it. A bare
`fsck -fy` is only safe from a rescue/live system or in single-user mode with
the target unmounted. Before any repairing run: `fsck -n` (read-only check) to
see what it *would* do, and on LVM take a snapshot first — a repair you can roll
back is a CHANGE; one you cannot is DESTRUCTIVE.

```bash
sudo umount /dev/vdb1 && sudo fsck -fy /dev/vdb1      # unmounted only
sudo tune2fs -l /dev/vda1 | grep -iE 'state|mount count|last checked|checkinterval'
```

```text
/dev/vdb1: 118/1310720 files (0.0% non-contiguous), 126322/5242880 blocks
```

> To check the **root** filesystem, boot with the kernel parameter
> `fsck.mode=force` (`fsck.repair=yes`) instead of the obsolete `/forcefsck`
> file.

#### XFS has no `fsck` — this trips people up

`fsck.xfs` exists only so that `/etc/fstab` and the boot sequence have something
to call: it is a stub that returns success without checking anything. The real
tools are different:

```bash
sudo xfs_repair -n /dev/vdb1     # dry run, reports only — filesystem must be UNMOUNTED
sudo xfs_metadump /dev/vdb1 /root/vdb1.metadump   # metadata snapshot BEFORE any real repair
sudo xfs_repair /dev/vdb1        # repair
sudo xfs_repair -L /dev/vdb1     # ⚠️ DESTRUCTIVE: zeroes the log — every transaction still in
                                 #   it is thrown away (recent writes lost); absolute last resort
xfs_db -r -c "sb 0" -c print /dev/vdb1
sudo xfs_info /mnt/data          # geometry of a MOUNTED xfs
```

```text
Phase 1 - find and verify superblock...
Phase 2 - using internal log
        - zero log...
Phase 7 - verify and correct link counts...
done
```

> On XFS the first repair step is usually to **mount and unmount it** so the
> journal replays; `xfs_repair` refuses to run on a filesystem with a dirty log
> and tells you to do exactly that. 🚨 `-L` exists for one situation only: a log
> so corrupt that both replay and repair are blocked. Run it after the
> mount-replay attempt failed, after `-n`, and after `xfs_metadump` — and on
> LVM, snapshot the LV first (`lvcreate -s`) so even the repair itself is
> undoable. Btrfs is a third case again: `btrfs check` (read-only by default,
> `--repair` is dangerous), plus `btrfs scrub start` and `btrfs device stats`
> for live health.

### Rescue and emergency mode

Append to the kernel command line in GRUB (press `e`):

| Parameter                       | Effect                                              |
| ------------------------------- | --------------------------------------------------- |
| `systemd.unit=rescue.target`    | Single-user, local filesystems mounted              |
| `systemd.unit=emergency.target` | Minimal shell, root mounted read-only               |
| `init=/bin/bash`                | No init at all — last resort, remount `rw` manually |
| `fsck.mode=force`               | Force filesystem check at boot                      |
| `nomodeset`                     | Boot past a broken graphics driver                  |

```bash
mount -o remount,rw /        # required after init=/bin/bash
```

> "Single user mode" survives as the folk name; on systemd the targets are
> `rescue.target` and `emergency.target`.

#### Kernel modules and out-of-tree drivers

After a kernel upgrade, hardware that worked yesterday is usually a module that
did not get rebuilt for the new kernel.

```bash
lsmod | head
lsmod | grep -E 'nvme|i915|nvidia'
modinfo i915 | head -5                  # version, filename, parameters, signature
sudo modprobe -r i915 && sudo modprobe i915    # reload (fails if the module is in use)
sudo modprobe -v i915 modeset=1
dkms status                             # out-of-tree modules: built for which kernels?
sudo dkms autoinstall -k $(uname -r)
sudo depmod -a && sudo update-initramfs -u
cat /proc/modules | grep -c .           # count; `lsmod` is a formatted view of this file
```

```text
nvidia-current/550.144.03, 6.12.44-amd64, x86_64: installed
nvidia-current/550.144.03, 6.12.48-amd64, x86_64: added        <-- built for old kernel only
```

> `added` rather than `installed` for the running kernel is the whole diagnosis:
> run `dkms autoinstall`, and check that the kernel *headers* package matching
> `uname -r` is present, since that is what the build needs. With Secure Boot
> on, an unsigned out-of-tree module is refused with
> `Key was rejected by service` — enrol a MOK or the module will never load,
> however cleanly it builds:
>
> ```bash
> mokutil --sb-state
> sudo mokutil --import /var/lib/dkms/mok.pub   # dkms ≥ 3; Ubuntu also ships /var/lib/shim-signed/mok/MOK.der
> # choose a one-time password, then reboot — shim's MokManager (blue console screen) asks to "Enroll MOK"
> mokutil --list-enrolled | grep -i dkms
> ```
>
> ```text
> SecureBoot enabled
> ```
>
> ⚠️ Enrollment happens on the **console during that reboot**; on a headless
> machine use the serial or virtual console, because letting the MokManager
> prompt time out silently discards the import — the key is not enrolled, the
> module stays rejected, and the `--import` must be repeated. `modprobe -r`
> returning `Module is in use` means something still has it open: `lsmod` column
> three lists the users.

#### Magic SysRq — the last resort before the power button

When the system is unresponsive but the kernel still lives, SysRq gets an
ordered shutdown instead of a hard reset. Check whether it is enabled first:

```bash
cat /proc/sys/kernel/sysrq          # 0 = off, 1 = all functions, 176 = the common subset
echo 1 | sudo tee /proc/sys/kernel/sysrq
```

```text
1
```

> Bitmask, not a scale: `2` console log level, `4` keyboard control, `8` debug
> dumps, `16` sync, `32` remount read-only, `64` signal processes, `128`
> reboot/poweroff. Ubuntu's default `176` = 128+32+16, exactly the three below.
> `1` means everything is allowed.

```bash
# ⚠️ requires a real root shell: `sudo echo s > ...` fails, the shell redirects as your user
echo s | sudo tee /proc/sysrq-trigger    # Sync — flush filesystems
echo u | sudo tee /proc/sysrq-trigger    # Unmount — remount everything read-only
echo b | sudo tee /proc/sysrq-trigger    # Boot — immediate reset, no shutdown
```

> The classic sequence is **R-E-I-S-U-B** (unRaw, tErminate, kIll, Sync,
> Unmount, reBoot), pressed as `Alt+SysRq+<key>` on a physical or virtual
> console. Over SSH only the `/proc/sysrq-trigger` file works — and only while
> the box still schedules your shell. `echo t` (task dump) and `echo w` (blocked
> tasks) into the same file are the non-destructive ones: they print stacks to
> `dmesg` and are how you find what is hung before rebooting.
> `/proc/sysrq-trigger` is write-only and root-only (`--w------- root root`),
> which is why the `sudo tee` form is required.

#### `bootctl` — UEFI systems that do not use GRUB

Many cloud images, Arch, and systemd-boot installations have no `grub.cfg` at
all.

```bash
bootctl status
bootctl list
ls /boot/efi/loader/entries/            # or /efi/loader/entries/
cat /boot/efi/loader/entries/*.conf
efibootmgr -v                           # firmware boot order, independent of the loader
```

```text
System:
     Firmware: UEFI 2.70 (EDK II 1.00)
  Secure Boot: disabled
 Boot into FW: supported

Current Boot Loader:
      Product: systemd-boot 257.2-1
```

> Editing `/etc/default/grub` on a systemd-boot system changes nothing — the
> kernel command line lives in the loader entry (`options …`) or in
> `/etc/kernel/cmdline`, applied by `kernel-install` / `bootctl update`. Check
> which loader is actually in charge before editing anything.

#### Unified Kernel Images (UKI) — when there is no cmdline file to edit

Increasingly the default on cloud images and confidential-computing setups:
kernel, initrd **and command line** ship as one signed PE binary, typically at
`/boot/efi/EFI/Linux/<machine-id>-<version>.efi`. `bootctl list` shows them as
"Type #2 (.efi)" entries.

```bash
bootctl list | head
ls /boot/efi/EFI/Linux/
ukify inspect /boot/efi/EFI/Linux/*.efi     # systemd ≥ 253; --all/--json need ≥ 255
objdump -h /boot/efi/EFI/Linux/*.efi | grep -E 'linux|initrd|cmdline'   # fallback without ukify
```

```text
.cmdline:
  size: 58 bytes
  text:
    root=UUID=3f1b8c2e-9a44-4c7d-9f31-1a2b3c4d5e6f ro quiet
```

> ❗ The troubleshooting consequence: **the kernel command line is inside the
> signed image.** Editing `/etc/default/grub`, loader entries, or
> `/etc/kernel/cmdline` alone changes nothing until the UKI is rebuilt
> (`kernel-install` / `ukify build`) — and under Secure Boot a
> boot-loader-supplied command line is ignored in favour of the embedded one.
> RHEL 10 instead uses **signed cmdline add-ons**: `.addon.efi` files dropped
> into `/boot/efi/loader/addons/` (all entries) or next to one UKI. The initrd
> is embedded too, so a `dracut`/`update-initramfs` run that does not regenerate
> the UKI fixes nothing.

#### When rescue mode asks for a password you do not have

`rescue.target` and `emergency.target` prompt for the **root password**. On
Ubuntu and Debian cloud images the root account is locked by default (`!` in
`/etc/shadow`), so both targets are a dead end:

```text
Cannot open access to console, the root account is locked.
See sudo(8) man page for details on how to use sudo.
Press Enter to continue.
```

Two unauthenticated ways in — both require console access, which is why they are
not a security hole beyond physical/hypervisor access you already have:

```bash
# 1. Replace init entirely (append to the kernel line in GRUB)
init=/bin/bash
# then, inside the shell:
mount -o remount,rw /
passwd root                  # or fix the file that broke the boot
exec /sbin/init              # or: sync; reboot -f

# 2. systemd's debug shell — a root shell on tty9, no password
systemd.debug_shell=1
# switch with Ctrl+Alt+F9; persistent equivalent:
sudo systemctl enable debug-shell.service
```

> Leave `debug-shell.service` **disabled** on any machine you care about: it is
> a permanent passwordless root shell on a console. Enable it for a boot, fix
> the problem, disable it again. On cloud instances the serial console (AWS EC2
> Serial Console, Azure/GCP equivalents) is usually the faster route — you get
> the same GRUB prompt without touching the hypervisor.

## 10. Common problems — quick playbooks

| Symptom                                     | First commands                                                                                           | Typical fix                                                                                                                                                         |
| ------------------------------------------- | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **System slow**                             | `uptime`, `top`, `vmstat 1`, `iostat -xz 1`, `grep . /proc/pressure/*`                                   | Depends on which resource stalls — follow the row below that matches                                                                                                |
| **High load, low CPU**                      | `ps -eo state,pid,cmd \| grep '^D'` (I/O wait), `iostat -xz 1`, `dmesg -T`                               | Fix the slow device or hung NFS mount (§3); confirm saturation with PSI (§2), check `dmesg` for a dying disk                                                        |
| **High CPU**                                | `ps aux --sort=-%cpu \| head`, `mpstat -P ALL 1`, `pidstat 1`, `perf top`                                | Profile it (§18) and fix the code path; `renice`/`taskset` only buys time                                                                                           |
| **Out of memory**                           | `free -h`, `journalctl -k -g "out of memory"`, `ps aux --sort=-%mem \| head`, `systemd-cgtop`            | Cap the offender with `MemoryMax=`, fix the leak, add swap as a stopgap                                                                                             |
| **Disk full**                               | `df -h`, **`df -i`**, `du -xh --max-depth=1 / \| sort -h`, `sudo lsof +L1`                               | `journalctl --vacuum-time=3d`, `apt autoremove --purge`, truncate deleted-but-open files via `/proc/<pid>/fd/<n>`                                                   |
| **Inodes full, bytes free**                 | `df -i`, `find /var -xdev -type f \| wc -l`                                                              | Delete the small-file flood (session/cache dirs). ext4 fixes the inode count at mkfs (recreate to raise it); XFS grows inodes dynamically, Btrfs has no fixed table |
| **Service will not start**                  | `systemctl status <u>`, `journalctl -u <u> -xe`, `systemd-analyze verify <u>.service`, `<binary> -t`     | Fix the config error the log names, then `systemctl restart <u>`                                                                                                    |
| **Port already in use**                     | `sudo ss -tulnp \| grep :443`                                                                            | `systemctl stop <conflicting-service>`; 🔴 `fuser -k 443/tcp` **only** if no unit owns it — SIGKILL, no graceful stop, no restart                                   |
| **Service starts nowhere, no clear error**  | `systemctl is-enabled <u>` (`masked`?), `systemctl list-unit-files --state=masked`                       | `systemctl unmask <u> && systemctl enable --now <u>`                                                                                                                |
| **Config change must not drop connections** | `<binary> -t && systemctl reload <u>`, `systemctl show <u> -p ExecReload`                                | `reload`, never `restart`; `reload-or-restart` when `ExecReload` is absent                                                                                          |
| **Cannot connect (client side)**            | `ip -br a`, `ip r get <ip>`, `getent hosts <name>`, `nc -zv <host> <port>`, `mtr -rwc 10 <host>`         | Whichever step failed: bring the link up, add the route, fix DNS, open the path                                                                                     |
| **Cannot connect (server side)**            | `ss -tulnp` (bound to 127.0.0.1?), `systemctl list-sockets`, `ufw status` / `nft list ruleset`           | Bind to `0.0.0.0`/the real address, or open the firewall port — not both blindly                                                                                    |
| **`Cannot assign requested address`**       | `sysctl net.ipv4.ip_local_port_range`, `ss -s`, `ss -tan state time-wait \| wc -l`                       | Enable keep-alive/pooling in the app first; then widen the port range; `tcp_tw_reuse=1` only as a measured last resort (§6)                                         |
| **DNS broken**                              | `resolvectl status`, `dig @<server> <name>`, `cat /etc/hosts`, `getent hosts <name>`                     | Remove the stale `/etc/hosts` entry, or point `resolved` at a working server and `resolvectl flush-caches`                                                          |
| **Permission denied**                       | `namei -l <path>`, `ls -l`, `id`, `sudo -l`, `getfacl <path>`, `ausearch -m avc -ts recent`, `aa-status` | Fix the one missing `x` on a parent dir, the group (re-login!), the ACL, or relabel with `restorecon -Rv`                                                           |
| **Too many open files**                     | `ulimit -n`, `cat /proc/<pid>/limits`, `ls /proc/<pid>/fd \| wc -l`, `sysctl fs.file-nr`                 | `LimitNOFILE=` in the unit + `daemon-reload` + restart; a rising count is an fd leak, not a limit problem                                                           |
| **Boot hangs**                              | `journalctl -xb -1`, `systemd-analyze blame`, `dmesg -T`, rescue target                                  | Usually a bad `/etc/fstab` entry — add `nofail`, or fix the UUID                                                                                                    |
| **Rescue mode rejects the root password**   | root account locked on cloud images                                                                      | Boot with `init=/bin/bash` or `systemd.debug_shell=1` (tty9)                                                                                                        |
| **Slow boot**                               | `systemd-analyze`, `systemd-analyze blame`, `systemd-analyze critical-chain`                             | Disable the unit that dominates the chain (often `NetworkManager-wait-online`)                                                                                      |
| **Clock wrong / TLS errors**                | `timedatectl`, `chronyc sources -v`                                                                      | `timedatectl set-ntp true`, or point chrony at a reachable server                                                                                                   |
| **TLS handshake fails**                     | `openssl s_client -connect <h>:443 -servername <h> </dev/null`, `curl -Iv`, `timedatectl`                | Renew the cert, ship the intermediate chain, or fix the clock                                                                                                       |
| **Container `Exited (143)`**                | `docker logs --tail 50 <c>`, `journalctl -u <unit>`                                                      | Nothing to fix — 143 = 128+15 (SIGTERM), a normal, graceful stop                                                                                                    |
| **Container `Exited (137)`**                | `docker inspect -f '{{.State.OOMKilled}}' <c>`, `dmesg -T \| grep -i oom-killer`                         | Raise the container memory limit or fix the leak — 137 = SIGKILL                                                                                                    |
| **Container slow, host idle**               | `grep nr_throttled /sys/fs/cgroup/cpu.stat`                                                              | Raise the CPU quota (`cpu.max`, k8s limits) — it is being throttled                                                                                                 |
| **`Volume group not found`**                | `sudo pvs`, `sudo vgs`, `sudo lvs`, `dmesg -T \| grep -i device`                                         | `vgchange -ay`; bring the missing PV back online first                                                                                                              |
| **Driver gone after kernel update**         | `dkms status`, `lsmod \| grep <drv>`, `modinfo <drv>`                                                    | `dkms autoinstall -k $(uname -r)`, install matching headers, `depmod -a`                                                                                            |
| **`rm -f` fails as root**                   | `lsattr <file>`                                                                                          | `chattr -i <file>`                                                                                                                                                  |
| **Process stuck**                           | `cat /proc/<pid>/stack`, `sudo strace -p <pid> -f -tt`, `sudo gdb -p <pid> -batch -ex bt`                | Kill it only after capturing the stack — a `D`-state process ignores `SIGKILL` until the I/O returns                                                                |

> The fix column is the *usual* resolution, not a script to paste. Confirm the
> diagnosis in column two first: the same symptom has several causes, and the
> wrong fix applied confidently is how a slow service becomes an outage.
>
> **On copy-pasting from this table:** the `\|` you see in the raw Markdown is
> the GFM escape for a pipe inside a table cell — it is required, and renderers
> display it as a plain `|`. Copy from the *rendered* table (or from the
> sections above, where the same commands appear unescaped in code blocks), not
> from the raw source.

```console
# "Port already in use", resolved in two commands
$ sudo ss -tulnp | grep :443
tcp LISTEN 0 511 0.0.0.0:443 0.0.0.0:* users:(("httpd",pid=3901,fd=4))
$ sudo systemctl stop httpd && sudo systemctl restart nginx
```

## 11. Handy one-liners

### Open files of a process / port

```bash
sudo lsof -nP -p 3187 | head
sudo lsof -nP -iTCP -sTCP:LISTEN
sudo lsof -nP /var/log/nginx/access.log
sudo fuser -v 443/tcp
```

> 🔴 **DISRUPTIVE: `fuser -k` kills, it does not stop.** It sends SIGKILL to
> every process holding the resource — no graceful shutdown, no flush, no
> supervisor restart — and on a mountpoint (`fuser -km /mnt`) that can be every
> session with a shell open there. If a systemd unit owns the port,
> `systemctl stop` is the correct command; `-k` is for orphans nothing else can
> reach. Run `fuser -v` first to see *what* you would kill, and prefer
> `fuser -k -TERM 443/tcp` so the process can close cleanly.

```text
COMMAND  PID     USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
nginx    831 www-data    6u  IPv4  28104      0t0  TCP *:443 (LISTEN)
```

> `lsof -nP` without a filter lists **every** open file on the system —
> thousands of lines. Always narrow it with `-p`, `-i`, `-u` or a path.

### Largest files and directories

```bash
sudo find / -xdev -type f -size +100M -printf '%s\t%p\n' | sort -rn | head
du -xh --max-depth=1 /var | sort -h | tail
```

```text
5368709120	/var/lib/mysql/ibdata1
4404019200	/var/log/journal/9f1e2d/system@0005.journal
```

Interactive — never put these in a script or a monitoring check, they wait for a
keypress:

```bash
ncdu -x /                      # browse and delete; -o writes a scan for later
duf                            # df replacement, grouped and colourised
atop / htop / iotop -o
```

### Live log watching

```bash
journalctl -f -u nginx
journalctl -f -p warning
tail -F /var/log/nginx/error.log          # -F survives log rotation
multitail /var/log/nginx/{access,error}.log
```

> Use `tail -F` (capital F), not `-f`: after `logrotate` runs, `-f` keeps
> following the old, deleted inode and goes silent.

### System overview

```bash
inxi -Fxz            # full hardware/software summary, sanitised
atop -r /var/log/atop/atop_20260819    # replay a past interval
sar -u -f /var/log/sysstat/sa19        # historical CPU
uname -a; nproc; free -h; df -h /
```

```text
System:    Host: web01 Kernel: 6.12.48-amd64 x86_64 Console: tty 0 Distro: Debian GNU/Linux 13
Machine:   Type: KVM System: QEMU product: Standard PC (Q35 + ICH9, 2009)
CPU:       8-core Intel Xeon (-MCP-) speed: 2100 MHz
Memory:    7.75 GiB used: 4.18 GiB (53.9%)
```

### Run long jobs in a persistent session

```bash
tmux new -s maint          # detach: Ctrl+b then d;  reattach: tmux attach -t maint
screen -S maint            # detach: Ctrl+a then d;  reattach: screen -r maint
tmux ls
nohup ./long-job.sh > job.log 2>&1 &     # no session, but survives the hangup
```

> `fsck`, `xfs_repair`, `ncdu` on a big filesystem, `atop -w`, a package upgrade
> — all of these die with your SSH connection if you run them bare. An
> interrupted `fsck` or upgrade is far worse than a slow one, so start the
> session *before* the command, not after the timeout.

<!-- -->

> `atop` is the only tool here that keeps **historical per-process** data,
> including processes that already exited — invaluable for "the box was slow at
> 03:00 last night".

### Quick service dependency and startup analysis

```bash
systemd-analyze
systemd-analyze blame | head
systemd-analyze critical-chain
```

```text
Startup finished in 3.412s (kernel) + 18.902s (userspace) = 22.315s
graphical.target reached after 18.884s in userspace.
```

```text
9.104s NetworkManager-wait-online.service
4.221s docker.service
1.882s postgresql@17-main.service
```

## 12. Containers — Docker, Podman, Kubernetes runtimes

Everything in Part I still applies inside a container, but three things change:
the process you care about is in another namespace, the limits come from a
cgroup rather than from `/etc/security/limits.conf`, and half your tools are not
installed in the image.

### What is running, and why did it stop

```bash
docker ps -a --format "table {{.Names}}\t{{.Status}}\t{{.Ports}}"
docker logs --tail 50 --timestamps <container>
docker inspect -f '{{.State.ExitCode}} {{.State.OOMKilled}} {{.HostConfig.Memory}}' <container>
docker stats --no-stream
docker system df -v                     # where the disk went: images, volumes, build cache
podman ps -a          # same flags; add --external to see buildah/CRI containers
```

```text
NAMES     STATUS                        PORTS
api       Up 3 hours                    0.0.0.0:8080->8080/tcp
worker    Exited (137) 12 minutes ago
```

```text
137 true 536870912
```

> **Exit 137 = 128 + 9 (SIGKILL), and `OOMKilled: true` names the reason.** The
> container hit its own memory limit, not the host's — the host may have plenty
> free. Confirm from the host side with `dmesg -T | grep -i 'oom-killer'`, then
> either raise the limit or fix the application. Exit 139 is 128+11 (SIGSEGV);
> exit 143 is 128+15 (SIGTERM), i.e. a normal stop. `docker system df -v`
> regularly finds tens of gigabytes of dangling build cache —
> `docker builder prune` and `docker image prune -a` reclaim it.

### Kubernetes nodes: `crictl` when `kubectl` cannot help

On a node, `crictl` talks to containerd/CRI-O directly and still works when the
API server or kubelet does not.

```bash
sudo crictl ps -a
sudo crictl logs --tail 50 <container-id>
sudo crictl inspect <container-id> | jq '.status.state, .status.exitCode'
sudo crictl images; sudo crictl imagefsinfo
sudo journalctl -u kubelet -xe
```

```text
CONTAINER      IMAGE      STATE      NAME      ATTEMPT   POD ID
9f1e2d3c4b5a   nginx      Running    web       0         7b2d40a1c9e2
```

> `crictl` needs a runtime endpoint; if it complains, set it once:
> `sudo crictl config --set runtime-endpoint=unix:///run/containerd/containerd.sock`.
> A pod stuck in `CrashLoopBackOff` with nothing in `kubectl logs` usually has
> the answer in `crictl logs` of the *previous* attempt, or in the kubelet
> journal.

### Entering the container's namespaces from the host

The most useful trick in container debugging: your host tools, the container's
view.

```bash
PID=$(docker inspect -f '{{.State.Pid}}' <container>)
sudo nsenter -t $PID -n ip -br a          # container's network stack, using the HOST's ip
sudo nsenter -t $PID -n ss -tulnp
sudo nsenter -t $PID -m -p ls -l /proc/1/root
sudo nsenter -t $PID -a /bin/sh           # all namespaces — a shell "inside"
lsns -p $PID                              # which namespaces this PID is in
```

```text
lo               UNKNOWN        127.0.0.1/8
eth0             UP             172.17.0.4/16
```

> This is how you run `ss`, `tcpdump` or `ip` against a distroless image that
> contains none of them. `-n` alone (network namespace) covers most connectivity
> questions and is the safest. Note that `ip netns list` shows **nothing** for
> Docker/Podman containers: they do not create the `/var/run/netns` symlinks
> `ip netns` reads. Bind one in if you need it:
> `sudo ln -sfT /proc/$PID/ns/net /var/run/netns/<name>`.
>
> **Rootless Podman** differs: containers live in the *user's* namespaces.
> `sudo nsenter -t <PID>` still works against the real PID, but the docker-style
> host paths do not — prefer `podman exec`, `podman unshare` (a shell inside the
> user namespace), and `journalctl --user -u <name>.service` for Quadlet/user
> units. Published ports are held by the userspace forwarder
> (`pasta`/`rootlessport`), so `ss -tulnp` on the host names *that* process as
> the owner, not the container.

### Container limits and pressure

```bash
cat /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.current    # inside the container
cat /sys/fs/cgroup/memory.pressure
cat /sys/fs/cgroup/cpu.max                                     # "quota period", max = unlimited
grep -E 'nr_throttled|throttled_usec' /sys/fs/cgroup/cpu.stat
```

```text
536870912
529534976
```

```text
nr_throttled 41204
throttled_usec 918204331
```

> Rising `nr_throttled` is CPU **throttling**: the container is being stopped at
> its quota every period, which feels exactly like a slow application while host
> CPU sits idle. That single counter explains most "it is fast on my laptop,
> slow in Kubernetes" reports.

## 13. Best practices

- **Know what you fix.** Understand the root cause before you change anything.
- **Back up before changes.** `cp -a /etc/nginx/nginx.conf{,.$(date +%F)}` costs
  one second.
- **Validate before restarting.** `nginx -t`, `sshd -t`, `visudo -c`,
  `systemd-analyze verify`.
- **Keep a second session open** when touching SSH, firewall or network config —
  and test the new config from the *second* session before closing the first.
- **Use `less`, know your environment.** `journalctl` and `systemctl` page
  automatically.
- **Keep the system updated,** but read `apt list --upgradable` /
  `dnf updateinfo` first.
- **Monitor and alert** on disk (bytes *and* inodes), load, memory, service
  state, cert expiry.
- **Document and share.** A short incident note beats a perfect memory six
  months later.

> A calm mind + a clear process = fast resolution. Observe → Analyse → Isolate →
> Fix → Verify → Monitor → Repeat.

## Part II — Performance analysis

> Adapted from Brendan Gregg's *Linux Performance Tools* tutorial (O'Reilly
> Velocity, Santa Clara 2015 — 142 slides,
> [PDF](https://www.brendangregg.com/Slides/Velocity2015_LinuxPerfTools.pdf),
> [video](https://www.youtube.com/watch?v=FJW8nGV4jxY)), restated in my own
> words and updated to 2026 practice. Where the deck is now dated (ftrace
> front-ends, ktap, dtrace4linux, nicstat), the modern replacement is named.
>
> Part I answers *"is it broken?"*. Part II answers *"why is it slow?"* — a
> different question that needs a different toolkit.

## 14. Methodologies — start with questions, not tools

The central argument of the tutorial: dozens of tools exist, so the scarce skill
is not knowing tools but knowing **which question you are answering**. A
methodology gives you a starting point, a procedure, and — crucially — an ending
point.

### Anti-methods to recognise in yourself

| Anti-method            | What it looks like                                                                                                                                                                                                           |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Streetlight**        | Using the tools you happen to know, or that came up in a web search, rather than the ones that measure the suspected resource. Named after the drunk searching for his keys under the lamp post because the light is better. |
| **Random change**      | Tweaking sysctls and config values semi-randomly and re-testing, hoping something helps. Slow, and it leaves landmines behind.                                                                                               |
| **Blame someone else** | Forming a hypothesis about a component you do *not* own, and handing the ticket over without evidence.                                                                                                                       |

### Problem Statement Method — ask these first

1. What makes you think there is a performance problem?
2. Has this system ever performed well?
3. What changed recently — software, hardware, configuration, load?
4. Can the degradation be expressed as latency or run time (not just "slow")?
5. Does it affect other people or applications, or only you?
6. What exactly is the environment — versions, instance type, configuration?

> Answering these six resolves a surprising share of tickets before any tool is
> opened. Question 3 is the highest-yield one; see the "what changed?" commands
> in §8.

### Workload Characterisation Method

Describe the load, not the system: **who** is causing it (PID, user, IP),
**why** (code path, call stack), **what** the load is (rates, sizes, types) and
**how it changes over time**. A workload problem is fixed by removing
unnecessary work — which is usually cheaper and more effective than tuning the
resource to absorb it.

### The USE Method

For **every** resource, check three things:

- **Utilisation** — percentage of time the resource was busy
- **Saturation** — how much extra work is queued and waiting
- **Errors** — error counts

Resources include CPUs, memory capacity, storage devices, network interfaces,
controllers and the busses between them. Work through them in a fixed order; the
first resource with poor numbers in all three is almost always the bottleneck.

| Resource         | Utilisation                  | Saturation                                                      | Errors                         |
| ---------------- | ---------------------------- | --------------------------------------------------------------- | ------------------------------ |
| CPU              | `mpstat -P ALL 1` (`%idle`)  | `vmstat 1` (`r`), `/proc/pressure/cpu`                          | `perf`, MCE in `dmesg -T`      |
| Memory           | `free -h`, `vmstat 1`        | `vmstat 1` (`si`/`so`), `/proc/pressure/memory`, OOM in `dmesg` | `dmesg -T \| grep -i edac`     |
| Disk             | `iostat -xz 1` (`%util`)     | `iostat -xz 1` (`aqu-sz`, `await`), `/proc/pressure/io`         | `smartctl -A`, `dmesg -T`      |
| Network          | `sar -n DEV 1`, `ip -s link` | `sar -n EDEV 1`, `ss -s`, drops                                 | `ip -s link` (errors), `nstat` |
| File descriptors | `sysctl fs.file-nr`          | —                                                               | `ulimit -n` hits in app logs   |

> Full checklist: <https://www.brendangregg.com/USEmethod/use-linux.html>

### Off-CPU analysis

On-CPU profiling only explains time spent **running**. When a thread is slow
because it is blocked — on disk, on a lock, on a socket, on the run queue — the
CPU profile shows nothing. Off-CPU analysis measures the blocked time and its
stack traces instead. Together they cover the whole thread lifecycle.

### CPU Profile Method

Take a CPU profile, then make sure you understand **every** component consuming
more than ~1%. It is dumb and it works: unexplained CPU consumers found this way
are frequently the bug.

### RTFM Method

When you do not understand a metric, in rough order of yield: man pages, books,
source code, web search, colleagues, conference slides and videos, support, and
finally experimentation — apply a known load and see which counters move.

## 15. Tool types and their risk

| Type              | What it does           | Risk                                                |
| ----------------- | ---------------------- | --------------------------------------------------- |
| **Observability** | Watches activity       | Usually safe; watch the overhead of the tool itself |
| **Benchmarking**  | Applies synthetic load | Dangerous in production — causes contention         |
| **Tuning**        | Changes settings       | Dangerous — may hurt later, under different load    |
| **Static**        | Inspects configuration | Safe, and can be done while everything is fine      |

> Two things that follow from this table: do your **static** checks *before* the
> incident, and never run a benchmark on a production host to "see if it's
> slow".

### The tool tiers

- **Basic:** `uptime`, `top`/`htop`, `vmstat`, `iostat`, `mpstat`, `free`, `ps`
- **Intermediate:** `strace`, `tcpdump`, `pidstat`, `sar`, `swapon`, `lsof`,
  `ss`, `nstat`
- **Advanced:** `perf`, `bpftrace`/`bcc`, `ftrace`, `slabtop`, `pcstat`,
  `ethtool`, `blktrace`, `tiptop`, `rdmsr`

> Learn the command-line tools even if your daily work happens in Grafana or a
> cloud console: the GUI is displaying these same kernel counters, usually with
> less documentation and fewer options than the CLI.

### Crisis tools — install them *before* you need them

```bash
# Debian / Ubuntu
sudo apt install procps sysstat iproute2 lsof numactl bpfcc-tools bpftrace \
     linux-perf trace-cmd nicstat ethtool tcpdump atop iotop-c

# RHEL / Rocky
sudo dnf install procps-ng sysstat iproute lsof numactl bcc-tools bpftrace \
     perf trace-cmd ethtool tcpdump atop iotop
```

> A container or minimal image with none of these installed is the worst place
> to be at 03:00. Bake them into the base image, or keep a debug sidecar image
> ready.

## 16. The first 60 seconds

The companion checklist to the tutorial. Ten commands, one minute, and you will
have ruled out most classes of problem — as much by what they *don't* show as by
what they do.

```bash
uptime                  # load trend: rising, falling or flat?
dmesg -T | tail -20     # OOM kills, link flaps, filesystem errors
vmstat 1                # r, free, si/so, wa, us/sy split
mpstat -P ALL 1         # one hot core vs. all cores busy
pidstat 1               # which process, sustained over time
iostat -xz 1            # per-device await, aqu-sz, %util
free -h                 # available memory, swap activity
sar -n DEV 1            # interface throughput vs. link speed
sar -n TCP,ETCP 1       # active/passive opens, retransmits
top                     # confirm the picture, look for surprises
```

Reading them together:

| Observation                  | Likely direction                                    |
| ---------------------------- | --------------------------------------------------- |
| `r` > cores, high `us`       | CPU-bound application — profile it (§18)            |
| High `wa`, high `await`      | Storage bottleneck — characterise the disk workload |
| `si`/`so` non-zero           | Memory pressure, real swapping                      |
| High `sy`, high syscall rate | Kernel/syscall overhead — trace it (§19)            |
| Everything idle, still slow  | It is off-CPU: locks, remote calls, DNS, GC pauses  |
| High `%steal`                | The hypervisor is the problem, not your host        |

## 17. Further observability tools

### `strace -ttT -p <PID>` ⚠️ extreme overhead

System-call tracer. `-tt` microsecond timestamps, `-T` time spent in each call,
`-f` follow children, `-c` summary counts instead of a firehose.

```text
1408393285.779746 getgroups(0, NULL)              = 1 <0.000014>
1408393285.780797 close(3)                        = 0 <0.000011>
1408393285.781338 write(1, "hello\n", 6)          = 6 <0.000021>
```

```text
% time     seconds  usecs/call     calls    errors syscall
------ ----------- ----------- --------- --------- ----------------
 71.02    0.412034          82      5024        12 futex
 18.44    0.106981          21      5091           read
```

> It is `ptrace`-based: every traced call stops the process twice. Slowdowns of
> 10–100× are normal, so **never** attach it casually to a busy production
> process. Lower-overhead alternatives:
>
> ```bash
> sudo perf trace -p <PID>            # perf's strace: ring-buffer based, no ptrace stop per call
> sudo perf trace -s -p <PID>         # summary only
> sudo bpftrace -e 'tracepoint:raw_syscalls:sys_enter { @[comm] = count(); }'
> ```
>
> `perf trace` costs a few percent where `strace` costs multiples, because it
> never stops the process — but it is still not free on a syscall-heavy
> workload. Measure on one instance before attaching it fleet-wide.

### `tcpdump -i <if> -w /tmp/out.pcap`

Capture packets now, analyse later (Wireshark, `tshark`, `tcpdump -nr`).

```text
tcpdump: listening on eno1, link-type EN10MB (Ethernet), capture size 262144 bytes
^C7985 packets captured
8996 packets received by filter
1010 packets dropped by kernel
```

```text
20:41:05.038437 IP 10.0.3.21.22 > 10.0.3.42.46425: Flags [P.], seq 1801:1849, length 48
20:41:05.038533 IP 10.0.3.42.46425 > 10.0.3.21.22: Flags [.], ack 1849, win 501
```

> `packets dropped by kernel` means the capture itself lost data — narrow the
> filter (`port 443`), raise `-B`, or capture on a quieter interface. Always
> prefer a filter expression plus `-c <count>` over an open-ended capture on a
> busy host.

### `sar` — the historical record

The System Activity Reporter records the same counters continuously, so you can
answer questions about **last night** instead of only about now.

```bash
sar -u 1 3                 # CPU, live
sar -n DEV 1               # per-interface throughput
sar -n TCP,ETCP 1          # connection rates and retransmits
sar -d -p 1                # per-device disk, friendly names
sar -r 1                   # memory
sar -q 1                   # run-queue and load
sar -f /var/log/sysstat/sa19 -u    # replay the 19th
```

```text
09:10:44 PM     IFACE   rxpck/s   txpck/s    rxkB/s    txkB/s
09:10:45 PM      eno1   4114.00   4186.00   4537.46  28513.24

09:10:44 PM  active/s passive/s    iseg/s    oseg/s
09:10:45 PM     12.00      3.00   4107.00  22511.00

09:10:44 PM  atmptf/s estres/s retrans/s isegerr/s   orsts/s
09:10:45 PM      0.00     0.00      1.00      0.00      1.00
```

> Non-zero `retrans/s` alongside normal throughput points at the network path,
> not the host. On Debian/Ubuntu, collection is **off** until you set
> `ENABLED="true"` in `/etc/default/sysstat` and enable the `sysstat` timer.

### `swapon --show` / `swapon -s`

Swap devices in use.

```text
NAME      TYPE      SIZE USED PRIO
/dev/vda2 partition   2G  50M   -2
```

> No output at all means no swap is configured. That does not make an OOM kill
> instant: the kernel still reclaims page cache and other file-backed memory
> first (visible as climbing `memory` PSI and refault churn). But with nowhere
> to page anonymous memory out to, the path from pressure to the OOM killer is
> short — there is no swap buffer to absorb a spike.

### `ss -mopi` — sockets in depth

Beyond `-tulnp`: memory per socket, timers, owning process, and TCP internals
(RTT, congestion window, retransmits).

```text
ESTAB  0  0   10.0.3.21:22   10.0.3.42:4532   users:(("sshd",pid=4211,fd=3))
	 skmem:(r0,rb131072,t0,tb87040,f0,w0,o0,bl0,d0)
	 cubic wscale:7,7 rto:268 rtt:71.5/3 cwnd:10 send 1.5Mbps retrans:0/3 rcv_space:14480
```

> A large `rtt` with a small `cwnd` is a network-limited connection; growing
> `retrans` means loss. `ss -s` gives the socket summary, `nstat -az` the full
> counter set.

### `nstat` — the modern replacement for `netstat -s`

```text
TcpExtTCPSynRetrans             184                0.0
TcpRetransSegs                  223                0.0
TcpExtListenOverflows            12                0.0
```

> `ListenOverflows` and `ListenDrops` mean the accept backlog is full —
> connections are being dropped before your application ever sees them.
> `netstat -s` shows the same data in a much longer format; `nicstat` is
> effectively obsolete, use `sar -n DEV` or `ip -s link`.

### `slabtop -o`

Kernel slab allocator memory — where "missing" kernel memory usually hides
(dentries, inodes, network buffers).

```text
 Active / Total Objects (% used)    : 50688 / 51925 (97.6%)
 Active / Total Size (% used)       : 13987.70K / 14410.39K (97.1%)

  OBJS ACTIVE  USE OBJ SIZE  SLABS OBJ/SLAB CACHE SIZE NAME
 13350  13350 100%    0.13K    445       30      1780K kernfs_node_cache
  4956   4956 100%    0.57K    354       14      2832K radix_tree_node
```

> Millions of `dentry` or `*_inode_cache` objects usually mean an application is
> stat-ing or opening files at a high rate. Raw data: `/proc/slabinfo`,
> `/proc/meminfo` (`Slab`, `SReclaimable`).

### `pcstat` / `vmtouch` — page-cache residency

Shows how much of a given file is actually cached in memory (via `mincore(2)`) —
the missing link when a database is "randomly" slow.

```text
|----------+----------------+------------+-----------+---------|
| Name     | Size           | Pages      | Cached    | Percent |
|----------+----------------+------------+-----------+---------|
| data00   | 104857600      | 25600      | 25600     | 100.000 |
| data05   | 104857600      | 25600      | 0         | 000.000 |
|----------+----------------+------------+-----------+---------|
```

### `ltrace`, `ethtool`, `blktrace`, `tiptop`

```bash
ltrace -p <PID>                  # library calls; same ptrace overhead caveat as strace
ethtool eno1                     # negotiated link speed and duplex
ethtool -S eno1 | grep -i drop   # NIC-level counters
ethtool -g eno1                  # ring buffer sizes
sudo blktrace -d /dev/vda -o - | blkparse -i -   # block layer event trace
tiptop                           # top-like view of PMCs (IPC, cache misses)
```

```text
	Speed: 10000Mb/s
	Duplex: Full
	Link detected: yes
```

> A gigabit-negotiated link on a 10G port, or `Duplex: Half`, explains an entire
> class of "the network is slow" tickets — and `ethtool` finds it in one second.

## 18. Profiling — where is the CPU time going?

CPU profiling samples stack traces at a fixed interval. The overhead is low and
predictable, and the accuracy is coarse but almost always sufficient.

### `perf record` / `perf report`

```bash
sudo perf record -F 99 -ag -- sleep 30      # 99 Hz, all CPUs, with stacks, 30 s
sudo perf report -n --stdio | head -40
sudo perf record -F 99 -p <PID> -g -- sleep 30    # one process only
```

```text
[ perf record: Woken up 9 times to write data ]
[ perf record: Captured and wrote 2.745 MB perf.data (~119930 samples) ]
```

```text
# Samples: 118K of event 'cpu-clock'
# Overhead  Samples  Command  Shared Object      Symbol
# ........  .......  .......  .................  ....................
    14.02%    16553  java     libjvm.so          [.] ObjectSynchronizer::inflate
     8.31%     9812  java     [kernel.kallsyms]  [k] _raw_spin_lock
     6.44%     7601  nginx    nginx              [.] ngx_http_parse_header_line
```

> Why 99 Hz and not 100: an off-round frequency avoids sampling in lockstep with
> timers or periodic application work, which would bias the profile.

If `perf` refuses to record as a non-root user, the gate is a sysctl:

```bash
sysctl kernel.perf_event_paranoid
sudo sysctl -w kernel.perf_event_paranoid=1     # allow per-process + kernel profiling
```

```text
kernel.perf_event_paranoid = 2
```

> Values: `-1` no restrictions, `0` allow raw tracepoint access, `1` allow
> kernel profiling, `2` (the common default, and what this test system reports)
> user-space measurements only, `3` a Debian/Ubuntu-specific extra level barring
> even per-process profiling without `CAP_PERFMON`. Hardened and container
> images often ship `2` or higher, which is why `perf record` returns
> `Access to performance monitoring and observability operations is limited`
> rather than a profile. Kernel symbols additionally need
> `kernel.kptr_restrict=0`, otherwise stacks show addresses instead of names.

### Flame graphs

`perf report` output for a real workload can be tens of thousands of lines. A
flame graph folds identical stacks together into one picture: x-axis is stack
frames sorted alphabetically (to maximise merging, **not** time), y-axis is
stack depth, and the width of a box is the fraction of samples containing that
frame. The top edge is what was actually on-CPU.

```bash
git clone --depth 1 https://github.com/brendangregg/FlameGraph
cd FlameGraph
sudo perf record -F 99 -ag -- sleep 30
sudo perf script | ./stackcollapse-perf.pl | ./flamegraph.pl > perf.svg
```

```text
Dropped 0 events
Writing SVG to perf.svg
```

> Open the SVG in a browser — it is interactive (click to zoom, Ctrl-F to
> search). Modern alternative without the Perl pipeline:
> `perf script report flamegraph`, or `samply record <cmd>` for a
> Firefox-profiler UI.

### Broken stacks and missing symbols — the usual blockers

A profile full of `[unknown]` frames or stacks one level deep is not a tooling
failure to work around; it has to be fixed before the profile means anything.

| Runtime         | Fix                                                                                                                                     |
| --------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| C/C++           | Compile with `-fno-omit-frame-pointer` (and keep debug symbols in a `-dbg` package)                                                     |
| Java            | Run with `-XX:+PreserveFramePointer`; map symbols with `perf-map-agent` or async-profiler                                               |
| Node.js         | Run with `--perf-basic-prof`                                                                                                            |
| Go              | Frame pointers are on by default; `perf` works out of the box                                                                           |
| Rust            | `debug = 1` and `force-frame-pointers = true` in the release profile                                                                    |
| Distro binaries | Install `-dbgsym` / `-debuginfo` packages, or use `debuginfod`                                                                          |
| AlmaLinux 10    | Alma's own builds carry frame pointers (RHEL 10's do not) — verify with `rpm -E '%optflags'`; EPEL/third-party packages are not covered |

> Since 2023 the major distros build with frame pointers enabled again (Fedora
> 38+, Ubuntu 24.04+), so out-of-the-box profiling is far better than it was in
> 2015\. `perf record --call-graph dwarf` works without frame pointers but
> produces large files; `--call-graph lbr` uses hardware (Intel LBR) and is
> cheap but shallow.

### `perf stat` — hardware counters (PMCs)

Sampling tells you *where*; PMCs tell you *why* — stalls, cache misses, branch
mispredictions.

```bash
perf stat -d -- ./workload
perf list | grep -i hardware
```

```text
 Performance counter stats for './workload':

          8,412.31 msec task-clock                #    0.998 CPUs utilized
    24,918,120,441      cycles                    #    2.962 GHz
    12,204,881,207      instructions              #    0.49  insn per cycle
       412,009,118      branch-misses             #    2.11% of all branches
       881,204,551      LLC-load-misses           #   38.42% of all LL-cache accesses
```

> Low IPC — very roughly below ~0.7 on current x86 — *often* points at memory
> stalls rather than compute, but the number is workload- and CPU-specific:
> branchy or dependency-bound code runs at low IPC without ever missing cache.
> Confirm with the stall and cache-miss counters before redesigning data layout.
> The inverse also lies: a busy-spinning lock shows excellent IPC while doing no
> useful work. PMCs are unavailable in many VMs and containers; on cloud
> instances they are often disabled (`<not supported>`). Model-specific
> registers via `rdmsr` (package `msr-tools`) can still give real clock
> frequency and temperature where PMCs are blocked.

## 19. Tracing — answering questions no counter answers

### The three event sources

| Framework       | Scope                                                             | Stability                                      |
| --------------- | ----------------------------------------------------------------- | ---------------------------------------------- |
| **Tracepoints** | Statically defined kernel events (block, sched, syscalls, net, …) | Stable-ish API, documented format strings      |
| **kprobes**     | Dynamic instrumentation of any kernel function, entry or return   | No stability guarantee — functions get renamed |
| **uprobes**     | Dynamic instrumentation of user-space functions                   | Same caveat, plus symbol requirements          |

```bash
sudo perf list tracepoint | head
ls /sys/kernel/tracing/events/            # every tracepoint on the running kernel
```

```text
block:block_rq_complete                            [Tracepoint event]
block:block_rq_insert                              [Tracepoint event]
sched:sched_process_exec                           [Tracepoint event]
syscalls:sys_enter_openat                          [Tracepoint event]
```

### `perf record` on a tracepoint

```bash
sudo perf record -e block:block_rq_complete -a -- sleep 10
sudo perf script | head
sudo perf stat -e 'syscalls:sys_enter_*' -a -- sleep 5   # syscall counts, in-kernel
```

```text
run  30339 [000] 2083345.722767: block:block_rq_complete: 202,1 W () 12984648 + 8 [0]
java  9469 [014] 2083345.722857: block:block_rq_complete: 202,1 R () 1319592 + 72 [0]
```

### `ftrace` — always available, no packages needed

Built into essentially every distro kernel, exposed at `/sys/kernel/tracing`
(older path: `/sys/kernel/debug/tracing`). Best driven by `trace-cmd`.

```bash
sudo trace-cmd record -e block:block_rq_issue -e block:block_rq_complete sleep 10
sudo trace-cmd report | head
sudo trace-cmd record -p function_graph -g vfs_read -P <PID>
```

```text
     java-9469  [014]  1936182.316184: block_rq_issue:  202,1 R 0 () 1319592 + 72 [java]
     java-9469  [014]  1936182.316991: block_rq_complete: 202,1 R () 1319592 + 72 [0]
```

> The deck's `perf-tools` front-ends (`iosnoop`, `iolatency`, `opensnoop`,
> `funccount`, `funcgraph`, `kprobe`, `tpoint`) were shell wrappers around
> ftrace, explicitly labelled unsupported hacks. They still work, but on any
> kernel from the last decade the **BPF versions below are the supported
> successors** — same names, better tools.

### eBPF — `bcc` and `bpftrace` (the 2026 default)

In 2015 eBPF was a promising work in progress; it is now the mainline answer for
production tracing. Programs are verified, JIT-compiled, and aggregate
**inside** the kernel, so a busy event stream costs a histogram update instead
of millions of lines of output.

```bash
sudo biolatency-bpfcc 5 1      # block I/O latency histogram
sudo biosnoop-bpfcc            # per-I/O trace with latency
sudo opensnoop-bpfcc           # open() calls with filenames
sudo execsnoop-bpfcc           # new processes, incl. short-lived ones top(1) misses
sudo tcpretrans-bpfcc          # TCP retransmits with stack traces
sudo runqlat-bpfcc 5 1         # scheduler run-queue latency
sudo cachestat-bpfcc           # page-cache hit ratio
sudo profile-bpfcc -F 99 30    # CPU profile, folded in-kernel
```

```text
     usecs               : count     distribution
       128 -> 255        : 3        |                                        |
       256 -> 511        : 3395     |****************************************|
       512 -> 1023       : 738      |********                                |
      1024 -> 2047       : 12       |                                        |
```

> On Debian/Ubuntu the bcc tools are installed by `bpfcc-tools` and carry a
> `-bpfcc` suffix; on RHEL the package is `bcc-tools` and they live in
> `/usr/share/bcc/tools/`.

One-off questions go to `bpftrace` directly:

```bash
sudo bpftrace -e 'tracepoint:syscalls:sys_enter_openat { @[comm] = count(); }'
sudo bpftrace -e 'kprobe:vfs_read { @bytes = hist(arg2); }'
sudo bpftrace -e 'tracepoint:sched:sched_process_exec { printf("%s %d\n", str(args.filename), pid); }'
```

```text
Attaching 1 probe...
^C
@[systemd-journal]: 42
@[nginx]: 118
@[java]: 3104
```

### `bpftool` — what is already loaded

Useful in its own right: on a modern host, a surprising amount of eBPF is
running before you attach anything (systemd, Cilium, security agents), and it
shows up as CPU time nobody owns.

```bash
sudo bpftool prog list | head
sudo bpftool prog show id 42 --pretty
sudo bpftool map list
sudo bpftool prog profile id 42 duration 5 cycles instructions   # cost of one program
sudo bpftool net show                                            # XDP/tc attachments
```

```text
42: tracepoint  name sys_enter  tag 9f1e2d3c4b5a6978  gpl
	loaded_at 2026-08-19T16:36:44+0000  uid 0
	xlated 1128B  jited 672B  memlock 4096B  map_ids 17,18
```

### Where the other tracers ended up

| Tool                       | Status in 2026                                                        |
| -------------------------- | --------------------------------------------------------------------- |
| **perf_events**            | Core profiler and tracer; in every distro                             |
| **ftrace**                 | Always present, best via `trace-cmd`; also the basis of `perf ftrace` |
| **eBPF (bcc/bpftrace)**    | The default for programmable tracing                                  |
| **SystemTap**              | Still maintained, mostly RHEL-centric; largely superseded by eBPF     |
| **LTTng**                  | Alive, strong for high-volume trace capture and offline analysis      |
| **sysdig**                 | Continues as Falco's engine, now with a modern eBPF probe             |
| **ktap**, **dtrace4linux** | Discontinued; the deck's own guess that eBPF would win was right      |

> Choosing a tracer, then and now: start with what the kernel already ships
> (`perf`, `ftrace`, `bpftrace`) and only reach further if those cannot answer
> the question.

## 20. Benchmarking — and why most results are wrong

Assume any benchmark result is wrong until proven otherwise. The usual failure:
you intend to measure A, you actually measure B, and you report C. Classic
examples — hitting the page cache while believing you are testing the disk,
testing the disk when the real workload never leaves cache, running with a
working set that does not resemble production at all, or hitting a plain bug in
the tool.

Refuting a bad benchmark costs orders of magnitude more effort than producing
one, so the burden of proof belongs with whoever ran it.

### Active Benchmarking

While the benchmark is running, use the observability tools from Part I and §17
to confirm that the system is limited by what you think it is. If `fio` claims
to be testing disk I/O but `iostat -xz 1` shows an idle device and `top` shows
100% user CPU, the number is meaningless. Do this **during** the run, not
afterwards.

### The tools

```bash
fio --name=randread --rw=randread --bs=4k --size=4G --numjobs=4 \
    --iodepth=32 --direct=1 --runtime=60 --group_reporting
```

> ⛔ **Benchmarks are class DESTRUCTIVE until proven otherwise.** `fio` pointed
> at a device (`--filename=/dev/sdX`) or at an existing file overwrites it;
> write workloads on a live filesystem create real dirty data and can evict the
> page cache a production service depends on; `dd` "tests" against a device
> destroy it. Run benchmarks on scratch hardware or a dedicated directory, never
> on shared production storage — and the numbers only mean anything for the
> exact pattern configured (Active Benchmarking, above).

```text
randread: (groupid=0, jobs=4): err= 0: pid=22321
  read: IOPS=48.2k, BW=188MiB/s (197MB/s)(11.0GiB/60002msec)
    clat (usec): min=41, max=133186, avg=148.26, stdev=1287.17
    lat percentiles (usec): 50.00th=[142], 95.00th=[241], 99.90th=[1287]
```

| Domain             | Tools                                                                 |
| ------------------ | --------------------------------------------------------------------- |
| Multi / micro      | `sysbench`, `lmbench`, `perf bench`, `stress-ng`, UnixBench           |
| Disk & filesystem  | `fio` (use `--direct=1` to bypass the page cache), `dd`, `hdparm -tT` |
| HTTP / application | `wrk`, `wrk2`, `ab`, `hey`, `k6`, JMeter                              |
| Network            | `iperf3`, `ping`, `hping3`, `mtr`, `netperf`                          |

> Report latency **percentiles**, never only the mean. A 200 µs average with a
> 1.3 ms p99.9, as above, is a completely different system from one with a flat
> distribution.

## 21. Tuning — change one thing, and prove it

Apply the scientific method: question → hypothesis → prediction → test →
analysis. Before changing anything, ask whether an observational or benchmark
test could answer the question instead. Every tuning change is a liability you
carry until someone removes it.

### Generic interfaces

```bash
sysctl -a | grep -E 'vm\.(swappiness|dirty_ratio)'
sudo sysctl -w vm.swappiness=10           # runtime only, lost on reboot
echo 'vm.swappiness = 10' | sudo tee /etc/sysctl.d/99-tuning.conf   # persistent
```

```text
vm.swappiness = 60
vm.dirty_ratio = 20
vm.dirty_background_ratio = 10
```

### `tuned-adm` — check for a profile before tuning by hand (RHEL family)

```bash
tuned-adm active
tuned-adm list
tuned-adm recommend
sudo tuned-adm profile throughput-performance
```

```text
Current active profile: virtual-guest
```

> On RHEL/Rocky, `tuned` owns many of the same knobs you are about to set by
> hand, and it will overwrite them on restart. Check here first — and if you use
> `tuned`, express the change as a profile drop-in in `/etc/tuned/` rather than
> a stray `sysctl.d` file that silently loses. Debian/Ubuntu do not run `tuned`
> by default.

### Per-domain tuning tools

```bash
# CPU / scheduler
nice -n 10 <cmd>; renice -n 10 -p <PID>
taskset -pc 0-3 <PID>            # pin to CPUs
chrt -f -p 50 <PID>              # ⚠️ SCHED_FIFO: see warning below
ulimit -a

# Storage
ionice -c2 -n7 -p <PID>
cat /sys/block/vda/queue/scheduler
sudo tune2fs -o journal_data_writeback /dev/vdb1
blockdev --getra /dev/vda        # read-ahead, in 512-byte sectors
sudo blockdev --setra 4096 /dev/vda   # 4096 sectors = 2 MiB; not persistent — use udev or tuned

# Network
sudo ethtool -G eno1 rx 4096     # ring buffers
sudo tc qdisc show dev eno1
ip link set eno1 mtu 9000
```

```text
pid 1's current affinity list: 0
none: prio 0
[mq-deadline] none
```

> **`chrt -f` can freeze the machine.** A `SCHED_FIFO` task outranks every
> normal process, including kernel housekeeping and your SSH session, and it
> only yields when it blocks — so a real-time task that spins never gives the
> CPU back. The safety net is `kernel.sched_rt_runtime_us` (950000 of every
> 1000000 µs by default, i.e. RT tasks are capped at 95%); if that has been set
> to `-1`, there is no net at all. Prefer `nice`/`ionice`, or
> `CPUSchedulingPolicy=` in a unit with a tested `CPUSchedulingPriority=`, and
> never test it first on a box you cannot power-cycle.

<!-- -->

> Record every change with a reason and a date — in Ansible/Puppet, or at
> minimum in a comment in `/etc/sysctl.d/`. Untracked tuning is
> indistinguishable from damage six months later.

## 22. Static performance tuning — check the config before the crisis

Static analysis examines the configured system with no load applied. It finds
misconfiguration, wrong hardware assumptions and disabled features — and it is
safe to run at any time, so do it *before* the incident.

```bash
lscpu; grep 'model name' /proc/cpuinfo | uniq -c
cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor
cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_available_frequencies
numactl -H; numactl -s              # NUMA topology and policy
lspci; lsblk -o NAME,SIZE,ROTA,SCHED,MODEL
lsscsi; sudo smartctl -H /dev/sda
sudo mdadm --misc -D /dev/md0
df -h; findmnt
ip -br link; ethtool eno1
lsmod | head
crontab -l; sudo systemctl list-timers --all
systemctl list-units --type=service --state=running
sudo dmesg -T | head -40
```

```text
Intel(R) Xeon(R) Processor @ 2.10GHz
```

```text
powersave
3101000 3100000 2900000 2700000 2500000 2300000 2100000 1900000 1700000 1600000
```

> A `powersave` or `ondemand` governor on a latency-sensitive server is one of
> the most common findings — `performance` is usually the right setting there
> (not to be confused with Intel Turbo Boost, which is hardware-side). On modern
> Intel systems check `/sys/devices/system/cpu/intel_pstate/no_turbo` and
> `energy_performance_preference` as well.

Other static checks worth automating: NUMA imbalance, mismatched NIC
speed/duplex, RAID in a degraded state, filesystems mounted without the intended
options, kernel modules not loaded, cron jobs that all fire at the same minute,
and services enabled that nobody needs.

## 23. Filesystems with their own rules — Btrfs, ZFS and nilfs2

`df` is the first command in §3 and the first one that lies on all three of
these. Each keeps its own accounting, its own consistency model and its own
repair story, so the ext4/XFS habits in §3 mislead rather than help. This
chapter is what changes per filesystem; everything else in §3 still applies.

|                         | Btrfs                           | ZFS                                          | nilfs2                                     |
| ----------------------- | ------------------------------- | -------------------------------------------- | ------------------------------------------ |
| Where you meet it       | **SLES/openSUSE root default**  | Ubuntu root-on-ZFS, Proxmox, TrueNAS         | append-heavy volumes, e.g. `/var/log`      |
| Why `df` misleads       | ignores allocation vs usage     | ignores compression, snapshots, reservations | counts checkpoint blocks not yet reclaimed |
| Consistency model       | CoW + checksums, online `scrub` | CoW + checksums, online `scrub`              | log-structured, continuous checkpoints     |
| Offline repair          | `btrfs check` — **last resort** | none; import/rollback instead                | none; roll back to a checkpoint            |
| Packaged in Debian main | ✅ `btrfs-progs`                | ❌ contrib + DKMS (use Ubuntu)               | ✅ `nilfs-tools`                           |

### Btrfs — the number you want is *unallocated*, not *free*

Btrfs allocates space to data and metadata chunks first, then uses it. `df` sees
only the second step, which is why a Btrfs filesystem can report free space and
still return `ENOSPC`: the unallocated pool is empty and the metadata chunks are
full.

```bash
sudo btrfs filesystem usage /srv/btrfs      # the honest view
df -h /srv/btrfs                            # the same filesystem, as df sees it
```

```text
Overall:
    Device size:		 512.00MiB
    Device allocated:		  88.00MiB
    Device unallocated:		 424.00MiB
    Used:			 288.00KiB
    Free (estimated):		 432.00MiB	(min: 220.00MiB)
    Free (statfs, df):		 431.00MiB
    Data ratio:			      1.00
    Metadata ratio:		      2.00
    Global reserve:		   5.50MiB	(used: 0.00B)
```

```text
/dev/mapper/vg_data-lv_btrfs  512M  5.8M  431M   2% /srv/btrfs
```

❗ **Read `Device unallocated` and the `min:` figure, not `Free (statfs, df)`.**
The `min:` value is the worst case once the metadata ratio is applied — on a
two-copy metadata profile every metadata byte costs two. `Data ratio` and
`Metadata ratio` tell you the multiplier.

```bash
sudo btrfs filesystem df /srv/btrfs         # allocation by chunk type
sudo btrfs device stats /srv/btrfs          # per-device error counters, online
sudo btrfs scrub start -B /srv/btrfs        # verify every checksum (foreground)
sudo btrfs scrub status /srv/btrfs
sudo btrfs balance start -dusage=50 /srv/btrfs   # ⚠️ CHANGE: rewrites chunks, heavy I/O
```

> ⚠️ **`scrub`, `balance` and `check` are three different things, and only one
> is routine.** `scrub` reads everything and repairs from a good copy — safe,
> online, run it regularly. `balance` rewrites chunks to reclaim unallocated
> space — safe but I/O-heavy, and the usual fix for the ENOSPC-with-free-space
> case. `btrfs check` is an **offline** consistency check; `--repair` is a last
> resort that upstream explicitly warns can make things worse. Reach for the
> first two.

<!-- -->

> 🦎 **On SLES and openSUSE this is your root filesystem.** Snapper takes
> automatic snapshots around every `zypper` transaction, so a root filling up is
> frequently snapshots rather than data: `snapper list` then
> `snapper delete <n>`. §12's container advice applies too — a container runtime
> on Btrfs keeps each layer as a subvolume.

### ZFS — pools and datasets, and why `df` is nearly meaningless

ZFS accounting is a pool-level question, not a mount-point one. Compression,
snapshots, reservations and `refquota` all move the number `df` prints without
anything being written.

```bash
zpool list                  # capacity at the POOL level — the number that matters
zpool status -v             # device health, errors, scrub/resilver progress
zfs list -o space           # USED split into snapshots / data / children
zfs get compressratio,quota,reservation <dataset>
sudo zpool scrub <pool>     # verify checksums; check progress with zpool status
```

Measured on Ubuntu 24.04.3 (`zfs-2.2.2-0ubuntu9.5`) on a mirror pool, after
writing 64 MiB, taking one snapshot and then **deleting the file**:

```text
NAME       AVAIL   USED  USEDSNAP  USEDDS  USEDREFRESERV  USEDCHILD
tank       1.56G  64.3M        0B     24K             0B      64.2M
tank/logs  1.56G  64.1M     64.1M     24K             0B         0B
```

```text
tank/logs       1.6G  128K  1.6G   1% /tank/logs
```

❗ **`df` reports 128 KiB used; the dataset is actually holding 64.1 MiB.** The
file is gone and the space is not, because the snapshot pins every freed block —
`USEDSNAP` 64.1M against `USEDDS` 24K. `df` cannot see that, and no amount of
`rm` will help: the fix is `zfs destroy tank/logs@before`.

> ⚠️ **`zfs list -o space` is the one to learn.** It breaks `USED` into
> `USEDSNAP`, `USEDDS`, `USEDREFRESERV` and `USEDCHILD`. A dataset that looks
> full with little data is almost always `USEDSNAP`, exactly as above — so check
> it before you go hunting for large files.

<!-- -->

> 📝 `compressratio` read `1.00x` in that run because the sample was
> `/dev/urandom`. Incompressible data is the honest worst case; on real logs
> expect 3–5x with `zstd`, which is also why `df` on a compressed dataset
> understates what you can still write.

<!-- -->

> ❗ **There is no `fsck` for ZFS, and that is deliberate.** Consistency is
> maintained by the transaction model; damage is handled by `scrub` plus
> redundancy, or by rolling back to a snapshot (`zfs rollback`). If a pool will
> not import, `zpool import -F` rewinds the last few transactions — that is the
> closest equivalent, and it loses whatever it rewinds.

<!-- -->

> 🟧 **Packaging is the practical constraint.** `zfsutils-linux` is **installable
> on Ubuntu** but is **not in Debian main** — Debian needs contrib plus a DKMS
> kernel-module build. On the EL family it comes from the OpenZFS repository,
> not the base repos. Check before you plan a recovery around it.

### nilfs2 — continuous checkpoints, and why `/var/log` suits it

nilfs2 is log-structured: every write appends, and the filesystem creates a
**checkpoint** every few seconds with no scheduling. That makes it a good fit
for append-heavy volumes, and gives log storage a property nothing else in this
guide offers — you can mount the filesystem as it was *before* a log was
truncated, rotated or tampered with.

```bash
sudo lscp                                   # checkpoints, newest last
sudo lssu                                   # segment usage — where the log actually sits
sudo nilfs-tune -l /dev/vg_data/lv_nilfs    # superblock, as tune2fs is to ext4
```

```text
                 CNO        DATE     TIME  MODE  FLG      BLKCNT       ICNT
                   1  2026-09-15 10:29:37   cp    -            4          1
                   2  2026-09-15 10:29:49   cp    -         4105         14
                   3  2026-09-15 10:29:51   cp    -         8445         32
```

Six checkpoints existed within a minute of formatting, unprompted. Note the
`MODE` column:

❗ **A checkpoint is garbage; a snapshot is kept.** The cleaner
(`nilfs_cleanerd`, started by `mount.nilfs2` rather than by systemd) reclaims
old checkpoints to free segments. To pin one — before an investigation, say —
promote it to a snapshot, which the cleaner will not touch:

```bash
sudo chcp ss 7              # promote checkpoint 7 to a snapshot (MODE cp -> ss)
sudo lscp -s                # list snapshots only
sudo mount -t nilfs2 -r -o cp=7 /dev/vg_data/lv_nilfs /mnt/forensic
sudo chcp cp 7              # demote it again when done, so space can be reclaimed
sudo rmcp 7                 # ⚠️ CHANGE: drop it outright
```

```text
                 CNO        DATE     TIME  MODE  FLG      BLKCNT       ICNT
                   7  2026-09-15 10:30:57   ss    -         8446         32
```

> 🚨 **Space is reclaimed by the cleaner, not by deleting files.** `rm` on nilfs2
> frees nothing until `nilfs_cleanerd` reclaims the segments holding those
> blocks, and it cannot reclaim anything pinned by a snapshot. A full nilfs2
> volume with plenty of deleted data means either the cleaner is not running
> (`ps -eo comm | grep nilfs`) or snapshots are holding it — `lscp -s`. This is
> the failure mode to know before putting `/var/log` on it.

<!-- -->

> ⚠️ **Mounted, `nilfs-tune -l` reports
> `Filesystem state: invalid or mounted`.** That is not corruption; the
> superblock field is only meaningful unmounted, exactly as with `tune2fs`.

<!-- -->

> 📝 **Debian ships `nilfs-tools` in main**, and the binaries live in `/sbin` —
> `command -v lscp` from an unprivileged shell can report them missing when they
> are installed. There is no `fsck.nilfs2`: recovery means rolling back to a
> checkpoint, not repairing in place.

## 24. Source and further reading

- Brendan Gregg, *Linux Performance Tools*, O'Reilly Velocity Santa Clara 2015 —
  [slides](https://www.brendangregg.com/Slides/Velocity2015_LinuxPerfTools.pdf),
  [video part 1](https://www.youtube.com/watch?v=FJW8nGV4jxY),
  [part 2](https://www.youtube.com/watch?v=zrr2nUln9Kk)
- [Linux Performance](https://www.brendangregg.com/linuxperf.html) — the
  maintained index page
- [The USE Method for Linux](https://www.brendangregg.com/USEmethod/use-linux.html)
- [Flame Graphs](https://www.brendangregg.com/flamegraphs.html)
- [Linux Crisis Tools](https://www.brendangregg.com/blog/2024-03-24/linux-crisis-tools.html)
  (2024)
- *Systems Performance*, 2nd ed. (2020) and *BPF Performance Tools* (2019)
- [bcc](https://github.com/iovisor/bcc) and
  [bpftrace](https://github.com/bpftrace/bpftrace)
- Continuous profiling — always-on, fleet-wide flame graphs via eBPF agents:
  [Parca](https://www.parca.dev/) and
  [Grafana Pyroscope](https://grafana.com/oss/pyroscope/); the same data §18
  collects by hand, collected permanently

> Part I is for the ticket that says "it is broken". Part II is for the ticket
> that says "it is slow". Different questions, different tools — and the second
> one is where methodology matters more than the tool list.

## Appendix — the ten commands that cover most of it

If you remember nothing else from this guide, remember these three lines. They
answer "is it up, is it full, is it listening, and what broke" in about fifteen
seconds.

```bash
uptime; free -h; df -h; df -i; dmesg -T | tail -20
systemctl --failed; journalctl -p err -b --since "1 hour ago"
ss -tulnp; ip -br -c a; ps aux --sort=-%cpu | head
```

Then, depending on what those show:

| It points at                  | Go to                                    |
| ----------------------------- | ---------------------------------------- |
| CPU, memory or I/O saturation | §16 the first 60 seconds → §18 profiling |
| A specific unit               | §4 processes and services                |
| Storage or a full filesystem  | §3 disk and I/O                          |
| Connectivity                  | §6 network and connectivity              |
| A container                   | §12 containers                           |
| Nothing obvious, still slow   | §14 methodologies — start with questions |
