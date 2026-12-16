# 🔐 Operations & Security Guide ssh

> 🧭 **A practical field guide for OpenSSH clients and servers on modern Linux
> systems.**
>
> 🔍 **Observe** → 🧠 **Analyse** → 🎯 **Isolate** → 🔧 **Fix** →\
> 🧪 **Verify** → 📡 **Monitor** → 📝 **Document**
>
> ⚖️ SSH is both a remote-access *service* and a security *boundary*. The safest
> SSH change is one that is validated **before** it can lock you out.

## How to read this guide

| If you…                                | Go to                                                                                                                 |
| -------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| 🚨 Are locked out **right now**        | [§3 Server triage](#3-server-side-triage-60-seconds) · [§40 Emergency recovery](#40-emergency-lockout-recovery)       |
| ❓ Have an exact error string          | [§48 Error-string index](#48-error-string-index)                                                                      |
| 🔑 Get `Permission denied (publickey)` | [§6 Decision tree](#6-permission-denied-publickey--decision-tree)                                                     |
| 🐌 Have a slow or hanging session      | [§20–22](#20-slow-before-authentication)                                                                              |
| 🛡️ Are hardening a server              | [§11–13](#11-establish-the-threat-model-first) · [§41 Brute-force defence](#41-brute-force-defence-and-rate-limiting) |
| 🚢 Are rolling out a config change     | [§37 Production procedure](#37-safe-ssh-configuration-rollout)                                                        |
| 📋 Want the closing checklist          | [§49 Final checklist](#49-final-checklist)                                                                            |

## Emoji legend

These are used consistently throughout — they are navigation aids, not
decoration.

| Icon | Meaning                                   |
| ---- | ----------------------------------------- |
| 🧠   | Concept / mental model                    |
| 🔍   | Observation, read-only diagnosis          |
| 🧪   | Test / verification step                  |
| ✅   | Recommended practice                      |
| ❌   | Anti-pattern, or a refused/failed outcome |
| ⛔   | Forbidden — destructive or removed        |
| ⚠️   | Caution: easy to get wrong                |
| 🚨   | Danger: can lock you out or destroy state |
| 🔑   | Keys and key material                     |
| 🎫   | Certificates / CA                         |
| 🌐   | Network layer                             |
| 🧱   | Firewall / filtering                      |
| ⏱️   | Performance and capacity                  |
| 🧰   | Tooling                                   |
| 📝   | Documentation duty                        |
| 🆕   | Modern-OpenSSH behaviour worth knowing    |

Forensics and incident-response material is labelled in words rather than with
an icon: the catalogue glyph for it (`🕵️`) is the base of a ZWJ sequence and is
marked *avoid*, and `📋` already means "closing checklist" in this document.

**Distribution markers** (used wherever behaviour differs by distro — the full
comparison is in [§2.1](#21-distribution-matrix)):

| Icon | Distribution                                       |
| ---- | -------------------------------------------------- |
| 🌀   | Debian                                             |
| 🟧   | Ubuntu                                             |
| 🎩   | RHEL family — RHEL, AlmaLinux, Rocky, Oracle Linux |
| 🦎   | SUSE — SLES 12 / 15 / 16, openSUSE                 |

## 0. Scope and safety model

This guide focuses on **OpenSSH** on Debian/Ubuntu, RHEL-family systems such as
AlmaLinux and Rocky Linux, and **SUSE Linux Enterprise Server (SLES 12, 15 and
16)**. Most of it applies unchanged to openSUSE, Arch and the BSDs;
distribution-specific notes are flagged, and [§2.1](#21-distribution-matrix)
maps the per-distro differences in one table.

**It covers:**

- 🔍 SSH client and `sshd` diagnostics
- 🔑 authentication and authorization
- 🏷️ host keys and user keys
- ⚙️ `sshd_config`, `ssh_config`, and drop-in include precedence
- 🎛️ `Match` rules
- 📄 `authorized_keys` and its option syntax
- 🎫 certificates, CA-based authentication and revocation lists (KRLs)
- 🔐 FIDO/U2F security keys (`*-sk`)
- 🧳 SSH agent and agent forwarding
- 🔀 TCP / X11 / Unix-socket forwarding
- 📁 SFTP and restricted accounts
- 🌐 DNS, routing, firewall and MTU failures
- 🧩 systemd, socket activation, journald and SELinux/AppArmor interactions
- 🐌 connection failures, slow sessions and intermittent disconnects
- 🔒 cryptographic configuration, hardening and post-quantum key exchange
- 📊 logging, auditing, brute-force defence and incident response
- 🚢 safe configuration rollout, rollback and emergency recovery

**It deliberately does not cover:** commercial SSH implementations (Tectia),
Windows `sshd` specifics beyond passing mentions, or full digital-forensic
methodology.

### Change safety levels

Classify every action *before* you run it.

| Level                 | Examples                                                               | Typical risk |
| --------------------- | ---------------------------------------------------------------------- | ------------ |
| 🟢 **READ-ONLY**      | `ssh -G`, `sshd -T`, `ss -lntp`, reading logs                          | Low          |
| 🔵 **DIAGNOSTIC**     | `ssh -vvv`, `sshd -T -C`, packet capture, second `sshd` on an alt port | Low–medium   |
| 🟡 **RUNTIME CHANGE** | firewall rule, service reload/restart                                  | Medium–high  |
| 🟠 **CONFIG CHANGE**  | `sshd_config`, PAM stack, SELinux policy                               | High         |
| 🔴 **ACCESS CHANGE**  | disabling passwords / root login / removing keys                       | Very high    |
| ⛔ **DESTRUCTIVE**    | deleting keys, accounts, host keys or firewall state                   | Critical     |

### Golden rule

> 🚨 **Never close your known-good SSH session until a second, independent
> session has successfully authenticated with the intended configuration.**

For 🟠/🔴 changes, follow this order every time:

1. 🔓 Keep an existing administrative session open (and know your out-of-band
   path — see [§40](#40-emergency-lockout-recovery)).
2. 💾 Back up the relevant configuration.
3. ✅ Validate syntax (`sshd -t`).
4. 🔍 Validate the *effective* configuration (`sshd -T`, plus `-C` for the
   specific connection).
5. ♻️ **Reload** rather than restart where appropriate.
6. 🧪 Test a new connection from another terminal or host.
7. 🚪 Only then terminate the old session.
8. 📝 Record what changed, why, and how to roll it back.

### Have a rollback ready before you start

```bash
# Timestamped backup of the whole SSH config tree
sudo tar -czf "/root/ssh-config-$(date +%Y%m%d-%H%M%S).tar.gz" \
    /etc/ssh/sshd_config /etc/ssh/sshd_config.d /etc/ssh/ssh_config /etc/ssh/ssh_config.d 2>/dev/null

# 1. Take the snapshot the rollback restores. WITHOUT THIS the switch is a
#    no-op: the `&&` short-circuits, the reload never runs, nothing reverts.
sudo cp -a /etc/ssh/sshd_config /root/sshd_config.known-good
test -f /root/sshd_config.known-good \
  && echo "✅ rollback armed" \
  || { echo "🚨 NOT ARMED — stop here"; exit 1; }

# 2. Dead-man's switch (systemd first: its disarm is documented and reliable)
sudo systemd-run --on-active=10min --unit=ssh-rollback \
  /bin/sh -c 'cp -a /root/sshd_config.known-good /etc/ssh/sshd_config; systemctl reload ssh 2>/dev/null || systemctl reload sshd'

# 3. DISARM once you have verified the change from a SECOND session
sudo systemctl stop ssh-rollback.timer 2>/dev/null; sudo systemctl reset-failed ssh-rollback 2>/dev/null

# Fallback when systemd-run is unavailable — note the disarm, which needs the job id
sudo bash -c 'echo "cp -a /root/sshd_config.known-good /etc/ssh/sshd_config && (systemctl reload ssh 2>/dev/null || systemctl reload sshd)" \
  | at now + 10 minutes'
sudo atq                     # list pending jobs -> note the id
sudo atrm <job-id>           # DISARM: without this the timer reverts a good config
```

⚠️ A dead-man's switch is a safety net, not an excuse to skip verification. Test
that the revert command itself works before relying on it.

## Part I — SSH mental model

### 1. What actually happens during an SSH connection?

An SSH connection is a **sequence of layers**. Each one can fail independently,
and each fails with a *characteristic* symptom.

```text
 1. 🌐 DNS / name resolution
 2. 🛣️  Routing
 3. 🔌 TCP connection to the configured port
 4. 🤝 SSH protocol banner + version negotiation
 5. 🏷️  Server host-key algorithm negotiation
 6. 🔐 Key exchange (KEX) → shared session keys
 7. ✅ Server identity verification (known_hosts / CA / DNSSEC SSHFP)
 8. 👤 User authentication (publickey / password / keyboard-interactive / GSSAPI)
 9. 🚪 Authorization (AllowUsers, AllowGroups, Match, account state, PAM account)
10. 📺 Session / channel setup (pty, env, agent, forwarding requests)
11. 🐚 Shell, remote command, SFTP subsystem or pure forwarding
12. ♻️  Connection maintenance, keepalives and rekeying
13. 👋 Orderly or failed disconnect
```

> 🎯 **When debugging, determine which layer fails *before* changing
> configuration.** Roughly 80 % of "SSH is broken" tickets never reach layer 8 —
> they are network, DNS or firewall problems wearing an SSH costume.

#### Symptom → first layer to investigate

| Symptom                                  | First layer                                    | Jump to                                                                |
| ---------------------------------------- | ---------------------------------------------- | ---------------------------------------------------------------------- |
| `Could not resolve hostname`             | 🌐 DNS                                         | [§4](#4-client-side-triage)                                            |
| `Network is unreachable`                 | 🛣️ Routing                                     | [§18](#18-connection-timeout)                                          |
| `Connection refused`                     | 🔌 Listener / service / firewall REJECT        | [§17](#17-connection-refused)                                          |
| `Connection timed out`                   | 🧱 Network path / firewall DROP                | [§18](#18-connection-timeout)                                          |
| `Connection reset by peer` before banner | 🧱 Middlebox, TCP wrappers, `MaxStartups` drop | [§17](#17-connection-refused) · [§28](#28-ssh-server-saturation)       |
| `kex_exchange_identification: ...`       | 🤝 Banner/KEX phase, often rate-limiting       | [§41](#41-brute-force-defence-and-rate-limiting)                       |
| `no matching host key type found`        | 🏷️ Algorithm negotiation                       | [§29](#29-inspect-capabilities)                                        |
| `no matching key exchange method`        | 🔐 KEX mismatch                                | [§29](#29-inspect-capabilities)                                        |
| Host-key warning                         | ✅ Host identity / `known_hosts`               | [§8](#8-host-key-verification)                                         |
| `Permission denied (publickey)`          | 👤 Authentication / authorization              | [§6](#6-permission-denied-publickey--decision-tree)                    |
| `Too many authentication failures`       | 👤 Client offering too many keys               | [§5](#5-public-key-authentication)                                     |
| Authentication succeeds, shell fails     | 🚪 PAM / session / shell / account             | [§21](#21-authentication-succeeds-but-shell-hangs)                     |
| SFTP works, shell does not               | 📁 Subsystem / shell / `ForceCommand`          | [§27](#27-sftp-only-design)                                            |
| SSH connects but forwarding fails        | 🔀 Channel / forwarding policy                 | [§13](#13-forwarding-controls)                                         |
| Connection hangs *after* login           | 🌐 DNS, PAM, shell startup, MTU or application | [§20–21](#20-slow-before-authentication)                               |
| Disconnects after inactivity             | ♻️ Keepalive, NAT/firewall idle timeout        | [§22](#22-sessions-freeze-or-disconnect)                               |
| Works for one user only                  | 🎛️ `Match` block / account policy              | [§10](#10-match-blocks)                                                |
| Works from one network only              | 🧱 `Match Address` / firewall / `from=`        | [§10](#10-match-blocks) · [§42](#42-authorized_keys-options-reference) |

### 2. Establish the baseline

🚨 **Before changing anything**, capture the current state. A change made without
a baseline cannot be evaluated or rolled back.

```bash
# Time matters: certificates, Kerberos, TOTP and log correlation all depend on it
date
timedatectl 2>/dev/null | sed -n '1,8p'

# Host and OS identity
hostnamectl
uname -a
cat /etc/os-release

# OpenSSH versions (client and server may differ!)
ssh -V
sshd -V 2>&1 | head -1          # OpenSSH ≥ 8.4; older builds: sshd -t -d -f /dev/null 2>&1 | head -1

# Service state — unit is 'ssh' on Debian/Ubuntu, 'sshd' on RHEL-family and SLES
systemctl status ssh --no-pager -l 2>/dev/null || systemctl status sshd --no-pager -l

# Who is listening, on which address and port
ss -lntp | grep -E ':(22|2222)\b'

# Syntax check + effective configuration
sudo sshd -t
sudo sshd -T | sort
```

📝 **Record, in your ticket or change record:**

- OpenSSH version (client **and** server)
- OS and kernel
- listening addresses and ports
- effective `sshd` configuration (`sshd -T` output, saved to a file)
- firewall state
- authentication method in use
- source and destination addresses
- whether the failure is **reproducible** — and from where
- the **exact** client error string and its timestamp
- whether it ever worked, and what changed since

#### Effective configuration ≠ the file you edited

`/etc/ssh/sshd_config` is **not** necessarily the effective configuration.
`Include` directives and `Match` blocks change the result, and on modern
distributions the drop-in directory usually **wins** (see
[§9.1](#91-drop-in-precedence-the-first-value-wins)).

Always ask the daemon, not the file:

```bash
sudo sshd -T            # effective global configuration
```

For connection-specific rules, simulate the connection:

```bash
sudo sshd -T -C user="alice",host="server.example.com",addr="203.0.113.10"
```

Available `-C` criteria: `user`, `group`, `host`, `addr`, `laddr`, `lport`,
`rdomain`.

```bash
# Diff global vs per-connection policy — this is where surprises live
diff -u \
  <(sudo sshd -T | sort) \
  <(sudo sshd -T -C user=backup,addr=203.0.113.10,host=server.example.com | sort)
```

⚠️ Use the **actual** user, hostname and source address relevant to the failing
connection. A `Match` block that fires for `203.0.113.10` will not fire for
`203.0.113.11`.

### 2.1 Distribution matrix

The same OpenSSH, six different sets of surroundings. Identify your column
**before** copying any distro-specific command from this guide.

Four rows of this table are machine-checked against a twelve-image container
matrix — the OpenSSH version, the service unit, the server package and the
`Include` state — because those are the four an operator gets wrong by reading
the neighbouring column:

```bash
bash scripts/test_ssh_claims.sh                  # all twelve rows
bash scripts/test_ssh_claims.sh --only almalinux-8
```

The remaining rows (firewall, MAC framework, auth log, crypto policy, support
dates) are **not** gated: they need a booted host or a calendar, not an image.
Which rows are verified, why only `major.minor` of each version is asserted, and
what the gate found are all in `references/ssh-distro-matrix.md`.

That gate covers this guide's **claims**. Its **commands** are a separate
question, and until recently the answer was that none of them had ever been run:
463 commands across 4,148 lines, gated only on packaging. They are now executed
against the two-disk Debian 13 rig the Linux guide uses, driven by the same
runner and a manifest of this guide's own command lines:

```bash
( cd vagrant/harness && vagrant up )
sudo bash scripts/test_guide_commands.sh --manifest scripts/manifests/ssh.txt
```

Most of this guide addresses a **remote** host, so the rig is made its own peer
— reusing the key Vagrant already has rather than creating one. Vagrant's public
key is already in the VM's `authorized_keys` (that is how `vagrant ssh` works)
and `vagrant ssh-config` names its private half, so the provisioner only
installs that key for `root` and `vagrant` and records the address and account.
`$SSHTARGET` then resolves to `vagrant@<rig IP>`, which is what makes
`ssh user@host` rows executable rather than decorative.

Measured — **202 of 425 manifest rows run clean**:

| Outcome                   | Count | What it means                                                                                                   |
| ------------------------- | ----- | --------------------------------------------------------------------------------------------------------------- |
| ✅ ran, exit 0            | 202   | includes real `ssh $SSHTARGET '…'` round-trips to the loopback peer                                             |
| non-zero exit             | 96    | `ssh-keygen -l` on keys this rig has no reason to hold, `id -Z` with no SELinux, `ausearch` with no audit rules |
| skipped as state-changing | 86    | never executed — see the warning below                                                                          |
| ❌ not installed here     | 27    | `firewall-cmd`, `semanage`, `getenforce`, `zypper`, `fail2ban-client`, `lastlog` — EL/SUSE-only                 |
| needs a terminal          | 14    | interactive, incl. a bare `ssh $SSHTARGET`                                                                      |

> 🚨 **The manifest deliberately does not run anything that writes.** That
> exclusion is doing real work, not box-ticking: `ssh-keygen -R` rewrites
> `known_hosts`, `ssh-keygen -p` changes the passphrase on the running user's
> own private key, `systemctl restart ssh` on a box reached only over SSH ends
> the session, and `sshd -d` blocks in the foreground. An earlier revision of
> the classifier marked all four RUN. Anything that modifies a key, a
> `known_hosts`, an `sshd_config` or the unit state is SKIP — recorded as
> documented, never executed.

📝 Three limits worth reading before trusting the 202.\
**A loopback peer is not a network** — `ssh` to yourself never crosses latency,
MTU, NAT or an intervening firewall, which is exactly the subject of §5 and §6,
so a green row there proves the command runs, not that it would diagnose a real
path. Only **eight** commands now carry a placeholder that cannot be resolved at
all (`<CA_fingerprint>` and friends); an earlier revision of the manifest
claimed far more, because a case-insensitive match on `HOST`/`USER`/`PORT` was
discarding any line with those words in a comment. And a clean exit proves a
command parses and runs on Debian 13 as root; it does not prove the guide's
surrounding advice is right.

|                                 | 🌀 Debian 12/13                                                                                    | 🟧 Ubuntu LTS                                                                   | 🎩 RHEL-family 8/9/10 (Alma/Rocky/Oracle)                          | 🦎 SLES 12                                             | 🦎 SLES 15                                                                            | 🦎 SLES 16                                              |
| ------------------------------- | -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------ | ------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| 📦 OpenSSH                      | 9.2p1 (Deb 12) / **10.0p2** (Deb 13)                                                               | 8.9p1 (22.04) / 9.6p1 (24.04) / **10.2p1** (26.04)                              | 8.0p1 (EL8) / 8.7p1→**9.9p1** (EL9, rebased in 9.8) / 9.9p1 (EL10) | 7.2p2 (SP5) ⚠️                                         | 8.4p1 (SP3–5) / 9.6p1 (SP6–7)                                                         | 10.0p2                                                  |
| 🔌 Service unit                 | `ssh.service`                                                                                      | `ssh.service`                                                                   | `sshd.service`                                                     | `sshd.service` (+ `rcsshd`)                            | `sshd.service` (+ `rcsshd`)                                                           | `sshd.service`                                          |
| 🆕 Socket activation            | Optional — **check `ssh.socket`**                                                                  | ✅ **Default since 22.10** ([§9.2](#92-socket-activation-when-port-is-ignored)) | No                                                                 | No                                                     | No                                                                                    | No (classic daemon)                                     |
| ⚙️ Drop-ins (`sshd_config.d/`)  | ✅ Included at **top** of main file                                                                | ✅ At top — plus cloud-image drop-ins ⚠️                                        | ❌ **EL8: none** — no `Include`, no dir; ✅ at top on EL9/10       | ❌ **None** — OpenSSH 7.2 has no `Include`             | ✅ SP3+; vendor defaults in `/usr/etc/ssh/` ⚠️                                        | ✅; vendor defaults in `/usr/etc/ssh/`                  |
| 🧱 Default firewall             | None enabled (nftables framework)                                                                  | ufw installed, **disabled** by default                                          | firewalld enabled                                                  | **SuSEfirewall2**                                      | firewalld                                                                             | firewalld (nftables backend)                            |
| 🛡️ MAC framework                | AppArmor                                                                                           | AppArmor                                                                        | **SELinux enforcing**                                              | AppArmor                                               | AppArmor (SELinux optional SP4+)                                                      | **SELinux enforcing** 🆕                                |
| 📊 Auth log file                | ⚠️ Deb 12+: **journal-only** (no rsyslog by default)                                               | `/var/log/auth.log` (rsyslog still shipped)                                     | `/var/log/secure`                                                  | `/var/log/messages`                                    | `/var/log/messages`                                                                   | journal-only (check for rsyslog)                        |
| 📦 Package manager / server pkg | `apt` / `openssh-server`                                                                           | `apt` / `openssh-server`                                                        | `dnf` / `openssh-server`                                           | `zypper` / `openssh` (combined)                        | `zypper` / `openssh-server` (SP3+ split)                                              | `zypper` / `openssh-server`                             |
| 🔐 System crypto policy         | No (per-service)                                                                                   | No (per-service)                                                                | ✅ `update-crypto-policies` (8/9/10; EL10 adds ML-KEM PQ KEX)      | No                                                     | `crypto-policies` exists SP4+, not primary; SSH crypto via `/usr/etc/ssh/*_config.d/` | ✅ `update-crypto-policies` — **PQC KEX on by default** |
| 🕰️ Support (Aug 2026)           | ⚠️ Deb 12: regular security support ended 2026-07, **LTS continues to 2028-06**; Deb 13 to 2028-08 | 22.04 to 2027-04 (ESM 2032) / 24.04 to 2029-05 / 26.04 to 2031-04               | EL8 maint. ends 2029-05 / EL9 2032-05 / EL10 2035-05               | ⚠️ Gen. support ended 2024-10 — **LTSS until 2027-10** | SP7 current; to 2031-07                                                               | 16.0 GA 2025-11-04                                      |

#### Debian quick orientation

```bash
cat /etc/os-release | grep -E 'PRETTY_NAME|VERSION_ID'      # 12 bookworm / 13 trixie?
sudo systemctl status ssh --no-pager -l                     # unit is 'ssh', not 'sshd'
systemctl is-enabled ssh.socket 2>/dev/null                 # ⚠️ verify — optional but check it
sudo journalctl -u ssh --since today                        # Deb 12+: journal-ONLY by default
sudo nft list ruleset | head -40                            # no firewall enabled out of the box
apt policy openssh-server                                   # package state
```

⚠️ **Debian gotchas:** since Debian 12, **rsyslog is no longer installed by
default** — there is no `/var/log/auth.log` unless you add it; use
`journalctl -u ssh` (or `apt install rsyslog`). The unit is `ssh.service`
(trixie aliases `sshd.service` to it). Debian 12's **regular security support
ended in July 2026; LTS continues to mid-2028** — plan the move to 13, which
jumps to OpenSSH 10.0p2 with all the ≥8.8 algorithm consequences of
[§39](#39-patch-and-cve-hygiene). No firewall is active by default: a fresh
Debian answers on 22 from everywhere until you add nftables rules.

#### Ubuntu quick orientation

```bash
cat /etc/os-release | grep -E 'PRETTY_NAME|VERSION_ID'      # 22.04 / 24.04 / 26.04?
sudo systemctl status ssh.socket ssh.service --no-pager     # ✅ socket activation is the DEFAULT
sudo journalctl -u ssh -u ssh.socket --since today
sudo tail -f /var/log/auth.log                              # rsyslog still shipped
ls -la /etc/ssh/sshd_config.d/                              # ⚠️ cloud-init drop-ins live here
sudo ufw status verbose                                     # installed but disabled by default
```

⚠️ **Ubuntu gotchas:** `sshd` is **socket-activated by default since 22.10** —
`Port`/`ListenAddress` handling goes through `ssh.socket` (24.04+ reads them via
a systemd generator, but restarts still involve the socket unit; full details in
[§9.2](#92-socket-activation-when-port-is-ignored)). Cloud images ship
**`/etc/ssh/sshd_config.d/50-cloud-init.conf`** and
**`60-cloudimg-settings.conf`**, which set `PasswordAuthentication` and, being
included first, silently override anything you write in the main `sshd_config`
([§9.1](#91-drop-in-precedence-the-first-value-wins)). 26.04 "Resolute Raccoon"
(OpenSSH 10.2p1) also removed legacy GSS-API KEX algorithms — another
legacy-peer breakpoint.

#### RHEL-family quick orientation (RHEL, AlmaLinux, Rocky, Oracle)

```bash
cat /etc/os-release | grep -E 'PRETTY_NAME|VERSION_ID'      # EL8 / EL9 / EL10?
sudo systemctl status sshd --no-pager -l                    # classic sshd.service, no socket
sudo journalctl -u sshd --since today
sudo tail -f /var/log/secure                                # rsyslog default
sudo firewall-cmd --list-all                                # firewalld enabled by default
getenforce                                                  # SELinux ENFORCING by default
update-crypto-policies --show                               # system-wide crypto policy
rpm -q openssh-server
```

⚠️ **RHEL-family gotchas:** **SELinux is enforcing** — non-standard ports need
`semanage port` ([§25](#25-selinux)), and wrong contexts on `~/.ssh` are a
routine failure. **System-wide crypto policies override `sshd_config`**
([§29](#29-inspect-capabilities)) — an algorithm "mysteriously" unavailable is
usually the policy, not the config. Note the version rebase: RHEL 9 shipped
8.7p1 for years, then **jumped to OpenSSH 9.9 in RHEL 9.8** — minor-release
upgrades can carry major OpenSSH behaviour changes (`ssh-rsa`, `scp`-over-SFTP).
Alma and Rocky track RHEL versions 1:1. EL10 enables ML-KEM post-quantum KEX
through crypto-policies.

#### SLES quick orientation

```bash
cat /etc/os-release | grep -E 'PRETTY_NAME|VERSION_ID'      # SLES 12 / 15 SPx / 16?

# Service management (all SLES)
sudo systemctl status sshd --no-pager -l
sudo rcsshd status                    # legacy wrapper, SLES 12/15 only

# Firewall — SLES 12 (SuSEfirewall2)
sudo grep FW_SERVICES_EXT_TCP /etc/sysconfig/SuSEfirewall2   # must contain "ssh"
sudo SuSEfirewall2                    # re-apply after editing

# Firewall — SLES 15/16 (firewalld)
sudo firewall-cmd --list-all
sudo firewall-cmd --permanent --add-service=ssh && sudo firewall-cmd --reload

# Packages
zypper info openssh-server 2>/dev/null || zypper info openssh
```

⚠️ **SLES gotchas:**

- 🦎 **SLES 12 has no `Include` support** (OpenSSH 7.2): everything in this guide
  about drop-in files does not apply there — edit `/etc/ssh/sshd_config`
  directly, and note that many modern directives (`PerSourceMaxStartups`,
  `Include`, `*-sk` keys, `mlkem768…`) simply do not exist in that build. Its
  SHA-1 era defaults also mean modern clients may need a compatibility stanza to
  reach it ([§29](#29-inspect-capabilities)).
- 🦎 **SLES 15 SP4+ / SLES 16** moved vendor defaults to
  **`/usr/etc/ssh/sshd_config`** — see
  [§9.1](#91-drop-in-precedence-the-first-value-wins). Never edit
  `/usr/etc/ssh/*`; package updates overwrite it.
- 🦎 SUSE's shipped defaults are historically **more permissive** than
  Debian/RHEL: `UsePAM yes` with password/keyboard-interactive enabled,
  `AllowAgentForwarding yes`, historically `X11Forwarding yes` (and on SLES 12,
  `PermitRootLogin yes` was shipped explicitly). Audit with `sshd -T` rather
  than assuming upstream defaults.
- 🦎 **SLES 16** flips the posture: SELinux enforcing, remote root password login
  disabled, and the Agama installer **only enables `sshd` if a root SSH key was
  configured during installation** — a freshly installed SLES 16 may have `sshd`
  disabled entirely (`systemctl enable --now sshd`). YaST is gone; use Cockpit
  or the CLI.

## Part II — The first 60 seconds

### 3. Server-side triage (60 seconds)

```bash
# 1⃣ Is the service running at all?
sudo systemctl is-active ssh 2>/dev/null || sudo systemctl is-active sshd

# 2⃣ Is it listening where you expect?
sudo ss -lntp | grep -E ':(22|2222)\b'

# 3⃣ Is the configuration even parseable?
sudo sshd -t

# 4⃣ What do the logs say, right now?
sudo journalctl -u ssh -u sshd --since "10 minutes ago" --no-pager
sudo journalctl -u ssh -u sshd -b --no-pager | tail -100

# 5⃣ Who is currently connected?
sudo ss -tnp | grep -E ':(22|2222)\b'
who -a
```

🧱 Then inspect the firewall **that is actually present** — do not guess:

```bash
sudo firewall-cmd --list-all      2>/dev/null || true    # firewalld (RHEL-family, SLES 15/16)
sudo ufw status verbose           2>/dev/null || true    # ufw (Ubuntu)
sudo nft list ruleset             2>/dev/null | head -80 # nftables (modern default)
sudo iptables -S                  2>/dev/null | head -40 # legacy / compat layer
sudo SuSEfirewall2 status         2>/dev/null || \
  grep FW_SERVICES_EXT_TCP /etc/sysconfig/SuSEfirewall2 2>/dev/null || true   # 🦎 SLES 12
```

Cloud hosts have a **second** firewall you cannot see from inside the box:

- ☁️ AWS security groups + network ACLs
- ☁️ Azure network security groups
- ☁️ GCP VPC firewall rules
- 🏢 On-prem: upstream ACLs, IPS/IDS, "SSH inspection" middleboxes

❌ **Do not blindly modify a firewall just because one command is unavailable.**
`firewall-cmd: command not found` means firewalld is not installed — it does not
mean there is no filtering.

### 4. Client-side triage

Walk the layers bottom-up; stop at the first failure.

```bash
# 1⃣ Name resolution
getent hosts server.example.com
resolvectl query server.example.com 2>/dev/null || getent ahosts server.example.com

# 2⃣ Routing — which interface and source address will be used?
ip route get 203.0.113.20

# 3⃣ TCP reachability
nc -vz -w 5 server.example.com 22
# no netcat? bash's /dev/tcp is the near-universal fallback:
timeout 5 bash -c '</dev/tcp/server.example.com/22' && echo "✅ TCP open" || echo "❌ TCP failed"
# last-resort exotic alternative when only curl exists (containers):
curl -sv telnet://server.example.com:22 2>&1 | head -5

# 4⃣ Does the server speak SSH, and which version?
nc -w 5 server.example.com 22 </dev/null | head -1     # e.g. SSH-2.0-OpenSSH_9.6p1

# 5⃣ Full verbose handshake
ssh -vvv user@server.example.com
```

🌐 Test address families independently — dual-stack hosts fail asymmetrically all
the time:

```bash
ssh -4 -vvv user@server.example.com
ssh -6 -vvv user@server.example.com
```

🧪 Isolate *client configuration* as a variable by ignoring it entirely:

```bash
# Bypass ~/.ssh/config and /etc/ssh/ssh_config completely
ssh -F /dev/null -o StrictHostKeyChecking=accept-new -vvv user@server.example.com
```

If that works and your normal command does not, the problem is in **your client
config** — inspect it with `ssh -G` ([§30](#30-ssh--g)).

> 💡 **Reading `ssh -vvv` efficiently:** the useful lines are the *last* thing
> that succeeded and the *first* thing that failed. Grep for the phase markers:
>
> ```bash
> ssh -vvv user@host 2>&1 | grep -E \
>   'Connecting to|Connection established|Remote protocol|kex:|Server host key|Host .* is known|Authentications that can continue|Offering|Trying private key|Authenticated to|debug1: Sending command'
> ```

## Part III — Authentication

### 5. Public-key authentication

#### Check the client

```bash
ssh-add -l            # fingerprints of keys the agent holds
ssh-add -L            # full public keys the agent will offer

ls -la ~/.ssh
chmod 700 ~/.ssh
chmod 600 ~/.ssh/id_ed25519
chmod 644 ~/.ssh/id_ed25519.pub
```

#### Check the server

```bash
ls -ld /home/user
ls -ld /home/user/.ssh
ls -l  /home/user/.ssh/authorized_keys

sudo sshd -T | grep -iE 'pubkeyauthentication|authorizedkeysfile|authorizedkeyscommand|strictmodes|authenticationmethods'
```

⚠️ **`StrictModes` is enabled by default.** `sshd` refuses to use
`authorized_keys` if the file, `~/.ssh`, or the **home directory itself** is
group- or world-writable, or is not owned by the user (or root). This is the
single most common cause of "the key is right there and it still fails".

```bash
chmod 700 ~/.ssh
chmod 600 ~/.ssh/authorized_keys
chmod 750 ~            # NOT 777, and not group-writable
chown -R user:user ~/.ssh
```

🚨 **Do not blindly apply `chown -R` to a system account** (`root`, `nobody`,
service accounts) — you can break the service you are trying to fix. Check first
with `getent passwd user`.

#### Test one specific key, with nothing else in the way

```bash
ssh -o IdentitiesOnly=yes \
    -o PreferredAuthentications=publickey \
    -i ~/.ssh/id_ed25519 \
    -vvv user@server.example.com
```

`IdentitiesOnly=yes` is essential: without it the client also offers **every key
in the agent**, in agent order.

#### `Too many authentication failures`

Each offered key counts as one attempt against the server's `MaxAuthTries`
(default 6). An agent holding 10 keys will be disconnected before it reaches the
right one.

```bash
# Diagnose: how many keys is the agent pushing?
ssh-add -l | wc -l

# Fix for one connection
ssh -o IdentitiesOnly=yes -i ~/.ssh/the_right_key user@host

# Fix permanently in ~/.ssh/config
```

```text
Host server.example.com
    IdentityFile ~/.ssh/id_ed25519_prod
    IdentitiesOnly yes
```

#### Verify a key pair actually matches

```bash
# Fingerprint of the public key
ssh-keygen -lf ~/.ssh/id_ed25519.pub

# Derive the public key from the private key and fingerprint it — the two must match
ssh-keygen -y -f ~/.ssh/id_ed25519 | ssh-keygen -lf -

# Compare against what the server has authorized
ssh-keygen -lf /home/user/.ssh/authorized_keys      # fingerprints every line

# More robust for multi-key files: fingerprint line by line, so a broken
# line is pinpointed instead of hiding in bulk output
n=0
while IFS= read -r line; do
  n=$((n+1))
  case "$line" in ''|'#'*) continue ;; esac
  printf 'line %2d: ' "$n"
  ssh-keygen -lf /dev/stdin <<< "$line" 2>/dev/null || echo "🚨 UNPARSEABLE"
done < ~/.ssh/authorized_keys
```

✅ Comparing **fingerprints** is reliable. Comparing key text by eye is not — a
single wrapped line or missing newline breaks `authorized_keys` silently.

```bash
# Catch line-wrapping and stray characters
awk '{print NR": "$1" ("length($0)" chars)"}' ~/.ssh/authorized_keys
grep -c '' ~/.ssh/authorized_keys    # line count; each key must be exactly one line
file ~/.ssh/authorized_keys          # should not say "CRLF line terminators"
```

⚠️ CRLF line endings (from copy-paste through Windows) are a classic silent
failure. Fix with `sed -i 's/\r$//' ~/.ssh/authorized_keys`.

#### Deploying keys: use `ssh-copy-id`, not copy-paste

Most of the breakage above (wrapped lines, CRLF, wrong permissions, missing
`~/.ssh`) comes from pasting keys by hand. `ssh-copy-id` avoids the whole class:

```bash
# The standard way — creates ~/.ssh and authorized_keys with correct
# permissions, appends exactly one line, and skips keys already present
ssh-copy-id -i ~/.ssh/id_ed25519.pub user@server

# Through a jump host, on a non-standard port
ssh-copy-id -i ~/.ssh/id_ed25519.pub -o ProxyJump=bastion -p 2222 user@server

# Dry run: show what would be installed without changing anything
ssh-copy-id -n -i ~/.ssh/id_ed25519.pub user@server
```

⚠️ `ssh-copy-id` needs one *working* authentication path (password, an existing
key, or console-pasted temporary access) — it installs keys, it cannot bootstrap
access out of nothing. With `-i` pointing at a private key it installs the
matching `.pub`; without `-i` it installs **every** key the agent holds —
usually more than you intend, so always pass `-i`.

When no interactive path exists (cloud instance, automation), the manual
equivalent — with the same safety properties — is:

```bash
cat ~/.ssh/id_ed25519.pub | ssh user@server \
  'umask 077; mkdir -p ~/.ssh && cat >> ~/.ssh/authorized_keys'
```

### 6. `Permission denied (publickey)` — decision tree

This error means: *the server rejected every credential the client was willing
or able to offer.* Work the tree in order; do not skip steps.

```text
                  Permission denied (publickey)
                              │
        ┌─────────────────────┴─────────────────────┐
   Did the client OFFER a key?              (ssh -vvv: "Offering public key")
        │ no                                        │ yes
        ▼                                           ▼
  Agent empty / wrong path /            Did the server ACCEPT the offer?
  IdentityFile not read                 (server log: "Failed publickey for…")
        │                                           │
        ▼                                    ┌──────┴──────┐
  ssh-add -l · ssh -G host              no   │             │ yes, then failed later
  IdentitiesOnly=yes -i <key>               ▼              ▼
                                   Key not in authorized_keys   Signature/authorization
                                   · StrictModes denial          · AuthenticationMethods
                                   · wrong AuthorizedKeysFile    · Match / Allow* / Deny*
                                   · CA not trusted              · account expired / nologin
```

#### Step 1 — Is public-key authentication even enabled?

```bash
sudo sshd -T | grep -i '^pubkeyauthentication'
ssh -vvv user@server 2>&1 | grep -i 'Authentications that can continue'
```

If the server never lists `publickey`, no key will ever work.

#### Step 2 — Is the intended key offered?

```bash
ssh -vvv -o IdentitiesOnly=yes -i ~/.ssh/id_ed25519 user@server 2>&1 \
  | grep -E 'Offering|Trying private key|Server accepts key|Authentications that can continue'
```

#### Step 3 — Does the server see and accept it?

```bash
sudo journalctl -u ssh -u sshd --since "5 minutes ago" --no-pager   # works everywhere; Debian 12+ is journal-only
sudo tail -f /var/log/auth.log   2>/dev/null    # Ubuntu / Debian with rsyslog
sudo tail -f /var/log/secure     2>/dev/null    # RHEL-family
sudo grep sshd /var/log/messages 2>/dev/null | tail -20   # 🦎 SLES 12/15
```

🔍 With `LogLevel VERBOSE` the server logs the **fingerprint** it received —
compare it directly with `ssh-keygen -lf`:

```text
Failed publickey for alice from 203.0.113.10 port 51234 ssh2: ED25519 SHA256:abc123…
Accepted publickey for alice from 203.0.113.10 port 51234 ssh2: ED25519 SHA256:abc123…
```

#### Step 4 — Are permissions and ownership correct all the way down?

```bash
namei -l /home/user/.ssh/authorized_keys
```

`namei -l` shows every component of the path — this catches a world-writable
`/home` or a wrongly-owned home directory that `ls` alone would not make
obvious.

```bash
# Definitive test: temporarily raise logging and read the exact denial
sudo journalctl -u ssh -u sshd | grep -iE 'authentication refused|bad ownership|bad modes'
```

Typical server-side messages and what they mean:

| Log line                                                                         | Meaning                                                  |
| -------------------------------------------------------------------------------- | -------------------------------------------------------- |
| `Authentication refused: bad ownership or modes for directory /home/user`        | 🔏 `StrictModes` — fix permissions                       |
| `Could not open authorized keys '/home/user/.ssh/authorized_keys': No such file` | 📄 File missing or `AuthorizedKeysFile` points elsewhere |
| `User alice not allowed because not listed in AllowUsers`                        | 🚪 Authorization policy                                  |
| `User alice not allowed because account is locked`                               | 🔒 `passwd -l` / `usermod -L` / expired                  |
| `User alice not allowed because shell /sbin/nologin does not exist`              | 🐚 Invalid shell (see `/etc/shells`)                     |
| `userauth_pubkey: key type ssh-rsa not in PubkeyAcceptedAlgorithms`              | 🔐 Algorithm policy ([§29](#29-inspect-capabilities))    |
| `error: Received disconnect … Too many authentication failures`                  | 🔁 `MaxAuthTries` exhausted                              |

#### Step 5 — Is authorization restricted?

```bash
grep -RnE '^[[:space:]]*(AllowUsers|AllowGroups|DenyUsers|DenyGroups|Match|AuthorizedKeysFile|AuthorizedKeysCommand)' \
    /etc/ssh/sshd_config /etc/ssh/sshd_config.d/ 2>/dev/null
```

Also check restrictions **inside** `authorized_keys` — see the full table in
[§42](#42-authorized_keys-options-reference):

```text
from="10.0.0.0/8,!10.0.99.0/24"
command="/usr/local/bin/backup-only"
restrict
no-port-forwarding
no-agent-forwarding
no-X11-forwarding
no-pty
expiry-time="20261231"
```

#### Step 6 — Is the account itself usable?

```bash
getent passwd alice           # exists? valid shell? valid home?
sudo passwd -S alice          # L = locked, P = usable password, NP = no password
sudo chage -l alice           # account/password expiry
grep '^alice:' /etc/shadow | cut -d: -f2 | head -c3   # '!' or '*' prefix = locked
```

⚠️ A locked password (`!`) blocks **password** authentication — and, depending
on the PAM `account` stack, can block key-based logins too. `usermod -L` locks;
`usermod --expiredate 1` disables the account entirely.

## Part IV — Password and MFA

### 7. Password authentication

```bash
sudo sshd -T | grep -iE 'passwordauthentication|kbdinteractiveauthentication|permitemptypasswords|usepam|challengeresponseauthentication'
```

⚠️ **`PasswordAuthentication no` does not describe every interactive
authentication path.** If `UsePAM yes` and `KbdInteractiveAuthentication yes`,
PAM can still prompt for a password through the keyboard-interactive method.
Both must be off to truly eliminate password prompts:

```text
PasswordAuthentication no
KbdInteractiveAuthentication no
```

🧪 Prove it, rather than assuming:

```bash
# Should fail immediately with 'Permission denied (publickey)'
ssh -o PreferredAuthentications=password -o PubkeyAuthentication=no user@server
ssh -o PreferredAuthentications=keyboard-interactive -o PubkeyAuthentication=no user@server
```

#### MFA / multi-factor deployments

```bash
sudo sshd -T | grep -i authenticationmethods
```

A common architecture is a key **plus** a second factor:

```text
# Key AND second factor, both required
AuthenticationMethods publickey,keyboard-interactive

# Different policy per group
Match Group admins
    AuthenticationMethods publickey,keyboard-interactive
Match Group automation
    AuthenticationMethods publickey
```

🧠 Syntax matters: **comma** = AND (all required, in order); **space** = OR (any
one list suffices).

```text
AuthenticationMethods publickey,keyboard-interactive publickey,password
#                     └── option A ──────────────┘ └── option B ─────┘
```

Debugging MFA:

```bash
# Which methods does the server advertise, and in what order?
ssh -vvv user@server 2>&1 | grep -i 'Authentications that can continue'

# PAM side
sudo journalctl --since "5 minutes ago" | grep -iE 'pam_|google_authenticator|duo|oath'
cat /etc/pam.d/sshd
```

⚠️ TOTP-based MFA depends on **clock accuracy** on both ends. Check
`timedatectl` before debugging anything else.

🚨 **Do not repeatedly test passwords against production accounts.** You will
trigger `pam_faillock`/`pam_tally2` lockouts, fail2ban bans, source-IP penalties
([§41](#41-brute-force-defence-and-rate-limiting)) and SOC alerts — turning a
small problem into an outage plus an incident ticket.

```bash
# Check and clear a faillock lockout (RHEL-family)
sudo faillock --user alice
sudo faillock --user alice --reset

# Debian/Ubuntu equivalent
sudo pam_tally2 --user alice 2>/dev/null
sudo pam_tally2 --user alice --reset 2>/dev/null
```

## Part V — Host identity

### 8. Host-key verification

Host-key verification is what makes SSH resistant to interception. Treat a
mismatch as a **security event until proven otherwise**.

#### Inspect what you already trust

```bash
ssh-keygen -F server.example.com      # look up by hostname
ssh-keygen -F 203.0.113.20            # look up by address
ssh-keygen -l -F server.example.com   # show the fingerprint of the stored key
```

#### Inspect the server's own host keys (on the server)

```bash
sudo ls -l /etc/ssh/ssh_host_*
for f in /etc/ssh/ssh_host_*_key.pub; do
  printf '%s → ' "$f"; sudo ssh-keygen -lf "$f"
done
```

#### Retrieve the key a host is presenting

```bash
ssh-keyscan -T 5 server.example.com
ssh-keyscan -T 5 -t ed25519 server.example.com | ssh-keygen -lf -
```

🚨 **`ssh-keyscan` output is not proof of identity.** It tells you what
*something at that address* is presenting. Compare the fingerprint against a
trusted independent source: the provisioning system, the cloud console output, a
signed inventory record, or an out-of-band channel.

```bash
# Cloud instances usually print host-key fingerprints to the serial console at first boot
aws ec2 get-console-output --instance-id i-0123456789abcdef0 --output text | grep -A10 'BEGIN SSH HOST KEY'
```

#### Host-key mismatch

```text
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
```

Before touching `known_hosts`, determine which of these is true:

- 🏗️ the server was rebuilt or reimaged
- 🔄 host keys were intentionally rotated
- 🌐 DNS now points to a different machine
- ⚖️ a load balancer or anycast address fronts several hosts
- 🔁 a reused IP address (DHCP, cloud address recycling, container churn)
- 🧳 an SSH bastion / jump proxy was introduced
- 🚨 **interception is possible**

Only after independent verification should you remove the stale entry:

```bash
ssh-keygen -R server.example.com          # ✅ removes only that host
ssh-keygen -R 203.0.113.20                # remember the address entry too
```

❌ Never `rm ~/.ssh/known_hosts` — that discards every trust decision you have
ever made ([§36](#36-what-not-to-do)).

#### Scaling host-key trust

| Approach                     | How                                                       | Best for                                                                   |
| ---------------------------- | --------------------------------------------------------- | -------------------------------------------------------------------------- |
| 🎫 **SSH CA**                | `@cert-authority` in `known_hosts`, host certs on servers | Fleets — the only approach that truly scales ([§15](#15-ssh-certificates)) |
| 📦 **Managed `known_hosts`** | Config-management-distributed `/etc/ssh/ssh_known_hosts`  | Medium estates                                                             |
| 🌍 **SSHFP + DNSSEC**        | `ssh-keygen -r host` → DNS; client `VerifyHostKeyDNS yes` | DNSSEC-signed zones                                                        |
| 🆕 **`accept-new`**          | `StrictHostKeyChecking=accept-new`                        | Ephemeral/CI hosts — trusts first use, still alerts on *change*            |

⚠️ `StrictHostKeyChecking=no` is **not** the same as `accept-new`: `no` also
silently accepts *changed* keys. Never use `no` outside a throwaway lab.

#### Automatic host-key rotation: `UpdateHostKeys`

Since OpenSSH 6.8 the protocol lets an **already-authenticated** server push its
full current host-key set to the client, which updates `known_hosts` — so keys
can be rotated (or better algorithms adopted) *without* every user ever seeing
the scary mismatch banner. Since OpenSSH 8.5 it is **enabled by default**
(`UpdateHostKeys yes`).

```bash
ssh -G host | grep -i updatehostkeys      # 🔍 is it active for this host?
```

```text
Host *
    UpdateHostKeys yes        # or 'ask' to review each learned key
```

🧠 Because the update happens **inside an authenticated, verified session**, it
does not weaken trust — the server proves ownership of each new key over a
channel already anchored to an old trusted key. This is the mechanism to lean on
when migrating an estate to fresh key types (or toward certificates,
[§15](#15-ssh-certificates)) while legacy entries linger in thousands of
`known_hosts` files.

⚠️ It silently disables itself in several configurations — notably a non-default
`UserKnownHostsFile`, `VerifyHostKeyDNS yes`, wildcard host patterns matching
the entry, or certificate host keys in use. If rotation "isn't happening", check
those first (`ssh -vvv` logs the reason).

#### Dynamic host-key trust: `KnownHostsCommand`

For cloud-native and short-lived estates, OpenSSH 8.5+ clients can fetch
known-hosts data **from a command** instead of (in addition to) static files —
letting an inventory service, CMDB or vault be the source of truth:

```text
Host *.dyn.example.com
    KnownHostsCommand /usr/local/bin/fetch-hostkey %H
```

```bash
#!/usr/bin/env bash
# /usr/local/bin/fetch-hostkey — emit known_hosts lines for $1 on stdout
set -euo pipefail
curl -sf --max-time 3 "https://inventory.example.com/hostkeys/$1"
```

The command must print standard `known_hosts`-format lines to stdout and exit 0.
⚠️ It runs for **every** connection attempt — keep it fast, cache aggressively,
and remember it is now part of your trust boundary: whoever controls that
endpoint controls host identity. Pairs naturally with an `@cert-authority` line
as the fallback ([§15](#15-ssh-certificates)).

#### Hashed `known_hosts`

```bash
sudo sshd -T >/dev/null; ssh -G host | grep -i hashknownhosts
ssh-keygen -H              # hash an existing known_hosts (keeps a .old backup)
ssh-keygen -F host         # still works against a hashed file
```

Hashing hides your host inventory from anyone who reads the file (a real
post-compromise lateral-movement aid). ✅ Enable it; ⚠️ remember that `grep` will
no longer find entries — use `ssh-keygen -F`.

## Part VI — SSH configuration

### 9. Editing `sshd_config` safely

💾 **Back up first — always:**

```bash
sudo cp -a /etc/ssh/sshd_config \
    "/etc/ssh/sshd_config.backup.$(date +%Y%m%d-%H%M%S)"
```

⚠️ Store backups **outside** `/etc/ssh/sshd_config.d/` and never with a `.conf`
extension — a stray `sshd_config.d/backup.conf` becomes live configuration.

🔍 Inspect the whole picture, includes and all:

```bash
# Every active directive across the include tree
grep -RhnE '^[[:space:]]*[A-Za-z]' \
    /etc/ssh/sshd_config /etc/ssh/sshd_config.d/*.conf 2>/dev/null

# Where are the Include lines, and in what order?
grep -n -i '^[[:space:]]*Include' /etc/ssh/sshd_config
ls -la /etc/ssh/sshd_config.d/
```

✅ Validate, then inspect the result:

```bash
sudo sshd -t                       # syntax + key permission check; silent = OK
sudo sshd -T                       # full effective configuration
sudo sshd -T -C user=alice,host=server.example.com,addr=203.0.113.10
```

`sshd -t` also validates **host key permissions** — a common cause of a daemon
that refuses to start after a restore.

#### Reload versus restart

```bash
sudo systemctl reload ssh 2>/dev/null || sudo systemctl reload sshd
```

|                   | `reload`                 | `restart`                                                             |
| ----------------- | ------------------------ | --------------------------------------------------------------------- |
| Existing sessions | ✅ survive               | ⚠️ usually survive (children are re-parented), but **not guaranteed** |
| Listener          | ✅ rebinds in place      | ⛔ brief window with no listener                                      |
| Broken config     | ⚠️ old config stays live | 🚨 **daemon fails to start — you are locked out**                     |

✅ Prefer `reload`. It is the difference between "the change did not take effect"
and "nobody can log in".

⚠️ Some changes genuinely need a restart (changing `Port` under socket
activation, `ListenAddress` in some builds). Do those only with a verified
out-of-band path ([§40](#40-emergency-lockout-recovery)).

### 9.1 Drop-in precedence: the **first** value wins

This trips up almost everyone migrating from older systems.

> 🧠 In both `ssh_config` and `sshd_config`, **for each keyword the first
> obtained value is used.** Later occurrences are ignored (except for a few
> list-style keywords).

⚠️ If you come from systemd, sysctl or most layered-config systems, this is
**backwards** — there, last wins. In OpenSSH, *first* wins:

```text
/etc/ssh/sshd_config.d/50-cloud-init.conf :  PasswordAuthentication yes   ← read 1st → 🏆 WINS
/etc/ssh/sshd_config.d/60-hardening.conf  :  PasswordAuthentication no    ← read 2nd → ignored
/etc/ssh/sshd_config (below the Include)  :  PasswordAuthentication no    ← read 3rd → ignored

sshd -T → passwordauthentication yes      # 😬 despite two files saying "no"
```

To beat that cloud-init drop-in you must sort **before** it: name yours
`40-hardening.conf` (or remove/modify `50-cloud-init.conf` via cloud-init's own
config).

On Debian 12+, Ubuntu 22.04+, RHEL 9+ and friends, `/etc/ssh/sshd_config` starts
with:

```text
Include /etc/ssh/sshd_config.d/*.conf
```

…**at the top of the file**. Consequences:

- ✅ A drop-in in `sshd_config.d/` **overrides** the main file — that is the
  intended mechanism.
- ❌ Editing `PasswordAuthentication` in `/etc/ssh/sshd_config` does nothing if\
  a drop-in already set it. (Ubuntu/Debian cloud images ship
  `50-cloud-init.conf` and `60-cloudimg-settings.conf` doing exactly this — and
  since drop-ins read in lexical order, `50-cloud-init.conf` beats
  `60-cloudimg-settings.conf`, which beats the main file.)
- 🔢 Drop-ins are read in **lexical order**, so `10-*.conf` beats `50-*.conf`.
- ⚠️ Only files matching the glob (usually `*.conf`) are read.

```bash
# Find who actually set a directive
sudo grep -RniE '^[[:space:]]*(PasswordAuthentication|PermitRootLogin|PubkeyAuthentication)' \
    /etc/ssh/sshd_config /etc/ssh/sshd_config.d/ 2>/dev/null

# Then confirm what won
sudo sshd -T | grep -iE 'passwordauthentication|permitrootlogin|pubkeyauthentication'
```

✅ **Recommended practice:** make all local changes in a single, clearly named
drop-in — e.g. `/etc/ssh/sshd_config.d/90-org-hardening.conf` — and leave the
distribution file untouched so package upgrades stay clean. Pick the numeric
prefix deliberately: lower number = higher precedence.

> 🚨 **Check that the `Include` line exists before you rely on a drop-in — on EL8
> it does not.** Measured on AlmaLinux 8.10 (`openssh-server-8.0p1-30.el8_10`):
> the shipped `/etc/ssh/sshd_config` has **no `Include` line** and
> `/etc/ssh/sshd_config.d/` **does not exist**. EL 9.8 and 10.2 ship both.
>
> sshd 8.0 *supports* `Include` — the directive arrived in OpenSSH 7.3 — so
> nothing errors. You create the directory, write `90-org-hardening.conf`,
> `sshd -t` passes, the service restarts cleanly, and **not one line of it is
> ever read**. This is the failure mode with no error message, so verify rather
> than assume:
>
> ```bash
> grep -iE '^[[:space:]]*Include' /etc/ssh/sshd_config || echo 'NO Include — drop-ins are NOT read'
> ```
>
> On a host without it, either add the `Include` line yourself (top of the file,
> before any keyword you intend to override) or edit `/etc/ssh/sshd_config`
> directly and accept the package-upgrade merge. Confirm with `sshd -T` either
> way — that reads the real effective configuration, drop-ins included.

#### SUSE: vendor defaults live in `/usr/etc/ssh/`

On SLES 15 SP4+ / SLES 16 (and openSUSE Leap 15.4+), the packaged defaults moved
out of `/etc` entirely:

```text
/etc/ssh/sshd_config.d/*.conf     ← ✅ your overrides — read FIRST, always win
/etc/ssh/sshd_config              ← only if the admin created one
/usr/etc/ssh/sshd_config          ← 📦 vendor defaults — read LAST
/usr/etc/ssh/sshd_config.d/*.conf ← 📦 vendor drop-ins (SP6+ crypto policy lives here)
```

Because the first obtained value still wins, a file in `/etc/ssh/sshd_config.d/`
overrides everything below it. Consequences:

- ❌ **Never edit `/usr/etc/ssh/*`** — `zypper` updates overwrite it without an
  `.rpmnew` courtesy.
- 🔍 An `sshd_config` missing from `/etc/ssh/` on SLES is **normal**, not a
  broken install — look in `/usr/etc/ssh/`.
- ⚙️ The same split applies to the client: `/etc/ssh/ssh_config.d/` vs
  `/usr/etc/ssh/ssh_config`.
- 🦎 **SLES 12 predates all of this**: OpenSSH 7.2 has no `Include` at all — one
  monolithic `/etc/ssh/sshd_config`, edited directly.

```bash
# SUSE: where is a directive really coming from?
sudo grep -RniE '^[[:space:]]*PasswordAuthentication' \
    /etc/ssh/sshd_config /etc/ssh/sshd_config.d/ \
    /usr/etc/ssh/sshd_config /usr/etc/ssh/sshd_config.d/ 2>/dev/null
sudo sshd -T | grep -i passwordauthentication      # 🧪 …and what won
```

⚠️ `Match` blocks in a drop-in extend to the end of that file. Always put
`Match` blocks **last** in any file, or terminate them with `Match all`.

### 9.2 Socket activation: when `Port` is ignored

On **Ubuntu 22.10+ this is the default**; on **Debian 12/13** `ssh.socket` ships
as an option that may or may not be active — check rather than assume.
RHEL-family and SLES use the classic always-running daemon. Under socket
activation the *socket unit* — not `sshd_config` alone — controls the listening
port and address.

🆕 Nuance by release: on Ubuntu 22.10–23.10 the socket unit's `ListenStream` is
authoritative and `Port` in `sshd_config` is ignored outright; from **Ubuntu
24.04** a systemd generator reads `Port`/`ListenAddress` out of `sshd_config`
and rewrites the socket, so edits to `sshd_config` *do* work — but only take
effect after `systemctl daemon-reload && systemctl restart ssh.socket`, which is
why they appear ignored.

```bash
# Which mode are you in?
systemctl is-enabled ssh.socket ssh.service 2>/dev/null
systemctl status ssh.socket --no-pager 2>/dev/null
```

If `ssh.socket` is active, changing `Port 2222` in `sshd_config` has **no
effect**. Change the socket instead:

```bash
sudo systemctl edit ssh.socket
```

```text
[Socket]
ListenStream=
ListenStream=2222
```

```bash
sudo systemctl daemon-reload
sudo systemctl restart ssh.socket
ss -lntp | grep -E ':2222\b'      # 🧪 verify
```

To go back to a classic always-running daemon:

```bash
sudo systemctl disable --now ssh.socket
sudo systemctl enable  --now ssh.service
```

⚠️ Under socket activation, `MaxStartups` and `PerSourcePenalties` behave
differently (systemd accepts the connection first), and `journalctl -u ssh` may
not show what you expect — check `journalctl -u ssh.socket` too.

### 10. `Match` blocks

`Match` is the most common source of "but the config says…" confusion.

```text
Match User backup
    ForceCommand internal-sftp
    PasswordAuthentication no
    AllowTcpForwarding no
```

🧠 **Rules to internalise:**

1. A `Match` block runs until the **next `Match`** or **end of file** —
   indentation is cosmetic.
2. Criteria: `User`, `Group`, `Host`, `LocalAddress`, `LocalPort`, `Address`,
   `RDomain`, plus `All`.
3. Multiple criteria on one line are **AND**ed; comma-separated values within a
   criterion are **OR**ed.
4. Only a subset of keywords is permitted inside `Match` — `sshd -t` will tell
   you which are not.
5. `Match` blocks are evaluated **in order**; the first value obtained still
   wins.
6. `Match all` resets back to global scope.

Useful patterns:

```text
# Admins only from the management network
Match Group admins Address 10.10.0.0/24
    AuthenticationMethods publickey,keyboard-interactive

# Automation account: key only, no interactivity, no forwarding
Match User ci-runner
    AuthenticationMethods publickey
    PermitTTY no
    DisableForwarding yes
    AllowUsers ci-runner

# Negation: everyone EXCEPT the jump network loses forwarding
Match Address *,!10.10.0.0/24
    AllowTcpForwarding no

# Different policy on a second listening port
Match LocalPort 2222
    PasswordAuthentication no
    PermitRootLogin no

Match all
    # back to global scope
```

🧪 **Always verify a `Match` block by simulation, never by reading:**

```bash
diff -u \
  <(sudo sshd -T | sort) \
  <(sudo sshd -T -C user=backup,host=server.example.com,addr=203.0.113.10 | sort)
```

⚠️ **`sshd -T -C` cannot evaluate `Match Group`** unless the user actually
belongs to the group on that host — it resolves group membership live. And
`Match Host` matches the *client-supplied* hostname, which is not authenticated:
never use it as a security control. Use `Match Address` (or `LocalAddress`) for
anything that matters.

## Part VII — Security hardening

### 11. Establish the threat model first

🧠 Hardening is a **policy exercise**, not a magic list of directives. Answer
these before you edit anything:

| #   | Question                              | Why it matters                                                           |
| --- | ------------------------------------- | ------------------------------------------------------------------------ |
| 1   | 👥 Who should connect?                | Drives `AllowGroups`                                                     |
| 2   | 🌍 From where?                        | Drives `Match Address`, `from=`, firewall                                |
| 3   | 🔑 With which authentication method?  | Drives `AuthenticationMethods`                                           |
| 4   | 🐚 Is shell access required?          | Drives `ForceCommand`, `PermitTTY`                                       |
| 5   | 📁 Is SFTP required?                  | Drives `Subsystem`, `ChrootDirectory`                                    |
| 6   | 🔀 Is port forwarding required?       | Drives `AllowTcpForwarding`, `PermitOpen`                                |
| 7   | 🧳 Is agent forwarding required?      | Drives `AllowAgentForwarding`                                            |
| 8   | 👑 Is root access required?           | Drives `PermitRootLogin`                                                 |
| 9   | 🌐 Is the service Internet-facing?    | Drives rate limiting, exposure, monitoring                               |
| 10  | 🔢 Is MFA available?                  | Drives `KbdInteractiveAuthentication`                                    |
| 11  | ♻️ How are credentials revoked?       | Drives CA + KRL design ([§43](#43-key-revocation-lists-krl))             |
| 12  | 🚑 How is emergency access recovered? | Drives [§40](#40-emergency-lockout-recovery) — **answer this one first** |

⚠️ Question 12 is not optional. A hardening project without a tested recovery
path is an outage waiting for a schedule.

### 12. High-value controls

🔍 Inspect what is currently in force:

```bash
sudo sshd -T | grep -iE 'permitrootlogin|passwordauthentication|kbdinteractiveauthentication|pubkeyauthentication|x11forwarding|allowtcpforwarding|allowagentforwarding|disableforwarding|maxauthtries|maxstartups|logingracetime|strictmodes|permituserenvironment|permitemptypasswords|usedns|allowusers|allowgroups|logl'
```

A **candidate** hardened baseline — ⚠️ only where compatible with the
environment:

```text
# ── Identity & authentication ───────────────────────────────
PermitRootLogin no                  # or 'prohibit-password' if automation needs root
PubkeyAuthentication yes
PasswordAuthentication no
KbdInteractiveAuthentication no     # ⚠️ MFA deployments often need this ON
PermitEmptyPasswords no
AuthenticationMethods publickey
MaxAuthTries 3
LoginGraceTime 30                   # ⏱️ shrinks the pre-auth attack window
StrictModes yes

# ── Authorization ───────────────────────────────────────────
AllowGroups sshusers
PermitUserEnvironment no            # ⚠️ 'yes' lets authorized_keys set LD_PRELOAD
UseDNS no                           # ⏱️ avoids reverse-DNS stalls; breaks hostname-based rules

# ── Forwarding & session ────────────────────────────────────
X11Forwarding no
AllowTcpForwarding no               # ⚠️ bastions need this ON
AllowAgentForwarding no
AllowStreamLocalForwarding no
GatewayPorts no
PermitTunnel no

# ── Availability ────────────────────────────────────────────
MaxStartups 10:30:60
MaxSessions 4
ClientAliveInterval 300
ClientAliveCountMax 2               # ⏱️ ≈10 min to reap a dead session

# ── Observability ───────────────────────────────────────────
LogLevel VERBOSE                    # logs key fingerprints — worth it
```

🚨 **Do not copy this blindly.** In particular:

- MFA typically **requires** `KbdInteractiveAuthentication yes`.
- Bastions **require** `AllowTcpForwarding yes`.
- Ansible, Git-over-SSH and backup tooling may need `PermitTTY`, `AcceptEnv` or
  forwarding.
- `ClientAliveCountMax 2` will disconnect legitimately idle sessions on lossy
  links.

🚨 **`AuthenticationMethods publickey` (and `PasswordAuthentication no`) are 🔴
ACCESS CHANGES with no fallback.** The moment they apply, an account whose
`authorized_keys` is missing, stale, or permission-broken is locked out —
including yours. Sequence it:

1. 🔑 Install and **test** the key path first:

   ```bash
   ssh -o PreferredAuthentications=publickey \
       -o PasswordAuthentication=no user@server true
   ```

   must succeed for every account that matters.

2. ✏️ Only then enforce key-only authentication.

3. 🧪 Verify again from a second session **before** closing the one you have
   (Golden rule, [§0](#0-scope-and-safety-model)) — with a rollback armed
   ([§37](#37-safe-ssh-configuration-rollout)) and a break-glass path known
   ([§40](#40-emergency-lockout-recovery)).

✅ Restrict the login population to the smallest workable set:

```text
AllowGroups sshusers
```

or, for very small estates:

```text
AllowUsers alice bob
AllowUsers deploy@10.10.0.0/24        # 🆕 user@pattern restricts source too
```

⚠️ **Deny wins, and it is evaluated first.** `sshd_config(5)` gives the order
within each pair as `DenyUsers` then `AllowUsers`, and `DenyGroups` then
`AllowGroups`. So `AllowUsers alice bob` together with `DenyUsers bob` still
refuses bob — a `Deny*` entry is **not** made irrelevant by an allow-list.

Separately: if any `Allow*` directive is present at all, everyone not matching
it is refused. The two rules compose — Deny excludes, then Allow narrows what is
left. Verify with a real account before relying on either.

```bash
# `sshd -T -C` resolves MATCH BLOCKS ONLY — it does NOT apply AllowUsers /
# AllowGroups / DenyUsers / DenyGroups, which are authentication-time decisions.
# It prints byte-identical output for `user=alice` and `user=mallory`, so it can
# never prove an access rule. Use it for Match resolution:
sudo sshd -T -C user=alice,addr=10.10.0.5 | grep -iE 'allowgroups|permitrootlogin'

# Prove membership from the identity database:
getent group sshusers          # who is actually in the group
id -nG alice                   # what the account really resolves to

# Then prove BOTH directions with real logins (the member half is the one that
# locks you out if it fails):
ssh -o BatchMode=yes alice@server true         ; echo "member  exit=$?"   # expect 0
ssh -o BatchMode=yes not-a-member@server true  ; echo "outsider exit=$?"  # expect non-zero
```

#### The port-change question

Moving SSH off port 22 is **obscurity, not security**. It measurably reduces log
noise from untargeted scanning, and does nothing against a targeted attacker.

|          | ✅ Pro                    | ❌ Con                                                                                      |
| -------- | ------------------------- | ------------------------------------------------------------------------------------------- |
| Alt port | Less commodity scan noise | Breaks tooling/monitoring assumptions; SELinux needs `semanage port`; no real security gain |

If you do it on SELinux systems:

```bash
sudo semanage port -a -t ssh_port_t -p tcp 2222 || sudo semanage port -m -t ssh_port_t -p tcp 2222
sudo firewall-cmd --permanent --add-port=2222/tcp && sudo firewall-cmd --reload
```

✅ A far better investment than a port change: allow-list the source networks,
require keys, and add rate limiting
([§41](#41-brute-force-defence-and-rate-limiting)).

### 13. Forwarding controls

| Directive                    | Controls                           | Notes                                                    |
| ---------------------------- | ---------------------------------- | -------------------------------------------------------- |
| `AllowTcpForwarding`         | `-L`, `-R`, `-D`                   | `local` / `remote` / `yes` / `no`                        |
| `AllowAgentForwarding`       | `-A`                               | 🧳 Trust-boundary decision ([§16](#16-agent-forwarding)) |
| `AllowStreamLocalForwarding` | Unix-socket forwarding             | Often forgotten                                          |
| `X11Forwarding`              | `-X`, `-Y`                         | Historically a rich attack surface                       |
| `GatewayPorts`               | Binding forwards to non-loopback   | `no` / `yes` / `clientspecified`                         |
| `PermitOpen`                 | Which destinations `-L` may reach  | ✅ Allow-list, e.g. `PermitOpen 10.0.0.5:5432`           |
| `PermitListen`               | Which addresses `-R` may bind      | ✅ Allow-list for reverse tunnels                        |
| `PermitTunnel`               | `tun` device forwarding (VPN mode) | Usually `no`                                             |
| `DisableForwarding`          | 🔒 **All of the above at once**    | Simplest correct answer for restricted accounts          |

🚨 **`ForceCommand` does not disable forwarding.** An account with
`ForceCommand internal-sftp` can still open TCP tunnels, forward the agent and
forward X11 unless you say otherwise. This is a routinely exploited
misconfiguration.

```text
Match Group sftpusers
    ForceCommand internal-sftp
    DisableForwarding yes        # ✅ the line people forget
    PermitTTY no
```

🧪 **Test that prohibited forwarding is actually prohibited** — never assume:

```bash
# Should FAIL with "administratively prohibited"
ssh -o ExitOnForwardFailure=yes -L 9999:127.0.0.1:80 -N user@server &
sleep 2; kill %1 2>/dev/null

# Reverse forward should also fail
ssh -o ExitOnForwardFailure=yes -R 9998:127.0.0.1:80 -N user@server

# Agent forwarding: if blocked, SSH_AUTH_SOCK will be empty on the remote side
ssh -A user@server 'echo "SSH_AUTH_SOCK=[$SSH_AUTH_SOCK]"'
```

✅ A test that *proves the negative* is worth more than any amount of config
review.

## Part VIII — Keys, certificates and security keys

### 14. User keys

```bash
# Modern default: Ed25519, with a KDF work factor on the passphrase
ssh-keygen -t ed25519 -a 100 -C "alice@workstation-2026"

# When RSA is unavoidable (legacy peers): 4096 bits minimum
ssh-keygen -t rsa -b 4096 -a 100 -C "alice@legacy"
```

| Type          | Status                      | Notes                                                               |
| ------------- | --------------------------- | ------------------------------------------------------------------- |
| `ed25519`     | ✅ **Preferred**            | Fast, small, no parameter choices to get wrong                      |
| `ed25519-sk`  | ✅ **Preferred + hardware** | FIDO2-backed; private key cannot be exfiltrated                     |
| `ecdsa-sk`    | ✅ Acceptable               | For authenticators without Ed25519 support                          |
| `rsa` (≥3072) | 🟡 Acceptable               | Only for interoperability; ensure `rsa-sha2-256/512`, not `ssh-rsa` |
| `ecdsa`       | 🟡 Tolerated                | NIST curves; no advantage over Ed25519                              |
| `dsa`         | ⛔ **Removed**              | Disabled by default since OpenSSH 7.0; support removed in 10.0      |

🔍 Inspect and verify:

```bash
ssh-keygen -lf ~/.ssh/id_ed25519.pub                    # fingerprint
ssh-keygen -lvf ~/.ssh/id_ed25519.pub                   # + ASCII art (good for phone comparison)
ssh-keygen -y -f ~/.ssh/id_ed25519 | ssh-keygen -lf -   # derive from private, must match

# Is this private key passphrase-protected?
ssh-keygen -y -f ~/.ssh/id_ed25519 </dev/null >/dev/null 2>&1 \
  && echo "🚨 NO passphrase" || echo "✅ passphrase set"

# Add or change a passphrase on an existing key
ssh-keygen -p -a 100 -f ~/.ssh/id_ed25519
```

🚨 **Never copy private keys to servers.** If a workflow seems to need it, the
correct answers are agent forwarding to a *trusted* host, `ProxyJump`, a deploy
key scoped to one repository, or a short-lived certificate — in roughly that
order of preference.

```bash
# Audit: find private keys that should not be on a server
sudo find /home /root /opt /srv -type f \
  \( -name 'id_*' ! -name '*.pub' -o -name '*.pem' \) \
  -exec sh -c 'head -1 "$1" | grep -q "PRIVATE KEY" && echo "⚠️  $1"' _ {} \; 2>/dev/null
```

#### Hardware-backed keys (FIDO/U2F)

```bash
# Touch-required, resident-capable Ed25519 key on a security token
ssh-keygen -t ed25519-sk -O resident -O application=ssh:prod -C "alice-yubikey"

# Authenticators lacking Ed25519 support
ssh-keygen -t ecdsa-sk

# Require a PIN as well as a touch
ssh-keygen -t ed25519-sk -O verify-required
```

| Option                    | Effect                                                                              |
| ------------------------- | ----------------------------------------------------------------------------------- |
| `-O resident`             | Key stored **on the token** — recoverable on a new machine with `ssh-keygen -K`     |
| `-O verify-required`      | 🔢 PIN required in addition to touch                                                |
| `-O no-touch-required`    | ⚠️ Removes the presence check — weakens the main benefit; server must also allow it |
| `-O application=ssh:name` | Namespaces multiple keys on one token                                               |

Server side, to *require* touch-verified keys:

```text
PubkeyAuthOptions verify-required
```

✅ Enrol **two** tokens (primary + backup stored securely) before making hardware
keys mandatory, and keep a break-glass path
([§40](#40-emergency-lockout-recovery)).

```bash
ssh-keygen -K            # 🔄 recover resident keys from a token onto a new machine
```

⚠️ `*-sk` keys need `libfido2` and a working `ssh-sk-helper`; some minimal
distro builds omit them. Verify with `ssh -Q key | grep sk`.

### 15. SSH certificates

🧠 Certificates replace *"copy this public key to every server"* with *"trust
this CA, issue short-lived credentials."* This is the single biggest structural
improvement available to an SSH estate.

```text
        🏛️  CA private key (offline / HSM / vault)
                     │ signs
       ┌─────────────┴─────────────┐
       ▼                           ▼
  👤 User certificates       🖥️ Host certificates
  (short-lived, principals) (removes known_hosts churn)
       │                           │
       ▼                           ▼
  server: TrustedUserCAKeys   client: @cert-authority in known_hosts
```

#### Create the CAs (use *separate* keys for hosts and users)

```bash
ssh-keygen -t ed25519 -a 100 -f user_ca -C "user-ca@example.com"
ssh-keygen -t ed25519 -a 100 -f host_ca -C "host-ca@example.com"
```

#### Issue a user certificate

```bash
ssh-keygen -s user_ca \
  -I "alice@2026-08-23" \
  -n alice,deploy \
  -V +8h \
  -O clear \
  -O permit-pty \
  -O source-address=10.10.0.0/24 \
  ~/.ssh/id_ed25519.pub
# → produces ~/.ssh/id_ed25519-cert.pub
```

| Flag                 | Meaning                                                                                |
| -------------------- | -------------------------------------------------------------------------------------- |
| `-I`                 | 🏷️ Key ID — appears in server logs; make it identifying and unique                     |
| `-n`                 | 👥 Principals: which usernames this cert may log in as                                 |
| `-V +8h`             | ⏱️ Validity window — short is the whole point                                          |
| `-O clear`           | 🔒 Strip all default permissions, then re-add only what is needed                      |
| `-O source-address=` | 🌍 Network restriction baked into the credential                                       |
| `-O force-command=`  | 🔨 Pin the cert to one command                                                         |
| `-z`                 | 🔢 Serial number — needed for precise revocation ([§43](#43-key-revocation-lists-krl)) |

#### Issue a host certificate

```bash
ssh-keygen -s host_ca -I "web01" -h -n web01.example.com,web01,10.0.0.11 \
  -V +52w /etc/ssh/ssh_host_ed25519_key.pub
```

```text
# /etc/ssh/sshd_config
HostKey            /etc/ssh/ssh_host_ed25519_key
HostCertificate    /etc/ssh/ssh_host_ed25519_key-cert.pub
TrustedUserCAKeys  /etc/ssh/user_ca.pub
RevokedKeys        /etc/ssh/revoked_keys.krl
```

```text
# client ~/.ssh/known_hosts or /etc/ssh/ssh_known_hosts
@cert-authority *.example.com ssh-ed25519 AAAAC3NzaC1... host-ca@example.com
```

🔍 Inspect any certificate before trusting it:

```bash
ssh-keygen -L -f ~/.ssh/id_ed25519-cert.pub
```

Review: **principals**, **validity window**, **serial**, **key ID**, **critical
options** and **extensions**. An empty principals list on a *user* cert means
"any user" — almost always wrong.

🧪 Verify the client is actually presenting the cert:

```bash
ssh -vvv user@server 2>&1 | grep -iE 'certificate|cert-|Offering'
sudo journalctl -u ssh -u sshd | grep -i 'ID .* serial'
```

🚨 **Protect CA private keys as top-tier infrastructure credentials**: offline,
in an HSM, or in a vault with audited, short-lived signing operations. A leaked
user CA key is equivalent to a valid credential for every server in the estate.

⚠️ Certificates depend on **clock accuracy**. A host whose clock is 20 minutes
fast will reject every freshly issued short-lived certificate. Deploy
`chrony`/`systemd-timesyncd` before deploying certificates.

## Part IX — SSH agent

### 16. Agent forwarding

🧠 Agent forwarding is a **trust-boundary decision**, not a convenience setting.
Anyone with root on the remote host — or any process able to reach the forwarded
socket — can use your agent to authenticate **as you**, to anywhere your keys
are accepted, for as long as the session lasts.

```bash
ssh-add -l                 # 🔍 what would be exposed?
ssh -A user@bastion        # only where genuinely required
```

✅ Configure it explicitly rather than globally:

```text
Host bastion.example.com
    ForwardAgent yes

Host *
    ForwardAgent no          # ✅ default-deny
```

#### Better alternatives, in order of preference

| Approach                      | Why it is better                                                   |
| ----------------------------- | ------------------------------------------------------------------ |
| 🥇 `ProxyJump` (`-J`)         | Keys never leave your workstation; the bastion only forwards bytes |
| 🥈 Confirmation-required keys | `ssh-add -c` prompts locally for **every** use                     |
| 🥉 Time-limited agent keys    | `ssh-add -t 1h` auto-expires                                       |
| 4️⃣ Certificates               | Short validity limits the damage window                            |
| 5️⃣ Agent forwarding           | Last resort, to trusted hosts only                                 |

```bash
ssh-add -c -t 4h ~/.ssh/id_ed25519      # ✅ confirm each use, expire after 4 h
ssh -J bastion.example.com internal.example.com   # 🥇 no agent exposure at all
```

🔍 Detect exposure on a host you are logged into:

```bash
echo "$SSH_AUTH_SOCK"
ssh-add -l                       # if this lists keys, they are usable by this host
ls -l /tmp/ssh-*/agent.*         # other users' forwarded agents — a lateral-movement target
```

🚨 If you ever forwarded an agent to a host that later turned out to be
compromised, treat every key in that agent as compromised
([§32](#32-suspected-compromised-ssh-credentials)).

## Part X — Networking failures

### 17. Connection refused

`Connection refused` means a TCP **RST** came back: something answered, and said
no. That is *good news* — the packets are reaching the host.

```bash
# Is anything listening?
sudo ss -lntp | grep ':22'

# Is the service up?
sudo systemctl status ssh --no-pager 2>/dev/null || sudo systemctl status sshd --no-pager

# Did it fail to start because of a config error?
sudo sshd -t
sudo journalctl -u ssh -u sshd -b --no-pager | tail -40
```

⚠️ **Check the bind address, not just the port:**

```bash
sudo ss -lntp | grep sshd
```

| Listener       | Meaning                                                                        |
| -------------- | ------------------------------------------------------------------------------ |
| `0.0.0.0:22`   | ✅ All IPv4 addresses                                                          |
| `[::]:22`      | ✅ All IPv6 (and often IPv4 via v4-mapped, depending on `net.ipv6.bindv6only`) |
| `127.0.0.1:22` | 🚨 **Loopback only** — no remote connection can ever succeed                   |
| `10.0.0.5:22`  | ⚠️ One address only — fails on every other interface                           |

Other causes of RST:

- 🧱 A firewall configured to **REJECT** rather than DROP
  (`--reject-with tcp-reset`)
- 🧩 `ListenAddress` on an interface that no longer exists → daemon started but
  bound nothing
- 🐳 Container/NAT port mapping missing
- 🆕 Socket activation disabled or masked
  ([§9.2](#92-socket-activation-when-port-is-ignored))

```bash
# Prove it from the host itself — removes the network from the equation
ssh -vvv -o ProxyCommand=none localhost
nc -vz 127.0.0.1 22
```

If localhost works and remote does not, the problem is 🧱 network filtering or 🔌
bind address — not `sshd`.

### 18. Connection timeout

A timeout means packets are being **dropped silently** — the classic firewall
signature.

```bash
# Client side
ip route get SERVER_IP
ping -c 3 SERVER_IP                 # ⚠️ ICMP is often blocked; a failure here proves nothing
nc -vz -w 5 SERVER_IP 22
tracepath SERVER_IP
traceroute -T -p 22 SERVER_IP 2>/dev/null    # TCP traceroute follows the SSH path
mtr -T -P 22 -c 20 --report SERVER_IP 2>/dev/null
```

On the server, watch for the client's packets:

```bash
sudo tcpdump -ni any 'host CLIENT_IP and tcp port 22' -c 50
```

| What you see                                  | Interpretation                                                    |
| --------------------------------------------- | ----------------------------------------------------------------- |
| ❌ Nothing at all                             | Blocked **upstream** — cloud SG, ACL, ISP, or wrong host entirely |
| ✅ SYN in, ❌ no SYN/ACK out                  | Host firewall dropping, or nothing listening in a way that RSTs   |
| ✅ SYN in, ✅ SYN/ACK out, 🔁 SYN retransmits | **Asymmetric routing** or return path blocked                     |
| ✅ Handshake, then stall after ~few KB        | 🧩 **MTU / PMTU black hole** — see below                          |

#### The MTU black hole

Symptom: TCP connects, the SSH banner appears, then everything freezes — often
exactly during key exchange or the first large output. Typical on VPN, PPPoE,
GRE/IPsec or some cloud overlays where ICMP "fragmentation needed" is filtered.

```bash
# Find the real path MTU (subtract 28 for IPv4 headers)
ping -M do -s 1472 -c 3 SERVER_IP     # 1472 + 28 = 1500
ping -M do -s 1400 -c 3 SERVER_IP     # try progressively smaller
tracepath SERVER_IP                    # reports 'pmtu' directly

# Temporary confirmation (client interface)
sudo ip link set dev eth0 mtu 1400

# Durable server-side fix: clamp MSS for forwarded traffic
sudo nft add rule inet filter forward tcp flags syn tcp option maxseg size set rt mtu 2>/dev/null
sudo iptables -t mangle -A FORWARD -p tcp --tcp-flags SYN,RST SYN -j TCPMSS --clamp-mss-to-pmtu
```

✅ If lowering the MTU fixes it, the real fix is on the network path (allow ICMP
type 3 code 4, or clamp MSS) — not permanently crippling every client's MTU.

### 19. IPv4 versus IPv6

Dual-stack hosts fail in ways that look random until you split the families.

```bash
ssh -4 -vvv user@host        # force IPv4
ssh -6 -vvv user@host        # force IPv6
getent ahosts host           # what does resolution actually return, and in what order?
ss -lntp | grep ':22'        # is sshd listening on both families?
```

| Finding                                 | Likely cause                                                                     |
| --------------------------------------- | -------------------------------------------------------------------------------- |
| `-4` works, `-6` times out              | 🧱 IPv6 firewall rule missing (`ip6tables`/`nft inet` vs `ip`), or no IPv6 route |
| `-6` works, `-4` fails                  | 🧱 IPv4 NAT/SG rule missing                                                      |
| Both work, plain `ssh` is slow to start | ⏱️ Happy-eyeballs style fallback after an IPv6 timeout                           |
| Different host key per family           | ⚠️ **Two different machines** behind one name — load balancer or split DNS       |

```text
# Pin a family for one host, in ~/.ssh/config
Host legacy.example.com
    AddressFamily inet
```

🚨 **Do not disable IPv6 system-wide to hide an IPv6 routing or firewall
problem.** You will break other services and the underlying misconfiguration
will resurface elsewhere. Fix the rule.

```bash
# Is the IPv6 ruleset actually populated?
sudo nft list ruleset 2>/dev/null | grep -A5 'ip6\|inet'
sudo ip6tables -S 2>/dev/null
sudo firewall-cmd --list-all --zone=public   # firewalld covers both families
```

## Part XI — Slow and hanging sessions

### 20. Slow *before* authentication

```bash
# Time-stamp every debug line to see exactly where the seconds go.
# `ts` comes from the moreutils package (apt/dnf/zypper install moreutils) and is
# absent on minimal/container images — the second pipeline is the no-dependency fallback.
ssh -vvv user@host 2>&1 | ts '[%H:%M:%.S]' 2>/dev/null \
  || ssh -vvv user@host 2>&1 | while IFS= read -r l; do printf '[%s] %s\n' "$(date +%T.%3N)" "$l"; done
```

Common culprits, and how to test each **one at a time**:

| Suspect                     | Test                                                                                                                            | Fix direction                                                       |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| 🌐 Reverse DNS              | `sudo sshd -T \| grep -i usedns`                                                                                                | `UseDNS no` — very common ~5–30 s stall                             |
| 🎟️ GSSAPI/Kerberos          | `ssh -o GSSAPIAuthentication=no user@host`                                                                                      | Disable if unused (client and server)                               |
| 🧩 PAM / LDAP / SSSD        | `time getent passwd user` on the server                                                                                         | Fix directory timeouts, enable caching                              |
| 🔍 NSS lookups              | `strace -f -c -p $(pgrep -of sshd)` — `-o` picks the oldest (parent) PID; `pgrep -f 'sshd: '` can return several and break `-p` | Identify the blocking source                                        |
| 🔢 MFA backend              | Watch `journalctl` during login                                                                                                 | Check RADIUS/TOTP service reachability                              |
| 🧱 Firewall inspection      | Compare from another network                                                                                                    | "SSH inspection" middleboxes add latency                            |
| 🧩 MTU                      | [§18](#18-connection-timeout)                                                                                                   | Clamp MSS                                                           |
| 🎲 Entropy (legacy kernels) | `cat /proc/sys/kernel/random/entropy_avail`                                                                                     | Rare on modern kernels; install `haveged` only if genuinely starved |

```bash
# Bisect the client's contribution
ssh -o GSSAPIAuthentication=no \
    -o PreferredAuthentications=publickey \
    -o ControlMaster=no \
    -F /dev/null -vvv user@host
```

✅ **Test one hypothesis at a time.** Changing four settings at once and finding
it "works now" leaves you with no knowledge and four unexplained changes.

### 21. Authentication succeeds but shell hangs

The credential worked; the *session* is stuck. Split the two:

```bash
# Does a non-interactive command return? (skips most shell startup)
ssh user@host 'id; pwd; printf "%s\n" "$SHELL"; true'

# Does a raw command bypassing the login shell return?
ssh user@host '/bin/echo alive'

# Force a TTY to see whether the pty allocation is the problem
ssh -tt user@host 'echo tty-ok'
```

🔍 Then investigate the server:

```bash
sudo journalctl -u ssh -u sshd --since "5 minutes ago" --no-pager
getent passwd user            # 🐚 valid shell? 🏠 home directory that exists?
ls -la /home/user
sudo -u user timeout 10 bash -lc 'echo login-shell-ok'   # times out? shell startup is the problem
mount | grep -E 'nfs|cifs|autofs'                        # 🐌 network home directories
```

| Cause                   | Signature                                                                       |
| ----------------------- | ------------------------------------------------------------------------------- |
| 🐚 Broken/missing shell | `getent passwd` shows a nonexistent path                                        |
| 🏠 Inaccessible home    | `ls` hangs or permission denied                                                 |
| 🗄️ NFS/automount stall  | `mount` shows NFS; `df` hangs                                                   |
| 🧩 PAM/NSS timeout      | `journalctl` shows `pam_` delays; `getent` slow                                 |
| 📜 Shell startup files  | `.bashrc`/`.profile` blocking on network or prompting                           |
| 🛡️ SELinux/AppArmor     | AVC denials at session setup ([§25](#25-selinux))                               |
| 💾 Storage latency      | High `iowait` in `vmstat 1`                                                     |
| 📺 `motd`/`update-motd` | A slow `/etc/update-motd.d/` script — test with `run-parts /etc/update-motd.d/` |

```bash
# Isolate shell startup files without locking the user out
sudo -u user bash --noprofile --norc -c 'echo ok'   # works? → startup files are the culprit
sudo -u user bash -x -lc 'true' 2>&1 | tail -40      # trace where it stalls
```

⚠️ `pam_systemd`/`systemd-logind` problems produce exactly this symptom. Check
`systemctl status systemd-logind` and `loginctl list-sessions`.

### 22. Sessions freeze or disconnect

```bash
# Current effective keepalive settings
ssh -G host | grep -iE 'serveralive|tcpkeepalive'
sudo sshd -T | grep -iE 'clientalive|tcpkeepalive'

# Live TCP state — look for retransmits and rto growth
ss -ti '( dport = :22 or sport = :22 )'
```

Client-side keepalive:

```text
Host *
    ServerAliveInterval 60
    ServerAliveCountMax 3      # ⏱️ declares the link dead after ~3 min
    TCPKeepAlive yes
```

Server-side:

```text
ClientAliveInterval 300
ClientAliveCountMax 2
```

🧠 The two do different jobs:

| Setting                        | Layer           | Purpose                                                |
| ------------------------------ | --------------- | ------------------------------------------------------ |
| `ServerAliveInterval` (client) | 🔐 SSH protocol | Keeps NAT/firewall state alive; detects a dead server  |
| `ClientAliveInterval` (server) | 🔐 SSH protocol | Reaps abandoned sessions; frees resources              |
| `TCPKeepAlive`                 | 🔌 TCP          | Coarse (hours by default); spoofable; not a substitute |

⚠️ These are **security-relevant, not just comfort settings**.
`ClientAliveInterval` is how you make idle sessions expire;
`ServerAliveInterval` is how a client notices it is talking to nothing.

Distinguish network failure from SSH-layer failure:

```bash
sudo tcpdump -ni any 'host CLIENT_IP and tcp port 22' -w /tmp/ssh.pcap
# then: tshark -r /tmp/ssh.pcap -q -z io,stat,10
```

| Capture shows                | Conclusion                                                                     |
| ---------------------------- | ------------------------------------------------------------------------------ |
| 🔁 Retransmissions, no ACKs  | 🌐 Network loss / path failure                                                 |
| ❌ RST from a middlebox      | 🧱 Firewall idle timeout or IPS reset                                          |
| ✅ Clean FIN from the server | 🔐 SSH-layer decision — check `ClientAlive*`, `LoginGraceTime`, session limits |
| 🔇 Silence both ways         | 💤 NAT state expiry — increase keepalive frequency                             |

🚨 **Keepalives detect dead paths and defeat idle timeouts. They do not fix
packet loss.** If `mtr` shows 20 % loss, no SSH setting will help — and `mosh`
or a tmux/screen session is the right operational answer for unreliable links.

```bash
# Ride out brief outages instead of dying
ssh -o ServerAliveInterval=15 -o ServerAliveCountMax=20 user@host   # tolerate ~5 min
```

## Part XII — Logging and auditing

### 23. Find the SSH logs

```bash
# systemd journal — unit name differs by distribution
sudo journalctl -u ssh   --since today --no-pager     # Debian/Ubuntu
sudo journalctl -u sshd  --since today --no-pager     # RHEL-family
sudo journalctl -u ssh -u sshd -f                     # follow both, distro-agnostic

# OpenSSH ≥ 9.8 splits into helper processes — catch them all
sudo journalctl -t sshd -t sshd-session -t sshd-auth --since today --no-pager

# Traditional files, where present
sudo tail -f /var/log/auth.log      # Ubuntu (rsyslog still shipped) / Debian only if rsyslog installed
sudo tail -f /var/log/secure        # RHEL-family
sudo grep sshd /var/log/messages    # 🦎 SLES 12/15 (auth goes to messages, not secure/auth.log)
# Debian 12+ installs NO rsyslog by default — journal-only: journalctl -u ssh
# SLES 16 is likewise journal-centric: journalctl -u sshd — rsyslog may not be installed at all
```

🔍 Useful searches:

```bash
# Successful logins with fingerprints (requires LogLevel VERBOSE)
sudo journalctl -u ssh -u sshd --since "7 days ago" | grep -E 'Accepted (publickey|password|keyboard-interactive)'

# Failures, grouped by source address — the shape of an attack
sudo journalctl -u ssh -u sshd --since "24 hours ago" \
  | grep -oP 'Failed \S+ for (invalid user )?\S+ from \K[0-9a-f.:]+' \
  | sort | uniq -c | sort -rn | head -20

# Accounts being probed
sudo journalctl -u ssh -u sshd --since "24 hours ago" \
  | grep -oP 'Invalid user \K\S+' | sort | uniq -c | sort -rn | head -20

# Everything SSH-shaped across all units
sudo journalctl --since today | grep -Ei 'sshd|authentication|failed password|publickey|invalid user|break-in'
```

📡 **Correlate** SSH events with firewall logs, DNS query logs, identity-provider
(LDAP/AD/IdP) logs, and endpoint telemetry. A single log source rarely tells the
whole story.

#### Log lines worth knowing by sight

| Line                                                                             | Meaning                                                            |
| -------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| `Accepted publickey for u from IP port N ssh2: ED25519 SHA256:…`                 | ✅ Successful key login; fingerprint identifies **which** key      |
| `Accepted publickey for u … ID alice@2026-08-23 (serial 42) CA ED25519 SHA256:…` | ✅ Certificate login — key ID and serial are your audit trail      |
| `Failed publickey for u from IP`                                                 | ❌ Key offered and rejected                                        |
| `Invalid user admin from IP`                                                     | 🌐 Commodity scanning (or a typo)                                  |
| `Connection closed by authenticating user u IP [preauth]`                        | Client gave up during authentication — often a `MaxAuthTries` walk |
| `Disconnected from invalid user … [preauth]`                                     | Scanner                                                            |
| `error: kex_exchange_identification: Connection closed by remote host`           | ⚠️ Rate limiting, scanner, or a middlebox                          |
| `error: maximum authentication attempts exceeded`                                | 🔁 `MaxAuthTries`                                                  |
| `drop connection #N` / `beginning of a random early drop`                        | ⏱️ `MaxStartups` engaged ([§28](#28-ssh-server-saturation))        |
| `Authentication refused: bad ownership or modes`                                 | 🔏 `StrictModes`                                                   |
| `Timeout before authentication`                                                  | ⏱️ `LoginGraceTime` expired                                        |
| `fatal: Timeout before authentication for IP`                                    | Same, at the fatal level                                           |

### 24. Temporary verbose logging

```text
LogLevel VERBOSE
```

`VERBOSE` logs the **fingerprint of every key used** — worth enabling
permanently for audit purposes, at modest log volume.

| Level               | Use                                              |
| ------------------- | ------------------------------------------------ |
| `INFO`              | Distribution default                             |
| ✅ `VERBOSE`        | **Recommended baseline** — logs key fingerprints |
| `DEBUG`             | 🔧 Troubleshooting only, short windows           |
| `DEBUG2` / `DEBUG3` | 🔧 Deep protocol debugging                       |

🚨 **`DEBUG` levels can log sensitive material and are explicitly not recommended
for production.** They also generate very high volume. Set a reminder to revert.

```bash
# Self-reverting debug window
sudo cp -a /etc/ssh/sshd_config.d/99-debug.conf /tmp/ 2>/dev/null
echo 'LogLevel DEBUG3' | sudo tee /etc/ssh/sshd_config.d/99-debug.conf
sudo sshd -t && sudo systemctl reload ssh 2>/dev/null || sudo systemctl reload sshd
sudo systemd-run --on-active=15min --unit=ssh-debug-off \
  /bin/sh -c 'rm -f /etc/ssh/sshd_config.d/99-debug.conf; systemctl reload ssh 2>/dev/null || systemctl reload sshd'
```

#### The best debugging technique: a second `sshd` in the foreground

This is safer and far more informative than raising the log level on the
production daemon — **and it cannot lock you out**, because the running daemon
is untouched.

```bash
# Run a throwaway daemon on port 2222, in the foreground, maximally verbose
sudo /usr/sbin/sshd -d -d -d -e -p 2222

# From the client, in another terminal
ssh -vvv -p 2222 user@server
```

| Flag       | Effect                                                                           |
| ---------- | -------------------------------------------------------------------------------- |
| `-d`       | Debug mode; foreground; **one connection then exit** (repeat for more verbosity) |
| `-D`       | Foreground but keep serving                                                      |
| `-e`       | Log to stderr instead of syslog                                                  |
| `-p 2222`  | Alternate port — production `sshd` untouched                                     |
| `-f /path` | Test an alternative config file safely                                           |

```bash
# Validate a candidate config without ever applying it
sudo sshd -t -f /tmp/candidate_sshd_config
sudo /usr/sbin/sshd -d -e -p 2222 -f /tmp/candidate_sshd_config
```

🧱 Remember to open port 2222 in the firewall for the duration, and to close it
again.

⚠️ SELinux may deny `sshd` on a non-standard port — either use
`semanage port -a -t ssh_port_t -p tcp 2222` or test with
`sudo semanage`-labelled ports rather than disabling SELinux.

## Part XIII — SELinux and AppArmor

### 25. SELinux

*(RHEL, AlmaLinux, Rocky, Fedora, Oracle Linux — and 🦎 **SLES 16**, where
SELinux is enforcing by default; optional on SLES 15 SP4+)*

```bash
getenforce                                   # Enforcing / Permissive / Disabled
sudo ausearch -m AVC,USER_AVC -ts recent     # recent denials
sudo ausearch -m AVC -ts recent -i           # human-readable
sudo journalctl -t setroubleshoot --since "10 minutes ago"

# Are the contexts right?
ls -lZ ~/.ssh
ls -lZ /etc/ssh
sudo ls -ldZ /home/*/.ssh
```

Expected contexts: `ssh_home_t` for `~/.ssh`, `sshd_key_t` for host keys,
`etc_t`/`sshd_config_t` for configuration.

```bash
# Most SSH SELinux problems are a relabel, not a policy change
sudo restorecon -Rv /etc/ssh
sudo restorecon -Rv /home/user/.ssh

# Common booleans
getsebool -a | grep -i ssh
sudo setsebool -P ssh_chroot_rw_homedirs on     # if using ChrootDirectory with home dirs
```

🚨 **Do not disable SELinux as a troubleshooting shortcut.** ✅ Instead:

```bash
# 1⃣ Temporarily set permissive for just the sshd domain, not the whole system
sudo semanage permissive -a sshd_t
#    …reproduce, collect denials, then:
sudo semanage permissive -d sshd_t

# 2⃣ Turn collected denials into a scoped policy module — review before installing
sudo ausearch -m AVC -ts recent | audit2allow -M my-sshd-fix
cat my-sshd-fix.te            # ⚠️ READ THIS — audit2allow will happily grant too much
sudo semodule -i my-sshd-fix.pp
```

⚠️ `audit2allow` output is a *suggestion*. If it proposes broad permissions, the
real problem is usually a wrong file context — fix that instead.

🦎 **SLES 16 note:** admins coming from SLES 12/15 are used to AppArmor and often
overlook that SLES 16 enforces SELinux out of the box. The same rules apply as
on RHEL — `restorecon` for contexts,
`semanage port -a -t ssh_port_t -p tcp 2222` for non-standard ports — and the
same prohibition on `setenforce 0` as a "fix".

#### 25.1 SELinux booleans that affect SSH

```bash
getsebool -a | grep -iE 'ssh|nfs_home|samba_home'
```

| Boolean                  | Default | Effect when `on`                                                                                                               |
| ------------------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `ssh_sysadm_login`       | off     | 👑 Allows confined admin users (`sysadm_u`/`staff_u` mapped) to log in via SSH directly into `sysadm_r`                        |
| `ssh_chroot_rw_homedirs` | off     | 📁 Lets chrooted SFTP users write in home directories ([§27](#27-sftp-only-design))                                            |
| `ssh_keysign`            | off     | 🏷️ Enables `ssh-keysign` for host-based authentication                                                                         |
| `use_nfs_home_dirs`      | off     | 🗄️ **Read `authorized_keys` from NFS-mounted homes** — the classic "keys work for local users but not directory users" mystery |
| `use_samba_home_dirs`    | off     | Same, for CIFS-mounted homes                                                                                                   |
| `nis_enabled`            | off     | Legacy NIS lookups during login                                                                                                |

```bash
# The NFS-home failure signature: StrictModes and permissions are fine, yet:
sudo ausearch -m AVC -ts recent | grep -E 'sshd.*nfs'
# Fix (persistent):
sudo setsebool -P use_nfs_home_dirs on
```

⚠️ Set booleans with `-P` (persistent) or they revert at reboot — a fix that
"mysteriously stopped working" after a maintenance window is often a
non-persistent boolean.

#### 25.2 SELinux user confinement over SSH

🧠 By default every Linux account maps to the unconfined `unconfined_u` SELinux
user — SELinux then does almost nothing for interactive SSH sessions.
**Confinement** maps accounts to restricted SELinux users so that even a
hijacked session is boxed in.

| SELinux user   | Intended for                                | Can it…?                                                                  |
| -------------- | ------------------------------------------- | ------------------------------------------------------------------------- |
| `unconfined_u` | Default                                     | Everything the DAC layer allows                                           |
| `staff_u`      | 🧑‍💼 Admins who escalate via `sudo`/`newrole` | No direct admin actions; can transition to `sysadm_r`                     |
| `user_u`       | 👤 Ordinary users                           | ❌ No `su`/`sudo`, no system administration                               |
| `guest_u`      | 🔒 Minimal accounts                         | ❌ No X11, **no network-facing execution**, no scripts in home by default |
| `sysadm_u`     | 👑 Direct admin login                       | Full admin — SSH login only if `ssh_sysadm_login` is on                   |

```bash
# Current mappings
sudo semanage login -l

# Confine a user (log out/in to take effect)
# NEVER run this against the account you are logged in as, and not against
#    your only admin account: user_u cannot sudo — self-confinement = lockout.
#    Canary account on a canary host first (see the warning below).
sudo semanage login -a -s user_u alice
# An admin who must sudo to escalate
sudo semanage login -a -s staff_u bob
# Change the default for ALL unmapped accounts — test on a canary host first
sudo semanage login -m -S targeted -s user_u -r s0 __default__

# Verify from inside a fresh SSH session
ssh alice@server 'id -Z'          # → user_u:user_r:user_t:s0

# Roll back
sudo semanage login -d alice
```

🚨 **Order of operations matters:** confine a test account first, verify
`sudo`/workflows still function for admins (`staff_u` + `sudo` needs matching
sudoers *and* SELinux role transitions), and never change `__default__` on a
host where your own break-glass account isn't explicitly mapped. A wrong mapping
is an SSH lockout with extra steps — recovery is via console +
`semanage login -d` ([§40](#40-emergency-lockout-recovery)).

✅ Combined with key-only auth this is real defence-in-depth: `user_u` cannot
escalate even with a stolen password, and `guest_u` cannot so much as run a
downloaded binary from its home directory.

### 26. AppArmor

(Debian, Ubuntu — and 🦎 SLES 12/15, where AppArmor is the default MAC framework;
on SLES 16 it is available but SELinux took its place)

```bash
sudo aa-status
sudo journalctl --since "10 minutes ago" | grep -i 'apparmor.*DENIED'
sudo dmesg | grep -i apparmor | tail -20
```

```bash
# Put one profile into complain mode instead of disabling the framework
sudo aa-complain /usr/sbin/sshd 2>/dev/null
#   …reproduce, collect, then re-enforce:
sudo aa-enforce /usr/sbin/sshd 2>/dev/null
```

✅ Fix the profile rather than disabling the security framework. Note that `sshd`
itself is unconfined on most Debian/Ubuntu installs — AppArmor denials usually
come from something SSH *launches* (a chrooted SFTP tool, a `ForceCommand`
script).

#### 26.1 Confining what SSH runs with AppArmor

🧠 The high-value AppArmor move is not confining `sshd` itself (risky: a
too-tight profile on the daemon is a lockout, and distributions deliberately
ship it unconfined). It is confining the **things SSH executes on behalf of
semi-trusted accounts** — forced commands, SFTP helpers, automation wrappers.

Example: lock down the `rsync` wrapper from
[§42](#42-authorized_keys-options-reference) so that even if the forced command
is subverted, it can only read the one tree it exists to serve:

```text
# /etc/apparmor.d/usr.local.bin.rsync-wrapper
abi <abi/3.0>,
include <tunables/global>

/usr/local/bin/rsync-wrapper {
  include <abstractions/base>

  /usr/local/bin/rsync-wrapper r,
  /usr/bin/rsync Px -> rsync-restricted,
  /usr/bin/bash rix,

  # deny everything else by omission — AppArmor profiles are default-deny
}

profile rsync-restricted {
  include <abstractions/base>
  /usr/bin/rsync mr,

  # 📁 The ONLY data this account may serve
  /srv/backup/ r,
  /srv/backup/** r,

  # 🚨 Explicit audit-denials for the crown jewels
  audit deny /home/** rwklx,
  audit deny /etc/ssh/** rwklx,
  audit deny /root/** rwklx,
}
```

```bash
# Develop in complain mode, then enforce
sudo apparmor_parser -a /etc/apparmor.d/usr.local.bin.rsync-wrapper
sudo aa-complain /usr/local/bin/rsync-wrapper
# …exercise the real workflow (run the actual rsync job), then:
sudo journalctl | grep -i 'apparmor.*ALLOWED'     # what would have been blocked?
sudo aa-logprof                                    # interactively fold findings into the profile
sudo aa-enforce /usr/local/bin/rsync-wrapper

# Prove the negative — the wrapper must NOT be able to read outside its tree
sudo aa-exec -p rsync-restricted -- cat /etc/shadow 2>&1 | head -1   # expect: Permission denied
```

✅ `aa-genprof /path/to/wrapper` automates the record-and-suggest loop for new
profiles. The same pattern fits any `command=`-pinned key or `ForceCommand`
script: DAC (`restrict`, chroot) says *what the account is*, AppArmor says *what
its process may touch* — two independent layers that must both fail before data
leaks.

⚠️ If you do choose to confine `sshd` itself (some hardening baselines require
it), build the profile in **complain mode on a canary host**, include
child-profile transitions for the user shell (`Ux` for login shells, or sessions
break instantly), and keep a console open — the failure mode of an over-tight
`sshd` profile is every login dying at session setup
([§21](#21-authentication-succeeds-but-shell-hangs)).

## Part XIV — SFTP and restricted accounts

### 27. SFTP-only design

```text
Subsystem sftp internal-sftp

Match Group sftpusers
    ForceCommand internal-sftp -l INFO -u 0027
    ChrootDirectory /srv/sftp/%u
    DisableForwarding yes
    PermitTTY no
    X11Forwarding no
    AllowTcpForwarding no
    PasswordAuthentication no
```

⚠️ `internal-sftp` (in-process) is required for `ChrootDirectory` to work
without copying libraries into the chroot. Do **not** point `Subsystem sftp` at
`/usr/lib/openssh/sftp-server` if you are chrooting.

#### Chroot ownership rules — the part everyone gets wrong

> 🚨 `ChrootDirectory` and **every parent component of it** must be owned by
> **root** and be writable by **no one else**.

```text
/srv                    root:root  0755   ← root-owned
/srv/sftp               root:root  0755   ← root-owned
/srv/sftp/alice         root:root  0755   ← root-owned  ⚠️ the user CANNOT write here
/srv/sftp/alice/upload  alice:alice 0755  ← writable target lives INSIDE
```

```bash
# Correct setup
sudo mkdir -p /srv/sftp/alice/upload
sudo chown root:root /srv /srv/sftp /srv/sftp/alice
sudo chmod 755       /srv /srv/sftp /srv/sftp/alice
sudo chown alice:alice /srv/sftp/alice/upload
sudo chmod 755         /srv/sftp/alice/upload

# Verify the whole path in one shot
namei -l /srv/sftp/alice/upload
```

🧪 **Test both the intended and the prohibited behaviour:**

```bash
sftp alice@server                   # ✅ should work
ssh  alice@server                   # ❌ should be refused / immediately closed
ssh  alice@server 'id'              # ❌ should not execute
scp  file alice@server:/upload/     # depends: modern scp uses the SFTP protocol
ssh -N -L 8080:127.0.0.1:80 alice@server   # ❌ should be administratively prohibited
```

⚠️ `scp` in OpenSSH ≥ 9.0 uses the **SFTP protocol** by default, so `scp` now
works against `internal-sftp`-only accounts where it previously did not. Use
`scp -O` to force the legacy protocol if you need the old behaviour for testing.

🚨 **`ForceCommand internal-sftp` alone does not remove every other SSH
channel.** Without `DisableForwarding yes`, the account remains a usable TCP
tunnel endpoint — a very common finding in security assessments.

```bash
# Audit: which accounts have a shell but should not?
awk -F: '$7 !~ /(nologin|false)$/ {print $1" → "$7}' /etc/passwd
getent group sftpusers
```

## Part XV — Capacity and performance

### 28. SSH server saturation

```bash
uptime
vmstat 1 5
mpstat -P ALL 1 3        2>/dev/null
free -h
ss -s
ps -eo pid,user,%cpu,%mem,etimes,cmd --sort=-%cpu | head -15

# How many sshd processes, and how many are stuck pre-auth?
pgrep -c sshd
ps -eo pid,etimes,cmd | grep -E 'sshd.*\[(priv|net|preauth)\]' | head -20
```

🔍 Relevant limits:

```bash
sudo sshd -T | grep -iE 'maxstartups|logingracetime|maxauthtries|maxsessions|perssourcemaxstartups|persourcepenalt'
```

| Directive                  | Default     | Effect                                                                                           |
| -------------------------- | ----------- | ------------------------------------------------------------------------------------------------ |
| `MaxStartups`              | `10:30:100` | Concurrent **unauthenticated** connections: start dropping at 10, 30 % probability, hard cap 100 |
| `LoginGraceTime`           | `120`       | ⏱️ Seconds allowed to authenticate — lower is better                                             |
| `MaxAuthTries`             | `6`         | Attempts per connection                                                                          |
| `MaxSessions`              | `10`        | Multiplexed sessions per connection                                                              |
| 🆕 `PerSourceMaxStartups`  | `none`      | Unauthenticated connections **per source address**                                               |
| 🆕 `PerSourceNetBlockSize` | `32:128`    | Prefix length used to group sources                                                              |

🧠 **`MaxStartups` is a denial-of-service control, not a performance tuning
knob.** Raising it under attack makes things worse — it lets more
unauthenticated work through. Instead, lower `LoginGraceTime`, set
`PerSourceMaxStartups`, and filter at the network edge
([§41](#41-brute-force-defence-and-rate-limiting)).

```text
# Better than raising MaxStartups
LoginGraceTime 30
MaxStartups 10:30:60
PerSourceMaxStartups 3
PerSourceNetBlockSize 24:64
```

⏱️ Authentication cost is often **not** SSH's: it can depend on LDAP, Kerberos,
DNS, MFA backends, PAM modules and cryptographic operations.

```bash
# Where is the time actually going?
time getent passwd someuser        # NSS/LDAP latency
time getent hosts client-ip        # reverse DNS latency → consider UseDNS no
sudo strace -f -c -p "$(pgrep -of sshd)" -e trace=network,file 2>&1 | head -30
```

#### Client-side performance: connection multiplexing

The biggest single client-side win for repetitive SSH (Ansible, Git, scripts) —
subsequent connections skip TCP, KEX and authentication entirely.

```text
Host *
    ControlMaster auto
    ControlPath ~/.ssh/cm-%r@%h:%p
    ControlPersist 10m
```

```bash
mkdir -p ~/.ssh/cm && chmod 700 ~/.ssh/cm

# Measure the difference
time ssh host true      # first: full handshake
time ssh host true      # second: reuses the master — typically 10–50× faster

# Manage the master connection
ssh -O check host
ssh -O exit host
```

⚠️ Trade-offs: the socket path must be short (some systems cap Unix socket paths
at ~104 characters — use `%C`, a hash, if needed); a hung master hangs
everything behind it (`ssh -O exit`); and the socket grants anyone who can read
it access to the session — keep the directory `0700`.

```text
    ControlPath ~/.ssh/cm/%C      # ✅ hashed, short, collision-free
```

## Part XVI — Cryptography

### 29. Inspect capabilities

```bash
# What does THIS build support?
ssh -Q kex
ssh -Q cipher
ssh -Q mac
ssh -Q key
ssh -Q HostKeyAlgorithms
ssh -Q PubkeyAcceptedAlgorithms
ssh -Q sig                  # signature algorithms
ssh -Q help                 # 🆕 list every queryable category
```

```bash
# What is the server actually configured to offer?
sudo sshd -T | grep -iE '^(ciphers|macs|kexalgorithms|hostkeyalgorithms|pubkeyacceptedalgorithms|hostbasedacceptedalgorithms|casignaturealgorithms)'

# What does the client intend to offer?
ssh -G host | grep -iE '^(ciphers|macs|kexalgorithms|hostkeyalgorithms|pubkeyacceptedalgorithms)'
```

✅ **Prefer maintained distribution defaults** unless you have a documented
interoperability or compliance requirement. Modern OpenSSH defaults are good;
hand-rolled algorithm lists copied from blog posts age badly and are a common
source of self-inflicted outages.

⚠️ RHEL-family systems — and 🦎 **SLES 16** — apply **system-wide crypto
policies** that override `sshd_config` in ways that surprise people:

```bash
update-crypto-policies --show          # DEFAULT / LEGACY / FUTURE / FIPS
ls -l /etc/crypto-policies/back-ends/opensshserver.config
# Scoped override (preferred over editing sshd_config):
sudo update-crypto-policies --set DEFAULT:SHA1        # example only — understand before applying
```

🎩 **RHEL-family specifics:** `update-crypto-policies` exists on EL8, EL9 and
EL10; **EL10's DEFAULT policy enables ML-KEM post-quantum KEX for SSH**. Also
note the mid-life rebase: RHEL 9 carried OpenSSH 8.7p1 until 9.7, then **jumped
to 9.9 in RHEL 9.8** — a routine `dnf update` can therefore bring the
`ssh-rsa`/`scp` behaviour changes of [§39](#39-patch-and-cve-hygiene).
Alma/Rocky/Oracle inherit all of this 1:1.

🌀 **Debian/Ubuntu specifics:** there is **no system-wide crypto policy** — each
service is configured on its own, so `sshd_config`/drop-ins are the whole story.
Debian 13 (OpenSSH 10.0p2) and Ubuntu 26.04 (10.2p1) ship post-quantum KEX as
default; Ubuntu 26.04 additionally **removed legacy GSS-API KEX algorithms**,
which can surface as a KEX mismatch against old Kerberos-integrated peers.

🦎 **SUSE specifics:**

- **SLES 16** uses `update-crypto-policies` much like RHEL, and its default
  policy **enables post-quantum KEX for SSH out of the box**
  (`mlkem768x25519-sha256`, `sntrup761x25519-sha512`). FIPS 140-3 mode disables
  SHA-1 entirely.
- **SLES 15** SP6/SP7 manage SSH crypto through vendor drop-ins under
  `/usr/etc/ssh/*_config.d/` rather than a system policy — override in
  `/etc/ssh/sshd_config.d/`, never in `/usr/etc/`
  ([§9.1](#91-drop-in-precedence-the-first-value-wins)). A `crypto-policies`
  package exists from SP4 but is not the primary mechanism.
- **SLES 12** (OpenSSH 7.2) has none of this — and is itself the "legacy peer"
  case below: modern clients need `+ssh-rsa`-style exceptions to reach an
  unhardened SLES 12 box, and it cannot negotiate any PQ or `sk` algorithm.

#### Diagnosing an algorithm mismatch

```bash
ssh -vvv legacy-host 2>&1 | grep -iE 'no matching|peer server offers|peer client offers|kex:|host key algorithms'
```

Typical errors and their meaning:

| Error                                   | Missing on one side                                                       |
| --------------------------------------- | ------------------------------------------------------------------------- |
| `no matching key exchange method found` | 🔐 KEX algorithm                                                          |
| `no matching host key type found`       | 🏷️ Host key algorithm (very common: `ssh-rsa` disabled since OpenSSH 8.8) |
| `no matching cipher found`              | 🔒 Cipher                                                                 |
| `no matching MAC found`                 | 🧾 MAC                                                                    |
| `Unable to negotiate … offer: …`        | The error text **lists what the peer offers** — read it                   |

✅ Create the **narrowest possible** per-host exception rather than weakening
global policy:

```text
# ~/.ssh/config — scoped to ONE legacy device
Host old-switch.mgmt.example.com
    HostKeyAlgorithms +ssh-rsa
    PubkeyAcceptedAlgorithms +ssh-rsa
    KexAlgorithms +diffie-hellman-group14-sha1
    Ciphers +aes128-cbc
    # ⚠️ Documented exception: vendor firmware X, EOL 2027-06, ticket OPS-1234
```

🧠 The `+` prefix **appends** to the default list; `-` removes; `^` moves to the
front; a bare list **replaces** entirely. Using a bare list is how people
accidentally disable everything modern.

#### Post-quantum key exchange

Modern OpenSSH offers hybrid post-quantum KEX to resist "harvest now, decrypt
later" attacks:

| Algorithm                | Introduced                      | Notes                                                  |
| ------------------------ | ------------------------------- | ------------------------------------------------------ |
| `sntrup761x25519-sha512` | OpenSSH 8.5 (default from 9.0)  | NTRU Prime + X25519 hybrid                             |
| `mlkem768x25519-sha256`  | OpenSSH 9.9 (default from 10.0) | ML-KEM (FIPS 203) + X25519 hybrid — ✅ current default |

🧠 Both are **hybrids**: they combine a post-quantum KEM with classical X25519,
so the session is no weaker than X25519 even if the PQ component is later
broken.

```bash
# Is PQ KEX available here?
ssh -Q kex | grep -E 'sntrup|mlkem'

# Which KEX did this connection actually negotiate?
ssh -vvv host 2>&1 | grep -E '^debug1: kex: algorithm'

# Require a PQ-hybrid KEX for a sensitive host (fails closed if unsupported)
ssh -o KexAlgorithms=mlkem768x25519-sha256,sntrup761x25519-sha512 host
```

🆕 **OpenSSH 10.1+ warns** when a connection negotiates a key exchange
**without** post-quantum protection. The client option `WarnWeakCrypto` (default
`yes`) controls it, and is expected to gate further weak-crypto warnings in
future releases.

✅ Treat the warning as a prompt to upgrade the peer — not as something to
silence.

```bash
# Does this build have the warning option?
ssh -G host | grep -i warnweakcrypto
```

#### External verification

```bash
# ssh-audit: comprehensive third-party assessment of a server's crypto posture
pipx install ssh-audit 2>/dev/null || pip install --user ssh-audit
ssh-audit server.example.com
ssh-audit -P "Hardened OpenSSH Server v9.7 (version 1)" server.example.com   # policy check
ssh-audit -T server.example.com:22        # client-side audit mode
```

⚠️ `ssh-audit` recommendations are generic. Apply them only after checking that
every client in your estate still negotiates successfully — verify with a real
connection, not a report.

```bash
# Confirm what a real session negotiated
ssh -vvv host 2>&1 | grep -E 'kex: (algorithm|host key|server->client|client->server)'
```

## Part XVII — Client configuration

### 30. `ssh -G`

`ssh -G` is to the client what `sshd -T` is to the server: the **effective**,
post-include, post-`Match` configuration.

```bash
ssh -G host.example.com
ssh -G host.example.com | grep -iE 'hostname|user|port|identityfile|identitiesonly|proxyjump|proxycommand|forwardagent|stricthostkeychecking|controlmaster|serveralive'
```

🧠 Client precedence, highest first:

1. 🥇 Command-line options (`-o`, `-p`, `-i`, …)
2. 🥈 `~/.ssh/config`
3. 🥉 `/etc/ssh/ssh_config`

…and **within** those files, **the first obtained value wins**. Therefore:

```text
# CORRECT: specific hosts first, wildcards LAST
Host prod-web
    HostName 10.0.0.11
    User deploy

Host *.example.com
    User alice

Host *
    ServerAliveInterval 60
    HashKnownHosts yes
```

❌ A `Host *` block at the **top** of `~/.ssh/config` silently overrides
everything below it — a classic self-inflicted mystery.

🆕 **The client supports `Include` too** (since OpenSSH 7.3) — and it is another
way an alias "mysteriously doesn't apply":

```text
# ~/.ssh/config
Include config.d/*          # relative paths resolve inside ~/.ssh/
Include ~/work/ssh-config
```

Because the first obtained value wins, an included file that is listed
**before** your `Host` block claims every option it sets. Corporate-managed
includes dropped into `~/.ssh/config.d/` or `/etc/ssh/ssh_config.d/`
(Debian/Ubuntu and SLES 15+/16 enable the system-level include by default) are
the client-side twin of the server's drop-in surprise in
[§9.1](#91-drop-in-precedence-the-first-value-wins). `Include` may also appear
*inside* a `Match`/`Host` block, making it conditional.

```bash
# Which files are actually being read?
ssh -vvv host 2>&1 | grep -iE 'Reading configuration|include'
ssh -G host | head -30          # 🧪 …and what the merged result is
```

```bash
# Which file set a given option? Bisect by ignoring config entirely.
ssh -G host | grep -i user
ssh -F /dev/null -G host | grep -i user     # compiled-in default
```

⚠️ `Match` in `ssh_config` supports `exec`, which runs a command on **every**
connection:

```text
Match host *.internal exec "test -n \"$VPN_UP\""
    ProxyJump bastion.example.com
```

Powerful, but it runs constantly — keep the command fast and side-effect free.

### 31. Bastions and `ProxyJump`

```text
Host bastion
    HostName bastion.example.com
    User jump
    IdentityFile ~/.ssh/id_ed25519_bastion
    ForwardAgent no                # ✅ explicit

Host internal-*
    User admin
    ProxyJump bastion
    IdentityFile ~/.ssh/id_ed25519_prod

Host internal-db
    HostName 10.0.0.20
```

```bash
ssh internal-db                                      # via the bastion, transparently
ssh -J bastion.example.com admin@10.0.0.20           # ad-hoc, no config needed
ssh -J user1@host1:2222,user2@host2 admin@final-host # multi-hop chain
ssh -vvv internal-db 2>&1 | grep -iE 'proxy|jump|Executing'
```

🧠 **`ProxyJump` vs `ProxyCommand` vs agent forwarding:**

| Method                             | Where your key is used                 | Bastion sees            | Verdict                                     |
| ---------------------------------- | -------------------------------------- | ----------------------- | ------------------------------------------- |
| 🥇 `ProxyJump`                     | Locally, for **both** hops             | Encrypted bytes only    | ✅ Preferred                                |
| 🥈 `ProxyCommand` with `nc`/`-W`   | Locally                                | Encrypted bytes only    | ✅ Equivalent; needed for exotic transports |
| ❌ `ssh bastion` then `ssh target` | On the **bastion**                     | Your plaintext session  | Avoid                                       |
| ⚠️ `ForwardAgent yes`              | Locally, but usable **by** the bastion | Can authenticate as you | Last resort ([§16](#16-agent-forwarding))   |

```text
# ProxyCommand equivalents (use when you need something ProxyJump cannot express)
Host internal-db
    ProxyCommand ssh -W %h:%p bastion
    # or, through an HTTP proxy:
    # ProxyCommand nc -X connect -x proxy.example.com:3128 %h %p
    # or, via AWS SSM with no inbound port at all:
    # ProxyCommand sh -c "aws ssm start-session --target %h --document-name AWS-StartSSHSession --parameters portNumber=%p"
```

✅ On the bastion itself, restrict what it may be used for:

```text
# /etc/ssh/sshd_config on the bastion
Match Group jumpusers
    AllowTcpForwarding yes
    PermitOpen 10.0.0.11:22 10.0.0.12:22 10.0.0.20:22   # 🎯 explicit hosts only
    ForceCommand /usr/sbin/nologin   # no shell on the bastion itself

🚨 `PermitOpen` takes **`host:port` pairs only — never CIDR.** `PermitOpen
10.0.0.0/24:22` is not a silent mismatch, it is a parse fatal: `sshd -t` exits
**255** with `PermitOpen missing host` and refuses the whole file, so the next
`systemctl reload` takes the bastion down for every user. List the hosts, or use
`PermitOpen *:22` plus an egress firewall. Always:
`sudo sshd -t && sudo systemctl reload ssh 2>/dev/null || sudo systemctl reload sshd`
    PermitTTY no
    AllowAgentForwarding no
    X11Forwarding no
```

🧠 That combination gives you a jump host that **cannot be used as a shell** and
**cannot tunnel to arbitrary destinations** — the bastion becomes a router for
SSH, not a foothold.

## Part XVIII — Incident response

### 32. Suspected compromised SSH credentials

⏱️ **Order matters.** Do not start by deleting things — you will destroy the
evidence that tells you how far the compromise reached.

```text
1️⃣ Preserve access   → 2️⃣ Scope   → 3️⃣ Contain   → 4️⃣ Evict   → 5️⃣ Recover   → 6️⃣ Learn
```

1. 🚪 **Establish an alternate trusted access path** *before* revoking anything
   (console, cloud serial console, out-of-band management).
2. 🔍 **Identify where the credential is authorized** — every host, every
   `authorized_keys`, every CI system, every Git forge.
3. 🚨 **Revoke / remove** the compromised credential (KRL entry, key removal,
   cert revocation, account lock).
4. 📜 **Inspect authentication logs** across the estate, not just the host you
   noticed.
5. 👤 **Check for unexpected accounts, keys and persistence.**
6. 🔄 **Rotate dependent credentials** if the host itself may be compromised —
   anything that host could read is suspect.
7. 🧊 **Preserve evidence** (disk/memory images, log copies with hashes) when
   formal incident response is required.

#### Find authorized keys everywhere

```bash
# Standard locations
sudo find /home /root /srv /opt -type f -path '*/.ssh/authorized_keys*' -print 2>/dev/null

# Non-standard locations — check what the config actually points at
sudo sshd -T | grep -iE 'authorizedkeysfile|authorizedprincipalsfile|authorizedkeyscommand'

# Every key on the box, with fingerprint and comment
sudo find / -name 'authorized_keys*' -not -path '/proc/*' 2>/dev/null | while read -r f; do
  echo "── $f ($(stat -c '%U:%G %a' "$f"))"
  ssh-keygen -lf "$f" 2>/dev/null
done
```

#### Inspect logins and sessions

```bash
last -aiF | head -40          # login history with IPs, full timestamps
lastb -aiF | head -40         # failed logins (needs /var/log/btmp)
lastlog                       # last login per account
who -a                        # sessions right now
loginctl list-sessions        # systemd's view

# Every successful SSH auth in the last 30 days, with source and key fingerprint
sudo journalctl -u ssh -u sshd --since "30 days ago" | grep -E 'Accepted' 
```

#### Basic persistence triage

```bash
ps auxf                                          # process tree — look for odd parents
systemctl list-unit-files --state=enabled
systemctl list-timers --all
crontab -l; sudo crontab -l
sudo ls -la /etc/cron.* /var/spool/cron/crontabs/ 2>/dev/null
sudo find /etc/systemd /usr/lib/systemd /home/*/.config/systemd -newer /etc/hostname -type f 2>/dev/null

# Accounts that should not have logins
awk -F: '($3>=1000 || $3==0) && $7 !~ /(nologin|false)$/ {print}' /etc/passwd
awk -F: '$3==0 {print "🚩 UID 0: "$1}' /etc/passwd       # should be root only
sudo grep -nE '^[^:]+::' /etc/shadow                     # 🚩 empty password fields

# SSH-specific persistence
sudo grep -RniE 'command=|AuthorizedKeysCommand|ForceCommand' /etc/ssh/ /root/.ssh /home/*/.ssh 2>/dev/null
sudo ls -la /etc/ssh/                                     # unexpected keys or config files?
sudo find /etc/ssh -newer /etc/ssh/moduli -ls 2>/dev/null # recently modified SSH config

# Recently modified authorized_keys anywhere
sudo find /home /root -name authorized_keys -mtime -30 -ls 2>/dev/null
```

#### Contain quickly, reversibly

```bash
# Lock one account without deleting anything
sudo usermod -L alice && sudo usermod --expiredate 1 alice

# Kill that user's live sessions
sudo pkill -KILL -u alice

# Neutralise a key without losing the evidence
sudo cp -a /home/alice/.ssh/authorized_keys /root/evidence-alice-authkeys-$(date +%s)
sudo sed -i 's|^|# REVOKED-INCIDENT-1234 |' /home/alice/.ssh/authorized_keys

# The scalable answer: revoke by fingerprint, estate-wide (see §43)
```

📝 **This is triage, not a complete forensic investigation.** If the compromise
is material, engage formal incident response before you continue changing the
system — every command you run alters state and timestamps.

## Part XIX — Verification

### 33. Minimum verification checklist

```bash
# Server side
sudo sshd -t                                     # syntax OK
sudo sshd -T | sort > /tmp/sshd-effective.txt    # effective config, saved
sudo systemctl is-active ssh 2>/dev/null || sudo systemctl is-active sshd
ss -lntp | grep ':22'
```

```bash
# From a SEPARATE client, in a SEPARATE terminal
ssh -o BatchMode=yes user@server true
echo "exit=$?"        # 0 = success; non-zero = investigate before closing anything
```

🧪 Then test the **real workflow**, not just "can I log in":

```bash
ssh user@server                                  # interactive shell
ssh user@server 'id; hostname; uptime'           # non-interactive command
sftp user@server <<< 'ls'                        # SFTP
scp /etc/hostname user@server:/tmp/              # file transfer
git ls-remote ssh://git@server/repo.git          # Git over SSH, if relevant
ansible -i inventory server -m ping              # automation path, if relevant
```

🔀 And test forwarding **in both directions of the policy**:

```bash
# If forwarding IS intended, prove it works
ssh -o ExitOnForwardFailure=yes -L 15432:10.0.0.5:5432 -N -f user@server && echo "✅ local forward OK"

# If forwarding is PROHIBITED, prove it is rejected
ssh -o ExitOnForwardFailure=yes -L 9999:127.0.0.1:80 -N user@server \
  && echo "🚨 forwarding was ALLOWED — policy failure" \
  || echo "✅ correctly refused"
```

📊 And confirm it is all **observable**:

```bash
sudo journalctl -u ssh -u sshd --since "5 minutes ago" | tail -20   # your test should appear
```

## Part XX — Automated health checks

### 34. Lightweight health check

```bash
#!/usr/bin/env bash
# ssh-healthcheck.sh — verify SSH reachability and authentication
set -euo pipefail

HOST="${1:?host required}"
USER="${2:?user required}"
PORT="${3:-22}"

ssh \
  -o BatchMode=yes \
  -o ConnectTimeout=10 \
  -o ConnectionAttempts=1 \
  -o StrictHostKeyChecking=yes \
  -o PasswordAuthentication=no \
  -p "${PORT}" \
  "${USER}@${HOST}" \
  'printf "ssh-ok host=%s user=%s uptime=%s\n" "$(hostname)" "$(id -un)" "$(cut -d. -f1 /proc/uptime)"'
```

✅ Use a **dedicated, minimally privileged monitoring account** with a restricted
key:

```text
# ~monitor/.ssh/authorized_keys on each host
restrict,from="10.20.0.10",command="/usr/local/bin/ssh-health-report" ssh-ed25519 AAAAC3... monitoring@nagios
```

🚨 **Do not monitor production SSH by repeatedly trying passwords.** That is
indistinguishable from an attack and will trip your own defences.

#### A richer check — configuration drift detection

```bash
#!/usr/bin/env bash
# ssh-drift.sh — alert when the effective sshd config changes unexpectedly
set -euo pipefail

BASELINE="/var/lib/ssh-baseline/sshd-effective.txt"
CURRENT="$(mktemp)"
trap 'rm -f "$CURRENT"' EXIT

sshd -T | sort > "$CURRENT"

if [[ ! -f "$BASELINE" ]]; then
  install -D -m 0600 "$CURRENT" "$BASELINE"
  echo "ℹ️  baseline created at $BASELINE"
  exit 0
fi

if diff -q "$BASELINE" "$CURRENT" >/dev/null; then
  echo "✅ sshd configuration matches baseline"
else
  echo "⚠️  sshd configuration DRIFT detected:"
  diff -u "$BASELINE" "$CURRENT" || true
  exit 1
fi
```

✅ Run it from cron/systemd-timer and alert on non-zero exit. Drift detection
catches the config change nobody documented — which is most of them.

```bash
# Also worth monitoring
ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub    # host key changed unexpectedly?
find /home /root -name authorized_keys -mmin -60    # new keys in the last hour?
```

## Part XXI — Troubleshooting matrix

### 35. Symptom → evidence → next action

| Symptom                               | Evidence to collect                 | Next action                                                                                                         |
| ------------------------------------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| 🌐 DNS failure                        | `getent hosts` fails                | Fix DNS/NSS; try the literal IP                                                                                     |
| ⏳ Timeout                            | No TCP handshake in `tcpdump`       | Trace route / firewall / cloud SG ([§18](#18-connection-timeout))                                                   |
| ❌ Refused                            | RST returned, or no listener        | Check `sshd`, bind address, firewall REJECT ([§17](#17-connection-refused))                                         |
| 🤝 `kex_exchange_identification`      | Connection closed pre-banner        | Rate limiting, `MaxStartups`, middlebox ([§41](#41-brute-force-defence-and-rate-limiting))                          |
| 🔐 Algorithm mismatch                 | `Unable to negotiate…` lists offers | Narrow per-host exception ([§29](#29-inspect-capabilities))                                                         |
| 🏷️ Host key changed                   | `known_hosts` mismatch              | **Verify identity independently** before changing anything ([§8](#8-host-key-verification))                         |
| 🔑 Public key rejected                | `Permission denied (publickey)`     | Check offered key, permissions, authorization ([§6](#6-permission-denied-publickey--decision-tree))                 |
| 🔁 `Too many authentication failures` | Client offers many keys             | `IdentitiesOnly=yes -i <key>`                                                                                       |
| 🔢 Password rejected                  | PAM/auth logs                       | Check account state, PAM, password policy, faillock                                                                 |
| 🕐 MFA hangs                          | Verbose client + PAM logs           | Check MFA backend reachability and **clock skew**                                                                   |
| 🚪 Shell hangs after auth             | Auth succeeded, no prompt           | NSS/home/PAM/shell/SELinux ([§21](#21-authentication-succeeds-but-shell-hangs))                                     |
| 📁 SFTP fails                         | Subsystem error                     | Check `Subsystem`, `ForceCommand`, chroot ownership ([§27](#27-sftp-only-design))                                   |
| 🔀 Forwarding fails                   | `administratively prohibited`       | Check forwarding policy ([§13](#13-forwarding-controls))                                                            |
| 💤 Idle connection drops              | Keepalive/network evidence          | Middleboxes + `ServerAliveInterval` ([§22](#22-sessions-freeze-or-disconnect))                                      |
| 🧩 Hangs after a few KB               | Handshake OK then stall             | 🧩 MTU/PMTU black hole ([§18](#18-connection-timeout))                                                              |
| 6️⃣ Only IPv6 fails                    | `ssh -6` fails                      | Fix IPv6 route/firewall/listener ([§19](#19-ipv4-versus-ipv6))                                                      |
| 💻 Only one client fails              | Client debug differs                | Compare `ssh -G`, versions, algorithms ([§30](#30-ssh--g))                                                          |
| 👤 Only one user fails                | `sshd -T -C` differs                | Check `Match`/account/key policy ([§10](#10-match-blocks))                                                          |
| 🌍 Only from one network              | Works elsewhere                     | `Match Address`, `from=`, firewall, cloud SG                                                                        |
| 🎲 Intermittent failures              | Sometimes works                     | Load balancer with mismatched host keys; DNS round-robin; `MaxStartups`                                             |
| ⚙️ Config edit had no effect          | File says X, `sshd -T` says Y       | Drop-in precedence; 🦎 SLES: vendor config in `/usr/etc/ssh/` ([§9.1](#91-drop-in-precedence-the-first-value-wins)) |
| 🔌 `Port` change ignored              | `ss` shows old port                 | Socket activation ([§9.2](#92-socket-activation-when-port-is-ignored))                                              |

## Part XXII — Anti-patterns

### 36. What not to do

#### Randomly change algorithms

Do not paste a cipher list from a blog because SSH reported an algorithm
mismatch. 🔍 Identify what each side actually supports first (`ssh -Q`,
`ssh -vvv`, `sshd -T`), then make the **narrowest** possible exception
([§29](#29-inspect-capabilities)).

#### Disable security controls to make the problem disappear

```bash
setenforce 0                    # 🚨 hides the denial, keeps the misconfiguration
PasswordAuthentication yes      # 🚨 reopens the estate to credential stuffing
PermitRootLogin yes             # 🚨 removes accountability and adds risk
StrictModes no                  # 🚨 papers over a permissions bug
StrictHostKeyChecking no        # 🚨 silently accepts CHANGED host keys
chmod -R 777 ~/.ssh             # 🚨 guarantees SSH will refuse the key anyway
```

✅ Find the **exact** denial and make the **smallest** required change.

#### Delete `known_hosts` globally

```bash
rm ~/.ssh/known_hosts           # 🚨 destroys every trust decision you have made
```

```bash
ssh-keygen -F host              # ✅ inspect the specific entry
ssh-keygen -R host              # ✅ remove only that entry — after verifying
```

#### Restart SSH without testing

```bash
sudo systemctl restart sshd     # 🚨 immediately after editing = coin flip
```

```bash
sudo sshd -t                    # ✅ 1. syntax
sudo sshd -T                    # ✅ 2. effective config
# 3. keep the existing session open
# 4. open an independent test session
sudo systemctl reload ssh       # ✅ 5. reload, not restart
# 6. verify, then close the old session
```

#### Disable forwarding globally to constrain one account

Use a targeted `Match User` / `Match Group` policy instead — otherwise you break
the bastion, the database tunnel and the CI runner while fixing one SFTP account
([§10](#10-match-blocks)).

#### Copy private keys to servers "so deploys work"

Use `ProxyJump`, a repository-scoped deploy key, or short-lived certificates
([§15](#15-ssh-certificates)).

#### Use one shared key for a whole team

You lose attribution, and revocation means rotating everyone. ✅ One key per
person per device — or certificates with per-person key IDs.

#### Rely on `fail2ban` as the primary control

Rate limiting reduces noise. ✅ **Keys, allow-lists and network filtering** are
the control; rate limiting is a supplement
([§41](#41-brute-force-defence-and-rate-limiting)).

#### Change the port and call it hardening

Obscurity reduces log volume, not risk ([§12](#12-high-value-controls)).

#### Leave `LogLevel DEBUG3` on after troubleshooting

High volume, potentially sensitive, and it will fill the disk on a busy host
([§24](#24-temporary-verbose-logging)).

#### Test with `-o StrictHostKeyChecking=no` and leave it in the script

CI scripts routinely carry this forever. ✅ Use `accept-new` for genuinely
ephemeral hosts, or pin the host key properly.

## Part XXIII — Production change procedure

### 37. Safe SSH configuration rollout

#### Phase 1 — Baseline

```bash
sudo sshd -T | sort > /tmp/sshd.before
sudo sshd -t
sudo cp -a /etc/ssh/sshd_config /root/sshd_config.known-good
ss -lntp | grep ':22' > /tmp/listeners.before
```

📝 Record: current configuration, listener, firewall state, and your
**out-of-band access path** ([§40](#40-emergency-lockout-recovery)).

#### Phase 2 — Change

✅ Make **one logical change**. Put it in a dedicated drop-in file so it is
trivially removable:

```bash
sudo tee /etc/ssh/sshd_config.d/90-change-OPS1234.conf >/dev/null <<'EOF'
# OPS-1234 — disable password authentication (2026-08-23, alice)
PasswordAuthentication no
KbdInteractiveAuthentication no
EOF
```

#### Phase 3 — Validate

```bash
sudo sshd -t
sudo sshd -T | sort > /tmp/sshd.after
diff -u /tmp/sshd.before /tmp/sshd.after || true

# Also validate the specific connections you care about
sudo sshd -T -C user=deploy,addr=10.10.0.5  | sort > /tmp/sshd.after.deploy
sudo sshd -T -C user=alice,addr=203.0.113.10 | sort > /tmp/sshd.after.alice
```

⚠️ The `diff` should contain **exactly** what you intended and nothing else.
Unexpected lines mean a drop-in or `Match` interaction you have not understood —
stop and investigate.

#### Phase 4 — Apply (with a safety net)

```bash
# Arm the rollback FIRST
sudo systemd-run --on-active=10min --unit=ssh-rollback \
  /bin/sh -c 'rm -f /etc/ssh/sshd_config.d/90-change-OPS1234.conf; systemctl reload ssh 2>/dev/null || systemctl reload sshd'

sudo systemctl reload ssh 2>/dev/null || sudo systemctl reload sshd
```

#### Phase 5 — Independent verification

🚨 **From another terminal, on another machine — never by reusing the session you
already have:**

```bash
ssh -vvv user@server
```

Verify, in order: 🏷️ host identity · 🔑 authentication · 🚪 authorization ·\
🐚 shell/SFTP · 🔀 required forwarding works · ❌ prohibited forwarding is refused
· 📊 logging shows it.

```bash
ssh -o BatchMode=yes user@server 'id' && echo "✅ verified"
```

#### Phase 6 — Disarm the rollback

```bash
sudo systemctl stop ssh-rollback.timer 2>/dev/null
sudo systemctl reset-failed ssh-rollback 2>/dev/null
```

#### Phase 7 — Monitor

```bash
sudo journalctl -u ssh -u sshd --since "5 minutes ago" --no-pager
sudo journalctl -u ssh -u sshd -f | grep -iE 'fail|refus|error|denied'
```

⏱️ Watch long enough to catch the workloads that connect on a schedule — the
backup job at 02:00 is exactly what breaks after a forwarding change.

#### Phase 8 — Document and close

Record: what changed, why, the diff, who verified it, and how to roll back. Then
— and only then — close the old administrative session.

🌍 **For fleets:** roll out in rings — one canary host → one non-critical group\
→ the rest — with verification between each. Never change the bastion and the
hosts behind it in the same window.

## Part XXIV — Resilience and recovery

### 38. Break-glass and out-of-band access design

🧠 Every SSH hardening decision is safe only in proportion to the recovery path
behind it. Design that path **first**, and **test it before you need it**.

| Path                               | Applies to                                                           | Test it by                                            |
| ---------------------------------- | -------------------------------------------------------------------- | ----------------------------------------------------- |
| 🖥️ Physical/IPMI/iDRAC/iLO console | Bare metal                                                           | Logging in via console once per quarter               |
| ☁️ Cloud serial console            | AWS EC2 Serial Console, Azure Serial Console, GCP interactive serial | Enabling it *before* you need it, and connecting once |
| 🧰 Cloud agent                     | AWS SSM Session Manager, Azure Bastion/Run Command, GCP OS Login     | Running a command through it                          |
| 🚪 Second `sshd`                   | A second instance on an alternate port with an independent config    | Connecting to it                                      |
| 🛟 Rescue/recovery mode            | Provider rescue image, single-user mode                              | A scheduled drill                                     |
| 🤖 Config management               | Ansible/Salt/Puppet reaching in over a *different* transport         | An out-of-band run                                    |

#### A second, independent `sshd` — the cheapest insurance there is

```bash
# 1⃣ A minimal, deliberately conservative rescue configuration
sudo tee /etc/ssh/sshd_config.rescue >/dev/null <<'EOF'
Port 2222
PermitRootLogin prohibit-password
PubkeyAuthentication yes
PasswordAuthentication no
AuthorizedKeysFile /etc/ssh/rescue_authorized_keys
AllowUsers rescueadmin
LogLevel VERBOSE
PidFile /run/sshd-rescue.pid
HostKey /etc/ssh/ssh_host_ed25519_key
EOF

# NOTE: `sshd -t` does NOT resolve `AllowUsers` or read `AuthorizedKeysFile`.
# It passes on this file even when neither exists — so create them FIRST,
# or the rescue daemon starts cleanly and refuses every login.
sudo useradd --create-home --shell /bin/bash rescueadmin 2>/dev/null || true
sudo install -m 0644 -o root -g root /dev/null /etc/ssh/rescue_authorized_keys
sudo tee -a /etc/ssh/rescue_authorized_keys >/dev/null <<'KEY'
ssh-ed25519 AAAA...your-break-glass-public-key... rescue@ops
KEY

sudo sshd -t -f /etc/ssh/sshd_config.rescue     # syntax only — see the note above
getent passwd rescueadmin >/dev/null && echo "✅ rescueadmin exists" || echo "🚨 missing"
test -s /etc/ssh/rescue_authorized_keys && echo "✅ rescue key present" || echo "🚨 empty"

# 2⃣ A unit for it
sudo tee /etc/systemd/system/sshd-rescue.service >/dev/null <<'EOF'
[Unit]
Description=Rescue SSH daemon (port 2222)
After=network.target
[Service]
ExecStart=/usr/sbin/sshd -D -f /etc/ssh/sshd_config.rescue
ExecReload=/bin/kill -HUP $MAINPID
Restart=on-failure
[Install]
WantedBy=multi-user.target
EOF

sudo systemctl daemon-reload
sudo systemctl enable --now sshd-rescue
ss -lntp | grep ':2222'                          # 🧪 verify
```

🧱 Restrict it at the firewall to the management network only:

```bash
sudo firewall-cmd --permanent --add-rich-rule='rule family=ipv4 source address=10.10.0.0/24 port port=2222 protocol=tcp accept'
sudo firewall-cmd --reload
# or ufw:
sudo ufw allow from 10.10.0.0/24 to any port 2222 proto tcp
```

⚠️ A rescue daemon is a **second attack surface**. Keep it key-only,
source-restricted, logged, and included in your patching and audit scope. On
SELinux systems, label the port (`semanage port -a -t ssh_port_t -p tcp 2222`).

### 39. Patch and CVE hygiene

```bash
# What version am I running, and is the running binary the installed one?
ssh -V
sshd -V 2>&1 | head -1
dpkg -l openssh-server 2>/dev/null | tail -1
rpm -q openssh-server   2>/dev/null
zypper info openssh-server 2>/dev/null | grep -E 'Version|Status'   # 🦎 SLES 15 SP3+/16
zypper info openssh        2>/dev/null | grep -E 'Version|Status'   # 🦎 SLES 12 (combined package)

# Is the RUNNING daemon still using a deleted (pre-upgrade) binary?
sudo lsof -p "$(pgrep -of sshd)" 2>/dev/null | grep -i deleted
sudo needs-restarting -s 2>/dev/null    # RHEL-family
sudo checkrestart       2>/dev/null     # Debian (debian-goodies)
sudo zypper ps -s       2>/dev/null     # 🦎 SLES — processes using deleted files after update
```

⚠️ **Upgrading the package does not restart the daemon on every distribution.**
A host can report a patched version while still running the vulnerable process.
Check for `(deleted)` mappings after every OpenSSH update, and reload/restart
deliberately with a verified access path.

🧠 Upstream version facts worth carrying in your head (verify against your own
build with `ssh -V`; what each distribution actually **ships** is in the matrix
at [§2.1](#21-distribution-matrix) — e.g. Debian 12 = 9.2p1, Debian 13 = 10.0p2,
Ubuntu 24.04 = 9.6p1, Ubuntu 26.04 = 10.2p1, EL9 = 8.7p1 rebased to 9.9p1 in
9.8, EL10 = 9.9p1, SLES 15 SP7 = 9.6p1, SLES 16 = 10.0p2 — and remember
enterprise distros **backport security fixes without changing the version
number**, so `ssh -V` alone does not prove exposure to a CVE):

| Version                         | Change that breaks or fixes things                                                                                                                                                                                                                                                                                                                                                                                             |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 7.0                             | `ssh-dss` (DSA) disabled by default                                                                                                                                                                                                                                                                                                                                                                                            |
| 8.2                             | FIDO/U2F `*-sk` key types added                                                                                                                                                                                                                                                                                                                                                                                                |
| 8.8                             | ⚠️ `ssh-rsa` (SHA-1) **disabled by default** — the cause of countless "it stopped working after the upgrade" tickets                                                                                                                                                                                                                                                                                                           |
| 9.0                             | `sntrup761x25519` hybrid PQ KEX by default; `scp` uses the SFTP protocol                                                                                                                                                                                                                                                                                                                                                       |
| 8.5                             | `PerSourceMaxStartups` / `PerSourceNetBlockSize` added                                                                                                                                                                                                                                                                                                                                                                         |
| 9.8 (2024-07)                   | 🆕 Daemon split into listener `sshd` + per-session `sshd-session`; `PerSourcePenalties` added; fix for CVE-2024-6387 (the race condition Qualys nicknamed "regreSSHion", affecting 8.5p1–9.7p1)                                                                                                                                                                                                                                |
| 9.9 (2024-09)                   | `mlkem768x25519-sha256` ML-KEM hybrid KEX added; pre-auth compression removed; DSA disabled at compile time by default                                                                                                                                                                                                                                                                                                         |
| 10.0 (2025-04)                  | DSA support **removed entirely**; `mlkem768x25519-sha256` becomes the default KEX; authentication split into `sshd-auth`; finite-field DH KEX no longer supported by `sshd` by default                                                                                                                                                                                                                                         |
| 10.1 (2025-10)                  | ⚠️ Warns when a connection negotiates **without** post-quantum key agreement; new `WarnWeakCrypto` client option (default on)                                                                                                                                                                                                                                                                                                  |
| 10.3 / 10.4 (2026-04 / 2026-07) | Incremental releases on the current ~quarterly cadence                                                                                                                                                                                                                                                                                                                                                                         |
| 10.5 (2026-08-11)               | Fixes an agent-locking bypass on forwarded agents, a client use-after-free during multiplexing, and `restrict` not applying to tunnel forwarding; adds `ssh -Z` to print the keys that will be tried for public-key authentication, in order — a long-missing debugging aid for [§5](#5-public-key-authentication)'s "which key is offered?" question *(all entries in this table verified against openssh.org release notes)* |

```bash
# Did the ssh-rsa change break a peer? This is the tell:
ssh -vvv legacy-host 2>&1 | grep -i 'no matching host key type'
```

🌀🟧🎩 **Debian/Ubuntu/RHEL lifecycle reality check (Aug 2026):** Debian 12 **left
regular security support in July 2026** — bookworm hosts are now on Debian LTS
(to mid-2028); the move to Debian 13 brings OpenSSH 9.2 → 10.0 in one step, so
plan for the ≥8.8 algorithm breakpoints. Ubuntu 22.04 standard support ends
**April 2027** (ESM to 2032); 24.04 runs to 2029 and 26.04 LTS (GA April 2026)
to 2031. RHEL maintenance support ends May 2029 (EL8), May 2032 (EL9) and May
2035 (EL10) — and EL9's OpenSSH rebase in 9.8 means "we're on RHEL 9, nothing
changed" is no longer a safe assumption.

🦎 **SLES lifecycle reality check (Aug 2026):** SLES 12 SP5 (OpenSSH 7.2p2) left
general support in October 2024 and runs on **LTSS until October 2027** (with
paid "LTSS Extended Security" beyond that) — treat every remaining SLES 12 box
as a legacy peer needing a documented compatibility exception and a migration
date. SLES 15 SP7 is in general support to 2031; SLES 16.0 (OpenSSH 10.0p2) has
been GA since November 2025. When a SLES host is upgraded 15 → 16, expect three
simultaneous behaviour changes: SELinux enforcing, crypto policy with PQ
defaults, and the `/usr/etc` config split — verify with `sshd -T` after, not
before.

✅ Subscribe to `openssh-unix-announce` and your distribution's security
advisories. Track OpenSSH separately from the OS — it is the one service whose
compromise costs you everything else.

### 40. Emergency lockout recovery

> 🚨 **You are here because SSH no longer lets you in.** Work top-down; stop at
> the first path that works.

#### Step 1 — Get a shell by any other means

- Cloud serial console / IPMI / iDRAC / iLO / hypervisor console
- AWS SSM Session Manager: `aws ssm start-session --target i-0123…`
- The rescue `sshd` on the alternate port
  ([§38](#38-break-glass-and-out-of-band-access-design))
- Provider rescue image with the root filesystem mounted
- Config-management agent running a corrective task

#### Step 2 — Diagnose from the console

```bash
sudo sshd -t                                   # config broken?
sudo systemctl status ssh sshd --no-pager -l   # daemon failed to start?
sudo journalctl -u ssh -u sshd -b --no-pager | tail -60
ss -lntp | grep ':22'                          # listening at all?
sudo nft list ruleset | head -60               # firewall shut the door?
```

#### Step 3 — Restore

```bash
# A recent drop-in broke it — remove the newest one
ls -lt /etc/ssh/sshd_config.d/
sudo mv /etc/ssh/sshd_config.d/90-change-OPS1234.conf /root/
sudo sshd -t && sudo systemctl restart ssh 2>/dev/null || sudo systemctl restart sshd

# Restore the whole config from backup
sudo cp -a /root/sshd_config.known-good /etc/ssh/sshd_config
sudo sshd -t && sudo systemctl restart ssh 2>/dev/null || sudo systemctl restart sshd

# Run a minimal known-good daemon on an alternate port RIGHT NOW
printf 'Port 2222\nPermitRootLogin prohibit-password\nPubkeyAuthentication yes\nPasswordAuthentication no\n' \
  | sudo tee /etc/ssh/sshd_config.emergency
sudo sshd -t -f /etc/ssh/sshd_config.emergency && sudo /usr/sbin/sshd -f /etc/ssh/sshd_config.emergency
```

#### Cause-specific fixes

| Cause                                      | Symptom from the console                       | Fix                                                                                                                                                                                                                                     |
| ------------------------------------------ | ---------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ⚙️ Syntax error                            | `sshd -t` reports a line number                | Fix or remove that line                                                                                                                                                                                                                 |
| 🧱 Firewall                                | `sshd` listening, no packets arrive            | `firewall-cmd --add-service=ssh --permanent && firewall-cmd --reload` / `ufw allow ssh` / 🦎 SLES 12: add `ssh` to `FW_SERVICES_EXT_TCP` in `/etc/sysconfig/SuSEfirewall2`, then `SuSEfirewall2`                                        |
| 🔑 Removed your own key                    | `Permission denied (publickey)`                | Re-add via console: `mkdir -p ~/.ssh && echo 'ssh-ed25519 …' >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys`                                                                                                             |
| 🚪 `AllowUsers`/`AllowGroups` excludes you | Log: `not listed in AllowUsers`                | Add your account or your group                                                                                                                                                                                                          |
| 🔏 Permissions                             | Log: `bad ownership or modes`                  | `chmod 700 ~/.ssh; chmod 600 ~/.ssh/authorized_keys; chmod 750 ~`                                                                                                                                                                       |
| 🔐 `AuthenticationMethods` too strict      | Auth loop, never completes                     | Relax temporarily, fix MFA, re-tighten                                                                                                                                                                                                  |
| 🔒 Account locked                          | Log: `account is locked`                       | `usermod -U alice; chage -E -1 alice`                                                                                                                                                                                                   |
| 🌐 Wrong bind address                      | `ss` shows `127.0.0.1:22`                      | Fix/remove `ListenAddress`                                                                                                                                                                                                              |
| 🔌 Port ignored                            | `ss` shows the old port                        | Socket activation ([§9.2](#92-socket-activation-when-port-is-ignored))                                                                                                                                                                  |
| 🛡️ SELinux                                 | AVC denials in `ausearch`                      | `restorecon -Rv /etc/ssh /home/*/.ssh`                                                                                                                                                                                                  |
| ❌ fail2ban banned you                     | `Connection refused/timeout` from your IP only | `fail2ban-client set sshd unbanip YOUR_IP`                                                                                                                                                                                              |
| 🆕 Source penalty                          | Repeated refusals after failed attempts        | Wait it out, or connect from another address; check `PerSourcePenalties`                                                                                                                                                                |
| 🏷️ Host keys missing/deleted               | `sshd` won't start: `no hostkeys available`    | `ssh-keygen -A` — regenerates **all missing** default host-key types into `/etc/ssh/` (empty passphrase, default bits), skipping any that exist; then `sshd -t` and warn users the fingerprint changed ([§8](#8-host-key-verification)) |
| 💾 Full disk                               | Auth fails oddly; logs stop                    | `df -h; journalctl --vacuum-size=200M`                                                                                                                                                                                                  |
| ⏰ Clock skew                              | Certificates/MFA rejected                      | `timedatectl set-ntp true; chronyc makestep`                                                                                                                                                                                            |

#### Offline repair (rescue image, filesystem mounted)

```bash
sudo mount /dev/sda2 /mnt
sudo vi /mnt/etc/ssh/sshd_config
sudo mkdir -p /mnt/root/.ssh
echo 'ssh-ed25519 AAAAC3... recovery@ops' | sudo tee -a /mnt/root/.ssh/authorized_keys
sudo chmod 700 /mnt/root/.ssh && sudo chmod 600 /mnt/root/.ssh/authorized_keys
sudo chroot /mnt /usr/sbin/sshd -t          # ✅ validate before rebooting
```

📝 Afterwards, write down which recovery path worked and how long it took. That
number is the real measure of your operational resilience.

### 41. Brute-force defence and rate limiting

🧠 **Layer the defences.** Any single one of these is bypassable; together they
make commodity attacks irrelevant.

```text
🧱 Network filter  →  ⏱️ SSH rate limits  →  🔑 Key-only auth  →  📊 Detection
   (best ROI)          (built-in)            (the real control)   (fail2ban, SIEM)
```

#### Layer 1 — Do not expose it

The most effective control is not to accept connections from the whole Internet.

```bash
# firewalld: SSH only from the management network
sudo firewall-cmd --permanent --new-zone=mgmt 2>/dev/null
sudo firewall-cmd --permanent --zone=mgmt --add-source=10.10.0.0/24
sudo firewall-cmd --permanent --zone=mgmt --add-service=ssh
sudo firewall-cmd --permanent --zone=public --remove-service=ssh
sudo firewall-cmd --reload

# ufw
sudo ufw delete allow ssh 2>/dev/null
sudo ufw allow from 10.10.0.0/24 to any port 22 proto tcp

# SLES 12 (SuSEfirewall2): allow SSH only from the management network
# In /etc/sysconfig/SuSEfirewall2:
#   remove "ssh" from FW_SERVICES_EXT_TCP (the open-to-all entry), then set:
#   FW_SERVICES_ACCEPT_EXT="10.10.0.0/24,tcp,22"
sudo SuSEfirewall2        # re-apply
```

✅ Even better: no public SSH at all — reach hosts through a VPN, a bastion,
WireGuard, Tailscale/Netbird, or a cloud agent such as AWS SSM.

#### Layer 2 — OpenSSH's own rate limiting

```text
# Shrink the pre-auth window
LoginGraceTime 30
MaxAuthTries 3
MaxStartups 10:30:60

# Per-source limits (OpenSSH ≥ 8.5)
PerSourceMaxStartups 3
PerSourceNetBlockSize 24:64

# Source penalties (OpenSSH ≥ 9.8) — the daemon bans misbehaving sources itself
PerSourcePenalties yes
PerSourcePenaltyExemptList 10.10.0.0/24
```

```bash
# Is this build capable?
sudo sshd -T | grep -i persource
```

🧠 `PerSourcePenalties` accumulates penalties for failed authentications, crashes
and protocol errors, and refuses that source for an increasing period. It
replaces much of what `fail2ban` was invented for — with no extra daemon, no log
parsing and no race conditions.

#### Layer 3 — Kernel-level rate limiting

```bash
# nftables: max 4 new SSH connections per source per minute
sudo nft add table inet ssh_guard
sudo nft add chain inet ssh_guard input '{ type filter hook input priority -10; policy accept; }'
sudo nft add set   inet ssh_guard ssh_meter '{ type ipv4_addr; flags dynamic; }'
sudo nft add rule  inet ssh_guard input tcp dport 22 ct state new \
  add @ssh_meter '{ ip saddr limit rate over 4/minute burst 4 packets }' drop

# iptables equivalent
sudo iptables -I INPUT -p tcp --dport 22 -m conntrack --ctstate NEW \
  -m recent --set --name SSH
sudo iptables -I INPUT -p tcp --dport 22 -m conntrack --ctstate NEW \
  -m recent --update --seconds 60 --hitcount 5 --name SSH -j DROP
```

#### Layer 4 — fail2ban (detection and response, not prevention)

```bash
sudo apt install fail2ban -y   ||  sudo dnf install fail2ban -y
# SLES: fail2ban is not in the base repos — enable SUSE Package Hub first (community, unsupported):
#   sudo SUSEConnect -p PackageHub/15.7/x86_64 && sudo zypper install fail2ban
#   (On SLES ≥ 9.8 OpenSSH, prefer the built-in PerSourcePenalties above instead)
sudo tee /etc/fail2ban/jail.d/sshd.local >/dev/null <<'EOF'
[sshd]
enabled  = true
backend  = systemd
maxretry = 4
findtime = 10m
bantime  = 1h
bantime.increment = true
bantime.factor    = 2
bantime.maxtime   = 1w
ignoreip = 127.0.0.1/8 ::1 10.10.0.0/24
EOF
sudo systemctl enable --now fail2ban

# Operate it
sudo fail2ban-client status sshd
sudo fail2ban-client set sshd unbanip 203.0.113.55     # 🚑 unban yourself
sudo fail2ban-client get sshd banned
```

⚠️ **Add your own management network to `ignoreip` before enabling it**, or you
will eventually ban yourself during troubleshooting. `bantime.increment` is what
makes it actually effective against persistent sources.

#### Measure the effect

```bash
# Attack volume over the last 24 h
sudo journalctl -u ssh -u sshd --since "24 hours ago" | grep -c 'Invalid user'

# Top attacking sources
sudo journalctl -u ssh -u sshd --since "24 hours ago" \
  | grep -oP 'from \K[0-9.]+' | sort | uniq -c | sort -rn | head -10

# Ratio worth watching: successful vs failed authentications
```

🧠 On a key-only server, brute force is **noise, not risk** — an attacker cannot
guess an Ed25519 key. Rate limiting is there to protect log volume, CPU and your
alerting signal-to-noise, not to be the thing standing between you and
compromise.

## Part XXV — Reference

### 42. `authorized_keys` options reference

Options are a **comma-separated list** at the start of the line, before the key
type. No spaces except inside quoted values.

```text
restrict,from="10.0.0.0/8",command="/usr/local/bin/backup",expiry-time="20261231" ssh-ed25519 AAAAC3... backup@nas
```

| Option                                 | Effect                                                                                                                           |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| 🔒 `restrict`                          | **Deny everything**: no port/agent/X11/StreamLocal forwarding, no pty, no user RC. ✅ Start here, then re-enable what is needed. |
| `permit-pty`                           | Re-allow a pty after `restrict`                                                                                                  |
| `permit-port-forwarding`               | Re-allow `-L`/`-R` after `restrict`                                                                                              |
| `permit-agent-forwarding`              | Re-allow `-A` after `restrict`                                                                                                   |
| `permit-X11-forwarding`                | Re-allow X11 after `restrict`                                                                                                    |
| `permit-user-rc`                       | Re-allow `~/.ssh/rc` execution                                                                                                   |
| 🌍 `from="pattern-list"`               | Source restriction; supports CIDR, wildcards and `!` negation                                                                    |
| 🔨 `command="cmd"`                     | Force this command; the client's request lands in `$SSH_ORIGINAL_COMMAND`                                                        |
| ⏱️ `expiry-time="YYYYMMDDHHMM"`        | Key stops working after this time                                                                                                |
| `environment="K=V"`                    | Set an env var — ⚠️ requires `PermitUserEnvironment yes` (avoid)                                                                 |
| `no-port-forwarding` etc.              | Legacy negative forms; `restrict` is clearer                                                                                     |
| `tunnel="n"`                           | Force a specific tun device                                                                                                      |
| 🔐 `verify-required`                   | Require a FIDO PIN/UV for `*-sk` keys                                                                                            |
| `touch-required` / `no-touch-required` | Control the FIDO presence check                                                                                                  |
| `principals="a,b"`                     | For CA lines: which principals this CA may certify                                                                               |
| `cert-authority`                       | Treat the key as a CA that signs user certificates                                                                               |

#### Recipes

```text
# Backup pull, from the backup server only, one command, no interactivity
restrict,from="10.20.0.10",command="/usr/local/bin/rsync-wrapper" ssh-ed25519 AAAAC3... backup

# Git-only deploy key
restrict,command="git-shell -c \"$SSH_ORIGINAL_COMMAND\"" ssh-ed25519 AAAAC3... deploy

# Tunnel-only account: forwarding to ONE destination, no shell
restrict,permit-port-forwarding,command="/bin/false" ssh-ed25519 AAAAC3... tunnel

# Contractor access that expires by itself
restrict,permit-pty,expiry-time="20261231",from="203.0.113.0/24" ssh-ed25519 AAAAC3... contractor
```

🔨 A `command=` wrapper should validate, not trust, what the client asked for:

```bash
#!/usr/bin/env bash
# /usr/local/bin/rsync-wrapper
set -euo pipefail
case "${SSH_ORIGINAL_COMMAND:-}" in
  "rsync --server --sender "*) exec ${SSH_ORIGINAL_COMMAND} ;;
  *) printf '🚨 rejected: %s\n' "${SSH_ORIGINAL_COMMAND:-<none>}" >&2; exit 1 ;;
esac
```

⚠️ `command=` is not a sandbox. If the forced command can spawn a shell (`vi`,
`less`, `find -exec`, `tar --checkpoint-action`, `git` hooks), the restriction
is cosmetic. Pair it with `restrict` and, for real isolation, a chroot or
container.

#### `command=` vs `ForceCommand` — don't confuse them

Both force a command server-side; they live in different places, are set by
different people, and interact:

|                  | `command="…"`                                                                                                            | `ForceCommand …`                                               |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------- |
| 📍 Lives in      | One line of `authorized_keys`                                                                                            | `sshd_config` (usually inside `Match`)                         |
| 🎚️ Scope         | **This one key** — other keys on the same account are unaffected                                                         | Every login the block matches, all keys, all methods           |
| 👤 Set by        | Whoever manages that key line (possibly the user)                                                                        | The administrator only                                         |
| 🥊 If both apply | **`ForceCommand` wins** — the `command=` value is ignored (the original client request stays in `$SSH_ORIGINAL_COMMAND`) | —                                                              |
| ✅ Use for       | Per-credential restriction: backup key, deploy key, tunnel key                                                           | Account/group policy: SFTP-only groups, no-shell bastion users |

⚠️ Practical consequences: on accounts where users write their own
`authorized_keys`, `command=` is a *user-editable* control — policy you must
enforce belongs in `ForceCommand` under a `Match` block. Conversely, testing a
`command=` restriction on an account already under `ForceCommand` tests nothing:
the `Match` block is what ran. And neither disables forwarding on its own — that
is `restrict` / `DisableForwarding` ([§13](#13-forwarding-controls)).

### 43. Key revocation lists (KRL)

🧠 Removing a key from one `authorized_keys` file is not revocation — it is
housekeeping on one host. A **KRL** revokes a credential estate-wide from a
single distributed file.

```bash
# Create a KRL from public keys and/or certificate serials
ssh-keygen -k -f /etc/ssh/revoked_keys.krl \
    compromised1.pub compromised2.pub

# Add to an existing KRL
ssh-keygen -k -u -f /etc/ssh/revoked_keys.krl newly-compromised.pub

# Revoke certificate serials or ranges issued by a CA
ssh-keygen -k -f /etc/ssh/revoked_keys.krl -s user_ca.pub - <<'EOF'
serial: 42
serial: 100-199
id: alice@2026-08-23
EOF

# Inspect and test
ssh-keygen -Q -l -f /etc/ssh/revoked_keys.krl                    # list contents
ssh-keygen -Q -f /etc/ssh/revoked_keys.krl suspect.pub           # is this key revoked?
```

```text
# /etc/ssh/sshd_config
RevokedKeys /etc/ssh/revoked_keys.krl
```

```bash
sudo sshd -t && sudo systemctl reload ssh 2>/dev/null || sudo systemctl reload sshd

# Prove it: a revoked key must now fail
ssh -o IdentitiesOnly=yes -i ./compromised1 user@server true \
  && echo "🚨 REVOCATION FAILED" || echo "✅ revoked key refused"
```

⚠️ `RevokedKeys` pointing at a **missing or unreadable** file causes `sshd` to
refuse **all** public-key authentication — a fail-closed behaviour that is
correct but startling. Always `sshd -t` and verify after distributing a KRL.

✅ Distribute the KRL with your configuration-management tool to every host, and
make "add to KRL" the first step of your credential-revocation runbook.
Certificates + KRL is the only SSH credential model that revokes in minutes
rather than days.

### 44. Environment handling

```bash
sudo sshd -T | grep -iE 'acceptenv|permituserenvironment|setenv'
ssh -G host | grep -iE 'sendenv|setenv'
```

| Directive                  | Side          | Notes                                                                                                                       |
| -------------------------- | ------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `SendEnv`                  | client        | Which local variables to offer                                                                                              |
| `SetEnv`                   | client/server | Set variables explicitly                                                                                                    |
| `AcceptEnv`                | server        | Which offered variables to accept — ⚠️ allow-list narrowly                                                                  |
| 🚨 `PermitUserEnvironment` | server        | Lets `~/.ssh/environment` and `environment=` in `authorized_keys` set variables — **including `LD_PRELOAD`**. Keep it `no`. |

```text
# Typical safe pattern
AcceptEnv LANG LC_* TERM COLORTERM
PermitUserEnvironment no
```

⚠️ A too-broad `AcceptEnv` (e.g. `AcceptEnv *`) lets a client influence the
server-side environment — a privilege-escalation vector when combined with
forced commands or `sudo` policies.

```bash
# What actually made it across?
ssh host 'env | sort' | head -30
```

### 45. Automation, CI and non-interactive SSH

```bash
# The non-interactive contract: never prompt, fail fast, fail loudly
ssh -o BatchMode=yes \
    -o ConnectTimeout=10 \
    -o StrictHostKeyChecking=yes \
    -o UserKnownHostsFile=/etc/ci/known_hosts \
    -o PasswordAuthentication=no \
    -o LogLevel=ERROR \
    deploy@host 'set -euo pipefail; /opt/deploy/run.sh'
```

| Option                                                    | Why                                                          |
| --------------------------------------------------------- | ------------------------------------------------------------ |
| `BatchMode=yes`                                           | 🔇 Never prompt — fail instead of hanging a pipeline forever |
| `ConnectTimeout`                                          | ⏱️ Bounded failure                                           |
| `StrictHostKeyChecking=yes` + pinned `UserKnownHostsFile` | ✅ Real host verification in CI                              |
| `PasswordAuthentication=no`                               | 🔑 Keys only                                                 |
| `ExitOnForwardFailure=yes`                                | 🔀 Fail if a required tunnel does not come up                |

🔑 Pin host keys properly instead of disabling checking:

```bash
# Generate a CI known_hosts from a trusted source, once
ssh-keyscan -t ed25519 host1 host2 host3 > /etc/ci/known_hosts
ssh-keygen -lf /etc/ci/known_hosts        # 🧪 verify fingerprints out-of-band, then commit
```

✅ Better still, use a **host CA** so CI trusts one `@cert-authority` line
forever ([§15](#15-ssh-certificates)).

🕐 In ephemeral CI runners, prefer **short-lived certificates** minted per job
over long-lived deploy keys:

```bash
# The job requests a 10-minute credential from the CA service
ssh-keygen -q -t ed25519 -N '' -f "$TMP/id"
curl -sf --data-binary @"$TMP/id.pub" -H "Authorization: Bearer $CI_TOKEN" \
     https://ca.example.com/sign > "$TMP/id-cert.pub"
ssh -i "$TMP/id" -o CertificateFile="$TMP/id-cert.pub" deploy@host 'deploy.sh'
```

⚠️ Agent forwarding into CI runners is a common and serious mistake: a
compromised build step gains your credentials. Use `ProxyJump` or a scoped
deploy credential instead ([§16](#16-agent-forwarding)).

```bash
# Audit: which CI keys exist, and where can they log in?
ssh-keygen -lf ~/.ssh/ci_deploy.pub
sudo grep -rl "$(awk '{print $2}' ~/.ssh/ci_deploy.pub)" /home/*/.ssh/authorized_keys 2>/dev/null
```

### 46. Estate-wide audit one-liners

```bash
# Every authorized key on this host, with owner, fingerprint and comment
sudo find /home /root -name authorized_keys 2>/dev/null | while read -r f; do
  owner=$(stat -c '%U' "$f")
  ssh-keygen -lf "$f" 2>/dev/null | while read -r line; do
    printf '%-12s %s  %s\n' "$owner" "$line" "$f"
  done
done | sort

# Keys weaker than 3072 bits, or of deprecated types
sudo find /home /root -name authorized_keys -exec ssh-keygen -lf {} \; 2>/dev/null \
  | awk '$1 < 3072 || /\(DSA\)|\(RSA1\)/ {print "⚠️  "$0}'

# Host keys older than two years
for k in /etc/ssh/ssh_host_*_key.pub; do
  printf '%s  %s\n' "$(stat -c '%y' "$k" | cut -d' ' -f1)" "$k"
done

# Accounts that can log in
awk -F: '$7 !~ /(nologin|false|sync|halt|shutdown)$/ && $3>=1000 {print $1" "$7}' /etc/passwd

# Effective policy on the settings that matter most
sudo sshd -T | grep -iE '^(permitrootlogin|passwordauthentication|kbdinteractive|pubkeyauth|allowtcpforwarding|allowagentforwarding|x11forwarding|maxauthtries|logingracetime|loglevel|clientaliveinterval|usepam|strictmodes)'

# Across the estate (with a working inventory and monitoring key)
for h in $(cat hosts.txt); do
  printf '── %s: ' "$h"
  ssh -o BatchMode=yes -o ConnectTimeout=5 "$h" \
    'sshd -T 2>/dev/null | grep -i "^passwordauthentication\|^permitrootlogin" | tr "\n" " "' \
    || echo "❌ unreachable"
  echo
done
```

### 47. Compliance and standards mapping

Where an auditor asks *"which control does this satisfy?"* — this table maps
common SSH settings onto the frameworks that ask for them. ⚠️ Always defer to
the current text of the standard and your own audit scope; these are
orientation, not a substitute for the source.

| Control area                        | Typical SSH implementation                                                        | Commonly referenced in                                                                 |
| ----------------------------------- | --------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| 🔑 Strong authentication            | `PubkeyAuthentication yes`, `PasswordAuthentication no`, MFA                      | ISO/IEC 27001 A.5.17, A.8.5 · NIST SP 800-53 IA-2, IA-5 · BSI SYS.1.1 · CIS Benchmarks |
| 👑 Least privilege / no shared root | `PermitRootLogin no`, `AllowGroups`, `sudo` with attribution                      | ISO 27001 A.8.2 · NIST AC-6 · BSI ORP.4                                                |
| 🔒 Cryptographic strength           | Maintained algorithm defaults, PQ-hybrid KEX, ≥256-bit keys                       | NIST SP 800-131A · BSI TR-02102-4 · ISO 27001 A.8.24                                   |
| 📊 Logging and accountability       | `LogLevel VERBOSE`, central log shipping, key IDs in certs                        | ISO 27001 A.8.15 · NIST AU-2, AU-12 · BSI OPS.1.1.5                                    |
| ⏱️ Session timeout                  | `ClientAliveInterval`, `ClientAliveCountMax`, `LoginGraceTime`                    | ISO 27001 A.8.1 · NIST AC-11/AC-12 · CIS                                               |
| 🚪 Access review and revocation     | CA + KRL, `expiry-time=`, periodic key audit                                      | ISO 27001 A.5.18 · NIST AC-2 · BSI ORP.4.A9                                            |
| 🧱 Network restriction              | `AllowGroups`+`Match Address`, firewall, bastion                                  | ISO 27001 A.8.20-8.22 · NIST SC-7                                                      |
| ♻️ Change control                   | `sshd -T` baseline + drift detection ([§34](#34-lightweight-health-check))        | ISO 27001 A.8.32 · NIST CM-3, CM-6                                                     |
| 🩹 Patch management                 | Tracked OpenSSH version, restart after upgrade ([§39](#39-patch-and-cve-hygiene)) | ISO 27001 A.8.8 · NIST SI-2 · BSI OPS.1.1.3                                            |

✅ **The audit artefact that actually helps you** is a stored `sshd -T` baseline
per host class, plus the drift report showing it has not changed. It answers
"what is the configuration?" and "how do you know?" in one file.

## Part XXVI — Quick reference

### Commands worth memorising

#### Client

```bash
ssh -vvv user@host                      # 🔍 verbose handshake
ssh -4 user@host   /  ssh -6 user@host  # 🌐 force address family
ssh -G host                             # ⚙️ effective client config
ssh -Q kex | ssh -Q cipher | ssh -Q key # 🔐 supported algorithms
ssh -F /dev/null -vvv user@host         # 🧪 ignore all client config
ssh -o IdentitiesOnly=yes -i KEY host   # 🎯 offer exactly one key
ssh -Z user@host                        # 🆕 10.5+: list keys to be tried, in order
ssh -J bastion target                   # 🏰 jump host
ssh -O check host  /  ssh -O exit host  # 🚀 manage a multiplexed master
ssh-keygen -F host                      # 🏷️ look up a known_hosts entry
ssh-keygen -R host                      # 🧹 remove one known_hosts entry
ssh-keygen -lf key.pub                  # 🔑 fingerprint
ssh-keygen -L -f cert.pub               # 🎫 inspect a certificate
ssh-add -l  /  ssh-add -c -t 4h KEY     # 🧳 agent contents / confirmed+expiring
```

#### Server

```bash
sudo sshd -t                            # ✅ syntax check
sudo sshd -T                            # ⚙️ effective config
sudo sshd -T -C user=U,host=H,addr=IP   # 🎛️ per-connection effective config
sudo /usr/sbin/sshd -ddd -e -p 2222     # 🥇 foreground debug daemon
sudo ss -lntp | grep sshd               # 👂 listeners
sudo journalctl -u ssh -u sshd -f       # 📊 follow logs
sudo systemctl reload ssh               # ♻️ apply config (not restart)
ssh-keygen -Q -f krl -l                 # ♻️ inspect a KRL
```

#### Network

```bash
getent hosts host                       # 🌐 resolution
ip route get IP                         # 🛣️ route + source address
ss -tnp  /  ss -ti                      # 🔌 sockets / TCP internals
nc -vz host 22                          # 🔌 port reachability
tracepath IP  /  mtr -T -P 22 IP        # 🧩 path + MTU + loss
sudo tcpdump -ni any 'tcp port 22'      # packet truth
```

#### Security

```bash
namei -l ~/.ssh/authorized_keys         # 🔏 whole-path permissions
ssh-keygen -lf ~/.ssh/authorized_keys   # 🔑 fingerprint every authorized key
sudo sshd -T | grep -iE 'permitrootlogin|passwordauthentication|pubkeyauthentication'
sudo faillock --user U --reset          # 🔒 clear a lockout
sudo fail2ban-client set sshd unbanip IP # 🚑 unban
ssh-audit host                          # 🔬 external crypto assessment
```

### 48. Error-string index

Search this table for the **exact** text your client or server printed.

| Message                                                                  | Layer        | Most likely cause → go to                                                                                                                                                             |
| ------------------------------------------------------------------------ | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ssh: Could not resolve hostname`                                        | 🌐 DNS       | Name/NSS/typo → [§4](#4-client-side-triage)                                                                                                                                           |
| `ssh: connect to host … port 22: Network is unreachable`                 | 🛣️ Routing   | No route / wrong family → [§19](#19-ipv4-versus-ipv6)                                                                                                                                 |
| `ssh: connect to host … port 22: Connection refused`                     | 🔌 TCP       | Not listening, or firewall REJECT → [§17](#17-connection-refused)                                                                                                                     |
| `ssh: connect to host … port 22: Connection timed out`                   | 🧱 Filter    | Silent DROP upstream → [§18](#18-connection-timeout)                                                                                                                                  |
| `Connection reset by peer`                                               | 🧱/⏱️        | Middlebox, TCP wrappers, `MaxStartups` → [§17](#17-connection-refused) — sibling of the `kex_exchange_identification` row below: reset **before** the banner vs. closed **during** it |
| `kex_exchange_identification: Connection closed by remote host`          | 🤝 Pre-auth  | Rate limiting / penalty / scanner load → [§41](#41-brute-force-defence-and-rate-limiting) — same causes as `Connection reset by peer` above, one step later in the handshake          |
| `Unable to negotiate with … no matching host key type found`             | 🏷️ Algo      | `ssh-rsa` disabled since 8.8 → [§29](#29-inspect-capabilities)                                                                                                                        |
| `Unable to negotiate with … no matching key exchange method found`       | 🔐 Algo      | KEX mismatch → [§29](#29-inspect-capabilities)                                                                                                                                        |
| `Unable to negotiate with … no matching cipher found`                    | 🔒 Algo      | Cipher mismatch → [§29](#29-inspect-capabilities)                                                                                                                                     |
| `WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!`                       | ✅ Identity  | **Verify before deleting** → [§8](#8-host-key-verification)                                                                                                                           |
| `Host key verification failed.`                                          | ✅ Identity  | Unknown/changed key, or `StrictHostKeyChecking` → [§8](#8-host-key-verification)                                                                                                      |
| `Permission denied (publickey).`                                         | 👤 Auth      | Full decision tree → [§6](#6-permission-denied-publickey--decision-tree)                                                                                                              |
| `Permission denied (publickey,password).`                                | 👤 Auth      | Both offered and both failed → [§6](#6-permission-denied-publickey--decision-tree)                                                                                                    |
| `Received disconnect … Too many authentication failures`                 | 🔁 Auth      | Agent offering too many keys → [§5](#5-public-key-authentication)                                                                                                                     |
| `Agent admitted failure to sign using the key`                           | 🧳 Agent     | Wrong/expired agent key → [§16](#16-agent-forwarding)                                                                                                                                 |
| `sign_and_send_pubkey: signing failed for ED25519-SK … device not found` | 🔐 FIDO      | Token not present/unlocked → [§14](#14-user-keys)                                                                                                                                     |
| `Authentication refused: bad ownership or modes for directory`           | 🔏 Server    | `StrictModes` → [§5](#5-public-key-authentication)                                                                                                                                    |
| `User … not allowed because not listed in AllowUsers`                    | 🚪 Authz     | Allow-list → [§12](#12-high-value-controls)                                                                                                                                           |
| `User … not allowed because account is locked`                           | 🔒 Account   | `usermod -U`, `chage -E -1` → [§6](#6-permission-denied-publickey--decision-tree)                                                                                                     |
| `This account is currently not available.`                               | 🐚 Shell     | Shell is `/sbin/nologin` → [§21](#21-authentication-succeeds-but-shell-hangs)                                                                                                         |
| `Timeout before authentication for …`                                    | ⏱️ Server    | `LoginGraceTime`, slow MFA/DNS → [§20](#20-slow-before-authentication)                                                                                                                |
| `channel N: open failed: administratively prohibited`                    | 🔀 Policy    | Forwarding disabled → [§13](#13-forwarding-controls)                                                                                                                                  |
| `bind: Cannot assign requested address`                                  | 🔀 Forward   | Binding a forward to an address that does not exist                                                                                                                                   |
| `Address already in use` (on `-L`)                                       | 🔀 Forward   | Local port taken — `ss -lntp \| grep PORT`                                                                                                                                            |
| `subsystem request failed on channel 0`                                  | 📁 SFTP      | `Subsystem sftp` missing or `ForceCommand` conflict → [§27](#27-sftp-only-design)                                                                                                     |
| `Received message too long …`                                            | 📁 SFTP      | Server-side shell startup printing output — silence `.bashrc` for non-interactive use                                                                                                 |
| `packet_write_wait: Connection to … Broken pipe`                         | 💤 Network   | Idle timeout / path loss → [§22](#22-sessions-freeze-or-disconnect)                                                                                                                   |
| `client_loop: send disconnect: Broken pipe`                              | 💤 Network   | Same, newer wording → [§22](#22-sessions-freeze-or-disconnect)                                                                                                                        |
| `Corrupted MAC on input` / `padding error`                               | 🌐 Transport | Genuine data corruption — bad NIC, offload bug, or a tampering middlebox                                                                                                              |
| `Bad configuration option: …`                                            | ⚙️ Config    | Typo, or an option too new/old for this build → `sshd -t`                                                                                                                             |
| `no such identity: …: No such file or directory`                         | 🔑 Client    | `IdentityFile` path wrong → `ssh -G host \| grep identityfile`                                                                                                                        |
| `Load key "…": bad permissions`                                          | 🔏 Client    | `chmod 600` the private key                                                                                                                                                           |
| `sshd: no hostkeys available -- exiting`                                 | 🖥️ Server    | Host keys missing → `ssh-keygen -A`                                                                                                                                                   |
| `PTY allocation request failed on channel 0`                             | 📺 Session   | `PermitTTY no`, or `/dev/pts` not mounted                                                                                                                                             |
| `shell request failed on channel 0`                                      | 🐚 Session   | `ForceCommand`/`internal-sftp` blocking a shell → [§27](#27-sftp-only-design)                                                                                                         |

### 49. Final checklist

Before declaring an SSH incident resolved or a change complete:

#### Connectivity

- ☐ DNS resolves to the intended host
- ☐ Route exists and uses the expected source address
- ☐ TCP port is reachable from the intended networks
- ☐ `sshd` listens on the intended address and family
- ☐ Firewall (host **and** cloud/edge) permits the intended sources

#### ⚙️ Configuration

- ☐ `sshd -t` passes
- ☐ Effective configuration (`sshd -T`) is understood, saved and matches intent
- ☐ Drop-in precedence was checked — the file you edited is the one that won
- ☐ `Match` rules were considered and simulated with `sshd -T -C`
- ☐ Socket activation status is known (`Port` actually takes effect)

#### Identity and authentication

- ☐ Host-key identity was verified against an independent source
- ☐ The intended authentication method works
- ☐ Unintended authentication methods are proven **not** to work
- ☐ Key permissions and ownership are correct along the whole path (`namei -l`)
- ☐ Certificates (if used) have sane principals, validity and serials
- ☐ Revoked credentials are in the KRL and proven refused

#### Authorization and session

- ☐ Account authorization works (`AllowGroups`, account state, shell, home)
- ☐ PAM / SELinux / AppArmor are not denying the session
- ☐ Shell and/or SFTP behave as intended
- ☐ Required forwarding works
- ☐ Prohibited forwarding is proven blocked
- ☐ Chroot ownership is correct, if used

#### Observability and closure

- ☐ Logs show the expected behaviour, at the intended `LogLevel`
- ☐ Debug logging has been reverted
- ☐ Temporary rules, ports and rescue daemons have been removed
- ☐ The rollback timer/dead-man's switch has been disarmed
- ☐ An independent client connection succeeds
- ☐ Scheduled workloads (backup, CI, monitoring) have been considered
- ☐ 📝 The change is documented, with a tested rollback path
- ☐ The old administrative session can safely be closed

> ## 🎯 The point of all this
>
> **SSH troubleshooting is not "make port 22 work".**
>
> The goal is to prove, layer by layer, that:
>
> - ✅ the **correct identity** can reach the **correct service**,
> - 🔑 authenticate using the **intended credential**,
> - 🚪 receive **only** the access it is supposed to receive,
> - 📊 and remain **observable** and **recoverable** when something goes wrong.
>
> Everything above is in service of those four sentences.

*📄 Field guide — verify version-specific behaviour against your own build with
`ssh -V` and `man 5 sshd_config`. Commands assume OpenSSH on Debian/Ubuntu,
RHEL-family Linux, or SUSE SLES 12/15/16 — see the distribution matrix in
[§2.1](#21-distribution-matrix) for which variant applies to your host.*
