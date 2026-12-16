# 🔴 Operations & Security Guide SELinux

> 🧭 **A practical field guide for SELinux on modern Linux systems.**
>
> 🔍 **Observe** → 🧠 **Analyse** → 🎯 **Isolate** → 🔧 **Fix** →\
> 🧪 **Verify** → 📡 **Monitor** → 📝 **Document**
>
> ⚖️ SELinux is a mandatory-access-control boundary. The safest fix is the
> **smallest** one — and it is almost always a label, a boolean, or a port
> definition, not a new policy rule.
>
> 🤝 Companion volume to
> [`Operations_&_Security_Guide_ssh.md`](Operations_&_Security_Guide_ssh.md)
> (SSH-specific SELinux material: its §25–25.2) and
> [`Trouble_Shooting_Linux.md`](Trouble_Shooting_Linux.md).

## 🧭 How to read this guide

| If you…                                         | Go to                                                                                                   |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| 🚨 A service just broke and you suspect SELinux | [§3 First 60 seconds](#3--first-60-seconds)                                                             |
| 🔎 Have an AVC denial to decode                 | [§17 Reading AVC denials](#17--reading-avc-denials)                                                     |
| 🔖 Files have the wrong context                 | [§5 File contexts](#5--file-contexts-and-relabeling)                                                    |
| 🔛 Need to flip a behaviour switch              | [§6 Booleans](#6--booleans)                                                                             |
| 🔌 Service refuses a non-standard port          | [§7 Ports](#7--port-labels)                                                                             |
| 📜 Genuinely need a policy module               | [§9 Modules](#9--policy-modules-audit2allow-and-cil) · [§11 Workflow](#11--policy-development-workflow) |
| 👤 Want confined users                          | [§15 Confined users](#15--confined-users)                                                               |
| 🐳 Containers / VMs misbehave                   | [§16 Containers, VMs and MCS](#16--containers-vms-and-mcs)                                              |
| 🗺️ Symptom → action table                       | [§19 Troubleshooting matrix](#19--troubleshooting-matrix)                                               |
| 📋 Closing checklist                            | [§23 Final checklist](#23--final-checklist)                                                             |
| 🧪 What in here was actually measured           | [§24 Verification status](#24--verification-status)                                                     |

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
| 🛑   | Danger: can break logins or services                                 |
| 🔖   | Labels / contexts                                                    |
| 🔛   | Mode / policy switch                                                 |
| 🧰   | Tooling                                                              |
| 📝   | Documentation duty                                                   |
| 🆕   | Modern-SELinux behaviour worth knowing                               |
| 🎩   | RHEL family — RHEL, AlmaLinux, Rocky, Oracle Linux, Fedora           |
| 🦎   | SUSE — SLES 15 SP4+ / SLES 16                                        |
| 🌀   | Debian / Ubuntu                                                      |
| 📐   | Measured on this repo's matrix — see [§24](#24--verification-status) |

## 0. 🎯 Scope and safety model

This guide covers **SELinux with the targeted policy** as shipped on RHEL-family
systems (RHEL 8/9/10, AlmaLinux, Rocky, Oracle Linux, Fedora) and SLES 16.
MLS-specific operation is out of scope beyond the MCS material in
[§16](#16--containers-vms-and-mcs); so is writing reference-policy from scratch.

### 🐧 Where SELinux exists at all

📐 The package columns below are measured, not quoted from vendor docs — see
[§24](#24--verification-status) and `references/selinux-distro-matrix.md`.

|                               | 🎩 EL 9 / EL 10                | 🦎 SLES 16                     | 🦎 SLES 15 SP4+                | 🌀 Debian / Ubuntu                      |
| ----------------------------- | ------------------------------ | ------------------------------ | ------------------------------ | --------------------------------------- |
| Default MAC                   | **SELinux, enforcing**         | **SELinux, enforcing**         | AppArmor                       | AppArmor                                |
| Policy package 📐             | `selinux-policy-targeted`      | `selinux-policy-targeted`      | **not in the repos**           | `selinux-policy-default`                |
| `semanage` from 📐            | `policycoreutils-python-utils` | `policycoreutils-python-utils` | `policycoreutils-python-utils` | `policycoreutils-python-utils`          |
| `sesearch` / `seinfo` from 📐 | `setools-console`              | `setools-console`              | `setools-console`              | **`setools`**                           |
| `getsebool` from 📐           | **`libselinux-utils`**         | **`selinux-tools`**            | **`selinux-tools`**            | **`selinux-utils`**                     |
| `semodule_package` from 📐    | `policycoreutils`              | `policycoreutils`              | `policycoreutils`              | **`semodule-utils`**                    |
| `sepolicy` from 📐            | `policycoreutils-devel`        | `policycoreutils-devel`        | `policycoreutils-devel`        | **`policycoreutils-dev`**               |
| `ausearch` from 📐            | `audit`                        | `audit`                        | `audit`                        | **`auditd`**                            |
| `sealert` 📐                  | `setroubleshoot-server`        | `setroubleshoot-server`        | **absent**                     | **absent**                              |
| `udica` 📐                    | `udica`                        | **absent**                     | **absent**                     | **absent**                              |
| `audit2allow -C` 📐           | EL 9 **no** · EL 10 **yes**    | **yes**                        | **no**                         | Debian 13 **yes** · Ubuntu 24.04 **no** |
| policycoreutils 📐            | 3.6 (EL 9) · 3.10 (EL 10)      | 3.8.1                          | 3.5                            | 3.8.1 (Debian 13) · 3.5 (Ubuntu 24.04)  |

🧠 Three of those rows are the ones that actually cost people an afternoon:

- **`getsebool` does not live where every tooling table says it does.** It is in
  `libselinux-utils` on EL, `selinux-tools` on SUSE and `selinux-utils` on
  Debian — never in `policycoreutils`, which is where it is usually printed.
- **Debian calls `setools-console` just `setools`**, and splits
  `semodule_package` out into `semodule-utils`. An EL-shaped install line fails
  on Debian for packaging reasons alone, before any policy question.
- **`audit2allow -C` tracks policycoreutils >= 3.8, nothing else.** The decisive
  pair is **Debian 13 (3.8.1, yes) against Ubuntu 24.04 (3.5, no)** — one
  family, opposite answers — with SLES 16 (3.8.1, yes) and EL 9 (3.6, no)
  agreeing across the other two families. Any rule shaped like "CIL is a RHEL 10
  feature", or indeed like a distribution at all, predicts these seven
  measurements wrongly ([§9](#9--policy-modules-audit2allow-and-cil)).

⚠️ A reader on Debian/Ubuntu or SLES 15 is usually in the wrong document — the
deployed MAC there is AppArmor: see `Operations_&_Security_Guide_AppArmor.md`.

### 🚦 Change safety levels

| Level                      | Examples                                                                            | Typical risk                  |
| -------------------------- | ----------------------------------------------------------------------------------- | ----------------------------- |
| 🟢 **READ-ONLY**           | `getenforce`, `ausearch`, `ls -Z`, `restorecon -nv`                                 | Low                           |
| 🔵 **DIAGNOSTIC**          | `semanage permissive -a` for one domain, `semodule -DB`                             | Low–medium                    |
| 🟡 **RUNTIME CHANGE**      | `restorecon`, `setsebool` (non-persistent)                                          | Medium                        |
| 🟠 **POLICY CHANGE**       | `setsebool -P`, `semanage fcontext/port`, installing modules                        | High                          |
| 🔴 **SESSION-PATH CHANGE** | Confined users, login mappings, `ssh_sysadm_login`                                  | Very high — lockout territory |
| ⛔ **DESTRUCTIVE**         | `setenforce 0` estate-wide, `selinux=0`, policy removal, full relabel on production | Critical                      |

### 🥇 Golden rules

> 🛑 **1. It is almost never the policy.** Triage in this order: 🔖 labels → 🔛
> booleans → 🔌 ports → and only then consider a policy module. Most real-world
> AVC denials are wrong file contexts.
>
> 🛑 **2. Never disable SELinux as a fix — scope permissiveness to one domain.**
> `semanage permissive -a foo_t` is the diagnostic; `setenforce 0` is a
> confession, and 🆕 on RHEL 9+ a *true* disable is not even possible at runtime
> any more ([§12](#12--modes-and-lifecycle)).
>
> 🛑 **3. Read every `audit2allow` suggestion before installing it.** It will
> happily generate a module that allows exactly the exploit you were being
> protected from.

For 🟠/🔴 changes: baseline → one logical change → preview (`restorecon -nv`,
`semanage … -l`) → apply → exercise the real workload → verify the negative → 📡
monitor a full workload cycle → 📝 document.

## Part I — 🧠 Mental model

### 1. 🧩 What SELinux actually is

SELinux is a **label-based** MAC LSM: every process (*subject*) and every object
(file, socket, port, …) carries a **security context**, and the loaded policy
decides which (subject-type → object-type → class → permission) tuples are
allowed. Everything not explicitly allowed is denied.

```text
   🧑 process                       📄 object
   system_u:system_r:httpd_t:s0     system_u:object_r:var_www_t:s0
              │                                │
              └──────── syscall: open(read) ───┘
                            │
                            ▼
        ┌──────────────────────────────────────────┐
        │ 🔴 policy: allow httpd_t var_www_t:file  │
        │            { read getattr open };        │
        └───────────────┬──────────────────────────┘
          rule exists? ── yes ─► ✅ allowed
                │ no
                ▼
     dontaudit rule? ── yes ─► ❌ denied SILENTLY (§18)
                │ no
                ▼
        mode? ── enforcing ─► ❌ EACCES + AVC denial logged
             └─ permissive ─► ✅ allowed + AVC logged ("would deny")
```

🧠 **Consequences of label-based policy — the mirror image of AppArmor's path
model:**

- Access follows the **label**, not the path: move a file and it *keeps* its old
  label (`mv` preserves; plain `cp` inherits from the target directory — but
  `cp -a`/`--preserve=context` preserves like `mv`, see
  [§5](#5--file-contexts-and-relabeling)) — the root cause of the single most
  common failure: *"I moved the file into the web root and Apache can't read
  it."*
- New files inherit the type of their **directory** unless a *file transition*
  rule says otherwise.
- A process gets its **domain** via a *domain transition* at exec (e.g. `init_t`
  → `httpd_exec_t` entrypoint → `httpd_t`) — which is why a daemon started by
  hand from a root shell can end up in the wrong domain (`unconfined_t`) and
  behave completely differently than under systemd.
- In targeted policy, anything without a specific policy runs `unconfined_t` —
  present but effectively unrestricted; confinement exists only where types were
  written.

The context format, decoded once ([§4](#4--context-anatomy) for detail):

```text
system_u : system_r : httpd_t : s0-s0:c0.c1023
  user      role       TYPE      MLS/MCS level:categories
                        ▲
                        └── most of your work is here (Type Enforcement)
```

### 2. 📏 Establish the baseline

```bash
# 🔛 State and policy
getenforce                                    # Enforcing / Permissive / Disabled
sestatus -v | head -20                        # mode, policy name, booleans of interest
grep -E '^SELINUX' /etc/selinux/config

# 📦 Versions and packages
rpm -q selinux-policy selinux-policy-targeted policycoreutils \
       policycoreutils-python-utils setools-console setroubleshoot-server 2>/dev/null
sestatus | grep -i 'policy version'

# 🔍 Who is confined as what
ps -eZ | head -20
id -Z                                         # your own context

# 🕳️ Permissive domains already in place (leftover diagnostics?)
sudo semanage permissive -l

# 🧾 Local modifications vs distribution policy — the drift record
sudo semanage export | head -40               # every local fcontext/port/boolean/login change
sudo semodule -l | head -20                   # installed modules
```

📝 **Record before any change:** `getenforce`, `sestatus`, `semanage export`
output (this *is* your local policy delta — version it!), the AVC log window
around the failure, and which domain the affected process actually runs in
(`ps -eZ | grep <svc>`).

```bash
# 💾 Baseline snapshot — semanage export is replayable with 'semanage import'
sudo semanage export > "/root/selinux-local-$(date +%Y%m%d-%H%M%S).txt"
sudo semodule -l > /tmp/modules.before
```

✅ `semanage export` / `import` is the portable, auditable way to carry local
SELinux state to another host — far better than a trail of undocumented one-off
commands.

## Part II — 🚨 Triage

### 3. 🚑 First 60 seconds

A service misbehaves and you suspect SELinux. Prove or eliminate — **without**
`setenforce 0`:

```bash
# 1️⃣ Are there denials at the failure time?
sudo ausearch -m AVC,USER_AVC,SELINUX_ERR,USER_SELINUX_ERR -ts recent
# ⚠️ ausearch needs auditd running. On journald-only / minimal hosts use instead:
sudo journalctl _TRANSPORT=audit --since "10 minutes ago" | grep -i avc
sudo journalctl -t audit --since "10 minutes ago" 2>/dev/null | grep -i avc
sudo journalctl -t setroubleshoot --since "10 minutes ago"    # human-readable, if installed

# 2️⃣ No denials but strong suspicion? dontaudit rules hide some — reveal them:
sudo semodule -DB          # disable dontaudit rules (rebuilds policy)
# …reproduce…
sudo ausearch -m AVC -ts recent
sudo semodule -B           # ✅ re-enable dontaudit afterwards — the noise is unbearable otherwise

# 3️⃣ The scoped differential test: permissive for ONE domain, never the whole system
sudo semanage permissive -a httpd_t
# …reproduce…
#   fixed?        → SELinux is the cause; the logged AVCs name exactly what is missing
#   still broken? → SELinux is innocent
sudo semanage permissive -d httpd_t
```

Then walk the cause ladder **in order** — cheapest and most likely first:

| Step                          | Check                                                                                | Fix                                                            |
| ----------------------------- | ------------------------------------------------------------------------------------ | -------------------------------------------------------------- |
| 🔖 **1. Labels** (most cases) | `ls -Z FILE`; `restorecon -nv FILE` lists what would be relabeled                    | `restorecon -Rv PATH` ([§5](#5--file-contexts-and-relabeling)) |
| 🔛 **2. Booleans**            | `getsebool -a \| grep -i <topic>`; the AVC often hints (`sealert` names it outright) | `setsebool -P bool on` ([§6](#6--booleans))                    |
| 🔌 **3. Ports**               | `semanage port -l \| grep <port>`                                                    | `semanage port -a` ([§7](#7--port-labels))                     |
| 📜 **4. Policy gap** (rare)   | All above correct, denial legitimate for your use                                    | Scoped module ([§9](#9--policy-modules-audit2allow-and-cil))   |

| Finding                             | Conclusion                                                                                                           |
| ----------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Process runs `unconfined_t`         | 🟢 SELinux is not restricting it — look elsewhere (but ask *why* it's unconfined — hand-started instead of systemd?) |
| AVCs match the failure              | 🎯 Cause found — walk the ladder                                                                                     |
| Permissive-domain fixes it, no AVCs | ⚠️ `dontaudit` — step 2️⃣ above                                                                                       |
| `sealert` names a boolean           | ✅ That *is* the fix — read its argument, then `setsebool -P`                                                        |
| Wrong domain entirely (`ps -eZ`)    | 🔖 Wrong label on the **executable** or manual start — `restorecon` the binary, start via systemd                    |

## Part III — 🔖 Policy objects

### 4. 🧬 Context anatomy

```text
system_u : system_r : httpd_t : s0-s0:c0.c1023
   │          │         │          │
   │          │         │          └─ 🔢 MLS/MCS: sensitivity[-range][:categories] — §16
   │          │         └─ 🎯 TYPE — the Type Enforcement workhorse
   │          └─ 🎭 role — gates which types a user context may reach (RBAC)
   └─ 👤 SELinux user — mapped from Linux users via semanage login
```

```bash
ls -lZ /var/www/html | head            # object contexts
ps -eZ | grep httpd                    # process (domain) contexts
id -Z                                  # your session's context
stat -c '%C  %n' /etc/passwd           # one file, script-friendly
```

🧠 In the targeted policy, **types** do nearly all the work; users/roles matter
only where confined users are deployed ([§15](#15--confined-users)). Read
`httpd_t can read httpd_config_t` as the atom of policy; everything else is
bookkeeping around it.

Naming conventions worth internalising: `*_t` type · `*_exec_t` entrypoint
executable · `*_conf_t`/`*_config_t` configuration · `*_log_t` logs ·
`*_var_lib_t` state · `*_port_t` ports · `*_home_t` per-user data · `*_tmp_t`
temp files.

### 5. 🔖 File contexts and relabeling

🧠 Two layers exist: the **policy's file-context database** (what things *should*
be labeled) and the **actual extended attributes on disk** (what they *are*).
Most fixes are re-syncing one to the other:

```bash
# 🔍 What SHOULD it be vs what IS it? — restorecon -nv is the modern check:
# -n = passive, change nothing; -v = list what WOULD be relabeled
sudo restorecon -nv /srv/www/app/index.html
ls -Z /srv/www/app/index.html
matchpathcon -V /srv/www/app/index.html      # ⚠️ legacy: its matchpathcon(3) API is
                                             # deprecated (use selabel_lookup(3)); still
                                             # common in older docs — prefer restorecon -nv

# ✅ Fix the disk to match the database (the most common fix)
sudo restorecon -Rv /srv/www/app

# ✅ Teach the DATABASE about a non-standard location, then apply
sudo semanage fcontext -a -t httpd_sys_content_t '/srv/www(/.*)?'
sudo restorecon -Rv /srv/www

# 🔍 Audit local fcontext rules
sudo semanage fcontext -l -C                 # -C = local customisations only
```

| Command                               | Persistence                      | Use                                   |
| ------------------------------------- | -------------------------------- | ------------------------------------- |
| `chcon -t type FILE`                  | ❌ Lost on relabel/`restorecon`  | Quick experiments only                |
| `restorecon`                          | ✅ Applies the database          | The standard fix                      |
| `semanage fcontext -a` + `restorecon` | ✅✅ Changes the database itself | Non-standard paths — the durable form |

⚠️ **The `mv` trap, spelled out:** `mv /root/index.html /var/www/html/` carries
`admin_home_t` into the web root — Apache is denied. A plain `cp` would have
inherited `httpd_sys_content_t` from the target directory. ⚠️ **But `cp -a` and
`cp --preserve=context` (or `--preserve=all`) keep the *source* context** — they
recreate the exact same mismatch as `mv`. Backup/restore and deploy scripts love
`-a`, which is why "restored from backup, service can't read it" is the second
face of the same trap. After any bulk `mv`, `cp -a`, `rsync -a` or archive
extraction into a service's tree: `restorecon -Rv` it, reflexively.

⚠️ The regex form is anchored: `'/srv/www(/.*)?'` covers the directory and
everything below. Forgetting `(/.*)?` labels only the directory itself — a
classic half-fix.

🆕 Equivalency rules map whole trees: `semanage fcontext -a -e /var/www /srv/www`
makes `/srv/www` inherit `/var/www`'s rules wholesale (RHEL 10 inverted the
built-in `/var/run` = `/run` equivalency — cosmetic in `-l` output, same
behaviour).

### 6. 🔛 Booleans

Booleans are policy-provided switches for **known optional behaviours** — always
cheaper and safer than a custom module:

```bash
getsebool -a | grep -iE 'httpd|nfs|ssh'      # discover
sudo semanage boolean -l | grep -i httpd     # with descriptions
sudo setsebool -P httpd_can_network_connect_db on    # -P = persistent ⚠️ don't forget it
sudo semanage boolean -l -C                  # 🔍 which booleans differ from default

# ⏱️ Each setsebool -P rebuilds and reloads the binary policy — several seconds on
# large policies. Batch multiple changes into ONE call (one rebuild, documented syntax):
sudo setsebool -P httpd_can_network_connect_db=on httpd_use_nfs=on nis_enabled=off
```

Frequently-needed examples (targeted policy):

| Boolean                                                           | Unlocks                                                     |
| ----------------------------------------------------------------- | ----------------------------------------------------------- |
| `httpd_can_network_connect`                                       | Web app making outbound connections (proxies, APIs)         |
| `httpd_can_network_connect_db`                                    | Web app → database over TCP                                 |
| `httpd_use_nfs` / `use_nfs_home_dirs`                             | Content / home dirs on NFS                                  |
| `ssh_sysadm_login`, `ssh_chroot_rw_homedirs`, `use_nfs_home_dirs` | SSH cases — SSH guide §25.1                                 |
| `container_manage_cgroup`                                         | Containers managing systemd cgroups                         |
| `nis_enabled`                                                     | Surprisingly often the hint for "any odd network auth path" |

⚠️ Without `-P` a boolean reverts at reboot — the fix that "mysteriously stopped
working after the maintenance window". ⚠️ And read what a boolean *fully* opens
before flipping it: `httpd_can_network_connect` allows **all** outbound — prefer
the narrow `_db` variant when that is what you need.

### 7. 🔌 Port labels

A confined service may only bind ports carrying its type:

```bash
# 🔍 What does the policy know about this port / this service?
sudo semanage port -l | grep -w 8080
sudo semanage port -l | grep http_port_t

# ✅ Teach it a new port (the sshd-on-2222 case: SSH guide §12/§24)
sudo semanage port -a -t http_port_t -p tcp 8080
sudo semanage port -m -t http_port_t -p tcp 8080   # -m if the port already has another type
sudo semanage port -l -C                            # 🔍 local port customisations
```

The AVC signature is
`avc: denied { name_bind } … comm="nginx" src=8080 tclass=tcp_socket` —
`name_bind` on an odd port is nearly always this, not a policy gap.

### 8. 👥 Users, roles and login mappings

```bash
sudo semanage login -l        # Linux user → SELinux user
sudo semanage user -l         # SELinux user → allowed roles
```

Full treatment of confined interactive users — mappings, the
`user_u`/`staff_u`/`sysadm_u` table, `sudo`-role transitions and the lockout
discipline — is in [§15](#15--confined-users) and, for the SSH-specific angle,
the SSH guide §25.2.

### 9. 📜 Policy modules, audit2allow and CIL

When the ladder genuinely ends at "policy gap", extend policy with a **scoped
module**:

```bash
# 1️⃣ Generate a candidate from the collected denials
sudo ausearch -m AVC -ts recent | audit2allow -M my_app_extra

# 2️⃣ 🛑 READ THE .te FILE — this step is not optional
cat my_app_extra.te
```

```text
# Example of what a REVIEWABLE, minimal module looks like:
module my_app_extra 1.0;

require {
    type httpd_t;
    type app_data_t;
    class file { read getattr open };
}

# Allow the web server read-only access to the app's data files
allow httpd_t app_data_t:file { read getattr open };
```

```bash
# 3️⃣ Install, verify, document
sudo semodule -i my_app_extra.pp
sudo semodule -l | grep my_app_extra
sudo semodule -r my_app_extra            # ↩️ rollback is one command

# Manual build path (what audit2allow -M does under the hood):
checkmodule -M -m -o my_app_extra.mod my_app_extra.te
semodule_package -o my_app_extra.pp -m my_app_extra.mod
```

🛑 **`audit2allow` review rules:** reject modules that (a) allow writes where
reads were the problem, (b) reference `unconfined_t`/`admin_home_t`/`shadow_t`,
(c) bundle unrelated denials into one blob, or (d) would be unnecessary after a
`restorecon` — the tool converts *symptoms* into *rules*, including symptoms
whose correct fix was a label. When in doubt: fix labels first, regenerate, and
re-read.

🆕 **CIL** is the modern low-level form — `semodule -i thing.cil` installs it
directly (no compile step); `udica` emits CIL
([§16](#16--containers-vms-and-mcs)), and `audit2allow -C` generates it:

```text
; my_app_extra.cil — same rule as above, CIL form
(allow httpd_t app_data_t (file (read getattr open)))
```

📐 `audit2allow -C` availability is measured per distro in
[§24](#24--verification-status) — it is **not** an EL10-only feature.

## Part IV — 🧰 Tooling and workflow

### 10. 🔩 The toolbox

📐 The package column is **measured** — every binary below was resolved to its
owning package with `rpm -qf` / `dpkg -S` inside a real container of each
distro, rather than copied from documentation. Where the families disagree, the
table says so. Full per-distro detail: `references/selinux-distro-matrix.md`.

| Tool                        | Does                                                                      | 🎩 EL / Fedora                 | 🦎 SLES                        | 🌀 Debian / Ubuntu             |
| --------------------------- | ------------------------------------------------------------------------- | ------------------------------ | ------------------------------ | ------------------------------ |
| `getenforce` / `setenforce` | Read / set mode (runtime, non-persistent)                                 | `libselinux-utils`             | `selinux-tools`                | `selinux-utils`                |
| `selinuxenabled`            | Exit status says whether SELinux is on — the honest check                 | `libselinux-utils`             | `selinux-tools`                | `selinux-utils`                |
| `sestatus`                  | Full status incl. policy name                                             | `policycoreutils`              | `policycoreutils`              | `policycoreutils`              |
| `ls -Z`, `ps -eZ`, `id -Z`  | Show labels                                                               | `coreutils` / `procps-ng`      | `coreutils`                    | `coreutils`                    |
| `restorecon` / `fixfiles`   | Apply the file-context database                                           | `policycoreutils`              | `policycoreutils`              | `policycoreutils`              |
| `restorecon -nv`            | Preview label mismatches (passive — the modern form)                      | `policycoreutils`              | `policycoreutils`              | `policycoreutils`              |
| `matchpathcon -V`           | ⚠️ Legacy preview; its API is deprecated in favour of `selabel_lookup(3)` | `libselinux-utils`             | `selinux-tools`                | `selinux-utils`                |
| `semanage`                  | fcontext, port, boolean, login, permissive, export/import                 | `policycoreutils-python-utils` | `policycoreutils-python-utils` | `policycoreutils-python-utils` |
| `setsebool`                 | Set booleans                                                              | `policycoreutils`              | `policycoreutils`              | `policycoreutils`              |
| `getsebool`                 | Read booleans — ⚠️ **not** in `policycoreutils` on any family             | `libselinux-utils`             | `selinux-tools`                | `selinux-utils`                |
| `audit2allow` / `audit2why` | Denials → candidate rules / plain-English reason                          | `policycoreutils-python-utils` | `policycoreutils-python-utils` | `policycoreutils-python-utils` |
| `semodule`                  | Install/remove modules, `-DB`/`-B` dontaudit toggle                       | `policycoreutils`              | `policycoreutils`              | `policycoreutils`              |
| `checkmodule`               | Compile a `.te` to a `.mod`                                               | `checkpolicy`                  | `checkpolicy`                  | `checkpolicy`                  |
| `semodule_package`          | Pack a `.mod` into a `.pp`                                                | `policycoreutils`              | `policycoreutils`              | **`semodule-utils`**           |
| `ausearch` / `aureport`     | Query the audit log                                                       | `audit`                        | `audit`                        | **`auditd`**                   |
| `sealert`                   | Human-readable diagnosis with suggested fixes                             | `setroubleshoot-server`        | 16 only                        | **absent**                     |
| `sesearch`                  | Query the *loaded* policy ("is this allowed?")                            | `setools-console`              | `setools-console`              | **`setools`**                  |
| `seinfo`                    | Policy statistics, type/attribute listings                                | `setools-console`              | `setools-console`              | **`setools`**                  |
| `udica`                     | Generate container policy from `podman inspect`                           | `udica`                        | **absent**                     | **absent**                     |
| `sepolicy generate`         | Skeleton policy for a new daemon                                          | `policycoreutils-devel`        | `policycoreutils-devel`        | **`policycoreutils-dev`**      |

⚠️ On a usrmerged Debian, `dpkg -S "$(command -v restorecon)"` can come back
empty: `command -v` resolves to `/usr/sbin/restorecon` while dpkg recorded
`/sbin/restorecon`. The package is installed; only the lookup missed. Ask
`dpkg -S /sbin/restorecon` as well before concluding anything is absent.

```bash
# 🧪 sesearch: answer "would policy allow this?" WITHOUT reproducing
sesearch -A -s httpd_t -t app_data_t -c file -p read
sesearch --dontaudit -s httpd_t -t app_data_t        # is a dontaudit hiding it?
```

### 11. 🔧 Policy development workflow

The canonical loop for a genuinely new requirement:

```bash
# 0️⃣ Make sure it isn't labels/booleans/ports — the §3 ladder, honestly walked

# 1️⃣ Scoped permissive + full audit visibility
sudo semanage permissive -a myapp_t
sudo semodule -DB

# 2️⃣ Exercise the REAL workload end to end (cron, rotation, error paths, month-end)

# 3️⃣ Harvest and review
sudo ausearch -m AVC -ts recent | audit2why           # explains each denial class
sudo ausearch -m AVC -ts recent | audit2allow -M myapp_extra
cat myapp_extra.te                                     # 🛑 review line by line — §9 rules

# 4️⃣ Install, restore enforcement and dontaudit
sudo semodule -i myapp_extra.pp
sudo semanage permissive -d myapp_t
sudo semodule -B

# 5️⃣ 🧪 Verify both directions
sudo systemctl restart myapp && curl -sf localhost:8080/health && echo "✅ works"
runcon -t myapp_t cat /etc/shadow 2>&1 | head -1        # expect: Permission denied
```

⚠️ For a daemon with **no policy at all**,
`sepolicy generate --init /usr/sbin/mydaemon` produces a skeleton (te/fc/if
files + build script) — a far better starting point than growing an
`audit2allow` blob organically.

### 12. 🔄 Modes and lifecycle

```bash
getenforce
sudo setenforce 0            # → Permissive (runtime only — resets at boot) 🛑 whole-system: avoid
sudo setenforce 1            # → Enforcing
grep ^SELINUX= /etc/selinux/config    # persistent mode: enforcing / permissive / disabled
```

🆕 **RHEL 9+ / current kernels: there is no true runtime disable any more.**

- The `/sys/fs/selinux/disable` interface is gone. `SELINUX=disabled` in
  `/etc/selinux/config` boots with SELinux **enabled but no policy loaded** —
  hooks stay registered.
- A real disable requires the kernel argument:
  `sudo grubby --update-kernel ALL --args selinux=0` (⛔ and a reboot).
- ✅ Which is fine — you should not be disabling it. Scoped permissive domains
  cover every diagnostic need.

⚠️ **`/sys/fs/selinux` existing proves nothing.** 📐 Measured: the directory is
present even inside an Alpine container on a SELinux host, with no SELinux
userspace at all. Ask `selinuxenabled; echo $?` or `getenforce` — never
`test -d /sys/fs/selinux`.

**Relabeling after mode changes:** files created while SELinux was disabled have
**no labels**. Re-enabling requires a full relabel:

```bash
sudo fixfiles -F onboot      # creates /.autorelabel; relabel happens during next boot
# ⚠️ boot that pass with enforcing=0 on the kernel line — relabeling under enforcing
#    with unlabeled files can lock the boot; ⏱️ budget minutes to hours on large filesystems
```

**Per-domain permissive** — the tool you actually use:

```bash
sudo semanage permissive -a myapp_t     # only this domain logs instead of denying
sudo semanage permissive -l             # 🔍 audit for forgotten entries — leftovers are policy holes
sudo semanage permissive -d myapp_t
```

### 13. 🩹 Managing the local policy delta

Your host's SELinux state = distribution policy + **local delta**. Keep the
delta explicit, reviewable and replayable:

```bash
sudo semanage export                                   # the whole delta, one text stream
sudo semanage export > selinux-delta.txt               # 📝 version-control this
sudo semanage import < selinux-delta.txt               # replay on another host

sudo semanage fcontext -l -C; sudo semanage port -l -C; sudo semanage boolean -l -C
sudo semodule -l | comm -23 - /tmp/modules.baseline    # locally added modules
```

✅ Config management should own the delta: apply `semanage` rules and modules
from code, never by SSH-and-type. A host whose delta cannot be reproduced from
the repo is one reinstall away from a mystery outage.

### 14. 🧩 systemd interaction

- Services get their domain via **domain transition** from the unit's exec —
  which is why `systemctl start` and "root runs the binary by hand" land in
  different domains. 🧪 Always compare `ps -eZ | grep svc` between the two before
  blaming policy.
- 🆕 RHEL 10 confines more previously-unconfined services (`iio-sensor-proxy`,
  `samba-bgqd`, `tlshd`, `gnome-remote-desktop`, …) and adds modular libvirt
  daemon types (`virtqemud_t` etc.) — after an EL9→EL10 upgrade, a service that
  "always ran unconfined" may be confined for the first time.
- `SELinuxContext=` in a unit forces a context explicitly (rare; prefer proper
  entrypoint labeling).
- A misplaced binary (`/usr/local/bin` copy with `bin_t` instead of its
  `*_exec_t`) silently breaks the transition: the service runs, but in the wrong
  domain. `restorecon -v` the executable and check `ls -Z`.

## Part V — 👤 Users, containers, MCS

### 15. 👤 Confined users

The full operational treatment — the `user_u`/`staff_u`/`sysadm_u`/`guest_u`
capability table, `semanage login` mappings, `ssh_sysadm_login`, verification
via `id -Z`, and the canary/lockout discipline — lives in the **SSH guide
§25.2** (confinement is overwhelmingly deployed against SSH sessions).
Operational summary:

```bash
sudo semanage login -l                          # current mappings ( __default__ = everyone else)
sudo semanage login -a -s staff_u bob           # admin who escalates via sudo
sudo semanage login -a -s user_u alice          # ordinary user: no su/sudo
sudo semanage login -d alice                    # ↩️ rollback
ssh alice@host 'id -Z'                          # 🧪 verify from a fresh session
```

🛑 Same rules as ever: never confine the account you are logged in as, never
change `__default__` before your break-glass account is explicitly mapped, and
pair `staff_u` with matching sudoers *and* role-transition policy or `sudo` dies
in a way that looks like a sudo bug.

⚠️ **Mapping changes are not live:** a `semanage login` change affects only
**new sessions** — every existing session (and its children) keeps the context
it started with. Log the user out completely; for a clean cut on systemd hosts
also end their lingering user manager: `loginctl terminate-user alice` (and
check `loginctl enable-linger` state — a lingering `user@.service` instance
started before the change still carries the old context). 🧪 Trust only `id -Z`
from a **fresh** login, never from an existing shell.

### 16. 🐳 Containers, VMs and MCS

**MCS (Multi-Category Security)** is how the targeted policy isolates
*instances* of the same type: each container/VM gets a unique category pair, and
same-type-different-categories access is denied.

```text
container #1:  system_u:system_r:container_t:s0:c14,c209   ─┐ same type,
container #2:  system_u:system_r:container_t:s0:c31,c517   ─┘ disjoint categories
                                                              → cannot touch each other's files
VM (sVirt):    system_u:system_r:svirt_t:s0:c87,c520  + image labeled svirt_image_t:s0:c87,c520
```

```bash
# 🔍 See it live
podman run -d --name c1 alpine sleep 300
ps -eZ | grep container_t
podman inspect c1 | grep -i -A2 label
```

**Volume labels — the daily container×SELinux decision:**

| Mount flag                 | Label applied                                       | Sharing                                      |
| -------------------------- | --------------------------------------------------- | -------------------------------------------- |
| `-v /data:/data` (no flag) | unchanged                                           | ❌ Container likely denied — host label wins |
| `-v /data:/data:z`         | `container_file_t`, **shared** categories           | ✅ Multiple containers                       |
| `-v /data:/data:Z`         | `container_file_t`, **this container's** categories | 🔒 Private to one container                  |

⚠️ `:z`/`:Z` **relabel the host directory recursively** — pointing `:Z` at
`/home` or `/var` relabels it and breaks the host services that owned those
labels. Never use it on shared system directories; give containers their own
trees.

**When a container needs more than `container_t` allows** — 🆕 `udica` generates
a scoped policy from the container's actual mounts/ports instead of the
`--privileged` sledgehammer:

```bash
podman inspect c1 > c1.json
udica -j c1.json my_container
sudo semodule -i my_container.cil /usr/share/udica/templates/*.cil
podman run --security-opt label=type:my_container.process -d alpine sleep 300
```

⚠️ `udica` parses the **standardised `inspect` JSON** of Podman/Docker (and
CRI-O via their formats) — it needs a complete, valid inspect document from a
created/running container to derive mounts and ports. It will not work from
hand-written fragments, other engines' formats, or a truncated
`--format`-filtered output; regenerate the JSON with a plain
`podman inspect <id>` after any change to the container's mounts.

❌ `--security-opt label=disable` (or `--privileged`) turns off SELinux
separation for that container — acceptable for a trusted toolbox container, an
audit finding for anything internet-facing.

`container_manage_cgroup` is the frequent boolean for systemd-in-container
payloads ([§6](#6--booleans)).

🧪 **A container has no SELinux mode of its own.** 📐 Measured: `getenforce`
inside a container reports the **host kernel's** state — there is no
per-container enforcing/permissive switch, and nothing you run in a container
can change it. This is why the matrix in [§24](#24--verification-status) asserts
tooling and packaging, never enforcement behaviour.

## Part VI — 📊 Logging

### 17. 🔎 Reading AVC denials

```bash
sudo ausearch -m AVC,USER_AVC,SELINUX_ERR,USER_SELINUX_ERR -ts recent      # the canonical set
sudo ausearch -m AVC -ts today -i                # -i = translate uids/syscalls
sudo journalctl -t setroubleshoot --since today  # digested form
sudo sealert -l '*' 2>/dev/null | head -40       # all current analyses + suggested fixes
```

⚠️ **`ausearch` reads auditd's log — it needs `auditd` installed and running**
(`systemctl is-active auditd`). On minimal or journald-only hosts (containers,
slim cloud images) the kernel's audit messages land in the journal instead — use
these as the primary form there:

```bash
sudo journalctl _TRANSPORT=audit --since today | grep -i avc
sudo journalctl -t audit --since today | grep -i avc      # older journald tagging
sudo dmesg | grep -i 'avc: '                              # last resort, ring buffer only
```

Anatomy of a denial:

```text
type=AVC msg=audit(1756...): avc: denied { read } for pid=4242 comm="httpd"
  name="index.html" dev="dm-0" ino=1337
  scontext=system_u:system_r:httpd_t:s0
  tcontext=unconfined_u:object_r:admin_home_t:s0
  tclass=file permissive=0
```

| Field            | Meaning                                                                                                                                |
| ---------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `{ read }`       | The denied permission(s) — what a rule would need to grant                                                                             |
| `comm=` / `pid=` | Which process                                                                                                                          |
| `scontext=`      | Source (process) context — **the domain**                                                                                              |
| `tcontext=`      | Target (object) context — **read this first**: `admin_home_t` in a web root screams "mv trap" ([§5](#5--file-contexts-and-relabeling)) |
| `tclass=`        | Object class: `file`, `dir`, `tcp_socket`, `capability`, …                                                                             |
| `permissive=`    | `1` = was allowed (permissive), would deny in enforcing                                                                                |

🧠 **Read `tcontext` before anything else.** A *wrong-looking* target type ⇒
label fix. A *right-looking* target type ⇒ boolean, port, or genuine gap. This
one habit sorts most denials in seconds. `audit2why < denial` states the reason
class (missing type enforcement rule vs boolean vs constraint) mechanically.

### 18. 📣 Continuous monitoring

```bash
sudo aureport -a --summary                       # AVC frequency table — the noise baseline
sudo sealert -a /var/log/audit/audit.log | less  # batch analysis
# SIEM: forward auditd (audispd plugins / journald) and alert on NEW
# (scontext, tcontext, tclass, perm) tuples — volume alerts drown in benign noise
```

⚠️ Remember the two blind spots: `dontaudit` rules ([§3](#3--first-60-seconds) —
`semodule -DB` to reveal) and permissive domains (`semanage permissive -l` — a
forgotten entry logs but never blocks, indefinitely).

## Part VII — 🧯 Troubleshooting and rollout

### 19. 📊 Troubleshooting matrix

| Symptom                                            | Evidence to collect                                             | Next action                                                                        |
| -------------------------------------------------- | --------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Service fails, SELinux suspected                   | `ausearch -m AVC -ts recent`; scoped permissive test            | The §3 ladder: labels → booleans → ports → module                                  |
| "Moved file, service can't read it"                | `tcontext` shows `admin_home_t`/`user_home_t` in a service tree | `restorecon -Rv` ([§5](#5--file-contexts-and-relabeling))                          |
| Works by hand, fails under systemd (or vice versa) | `ps -eZ` differs between the two starts                         | Domain transition / binary label ([§14](#14--systemd-interaction))                 |
| Bind refused on custom port                        | `{ name_bind }` AVC, `tclass=tcp_socket`                        | `semanage port -a` ([§7](#7--port-labels))                                         |
| Outbound connection denied from a daemon           | `{ name_connect }` AVC                                          | Boolean first (`httpd_can_network_connect*`), then port type                       |
| Strong suspicion, **no** AVCs logged               | Silence + permissive-domain test fixes it                       | `dontaudit` — `semodule -DB`, reproduce, `-B` ([§3](#3--first-60-seconds))         |
| Denials but service works fine                     | Benign/periodic AVCs                                            | Baseline; alert on new tuples only ([§18](#18--continuous-monitoring))             |
| NFS/CIFS content unreadable                        | `nfs_t`/`cifs_t` in `tcontext`                                  | `use_nfs_home_dirs`, `httpd_use_nfs`, or mount with a `context=` option            |
| Everything broke after enabling SELinux            | Files created while disabled are unlabeled                      | `fixfiles -F onboot` + reboot with `enforcing=0` ([§12](#12--modes-and-lifecycle)) |
| EL9→EL10 upgrade: service newly failing            | Service confined for the first time                             | RHEL 10 confines more services ([§14](#14--systemd-interaction)) — walk §3         |
| Container denied on a volume                       | `container_t` vs host-label `tcontext`                          | `:z`/`:Z` flags — with the relabel warning ([§16](#16--containers-vms-and-mcs))    |
| Container needs "just a bit more"                  | Denials against `container_t`                                   | `udica` policy, not `--privileged` ([§16](#16--containers-vms-and-mcs))            |
| User sessions restricted unexpectedly              | `id -Z` shows `user_u`/`staff_u`                                | Login mappings ([§15](#15--confined-users), SSH guide §25.2)                       |
| `sudo` broken for a confined admin                 | Role transition missing                                         | `staff_u` + sudoers + role policy together ([§15](#15--confined-users))            |
| Boolean fix vanished after reboot                  | `semanage boolean -l -C` empty again                            | `-P` was forgotten ([§6](#6--booleans))                                            |
| SSH login failures with correct keys               | AVCs on `ssh_home_t` / home dirs                                | SSH guide §25–25.1 (contexts, NFS booleans)                                        |

### 20. ❌ Anti-patterns

```bash
setenforce 0                          # 🛑 whole-system permissive to debug one service
sed -i 's/enforcing/disabled/' /etc/selinux/config   # 🛑 and on RHEL 9+ not even a true disable
chcon -R -t httpd_sys_content_t /srv  # 🛑 unstable fix — dies at the next relabel; semanage+restorecon
ausearch -m AVC | audit2allow -M fix && semodule -i fix.pp   # 🛑 unread — installs the exploit's permission slip
chmod -R 777 /var/www                 # 🛑 DAC vandalism that fixes no SELinux denial ever
```

- ❌ **Fixing labels with `chcon`** and wondering why it regresses →
  `semanage fcontext` + `restorecon` is the durable pair
  ([§5](#5--file-contexts-and-relabeling)).
- ❌ **One giant `local.te`** accumulating years of unreviewed allows → scoped,
  named, documented modules; audit with `semodule -l`.
- ❌ **Leaving diagnostic state behind**: permissive domains
  (`semanage permissive -l`), disabled dontaudit (`semodule -B`), runtime
  booleans without `-P` — all three are silent policy drift.
- ❌ **`--privileged` / `label=disable`** as the container default
  ([§16](#16--containers-vms-and-mcs)).
- ❌ **Confining users straight to `__default__`** before mapping your own
  break-glass account ([§15](#15--confined-users)).
- ❌ **Treating `unconfined_t` as "SELinux is working"** — it means the opposite:
  nothing is confined for that process.

### 21. 🚢 Safe policy rollout

1. 📏 **Baseline:** `semanage export`, `semodule -l`, `getenforce`, AVC noise
   profile.
2. 📜 **One logical change** — one fcontext rule, one boolean, one module.
3. 🔍 **Preview:** `restorecon -nv`, `semanage … -l -C`, read the `.te`.
4. 🚀 **Apply** via config management, not typed-in-SSH.
5. 🧪 **Verify both directions:** workload runs **and** `runcon`/negative test
   still denied.
6. 📡 **Monitor** a full workload cycle; diff `aureport -a --summary` against the
   baseline.
7. 🧹 **Sweep diagnostics:** `semanage permissive -l` empty of your entries,
   dontaudit re-enabled, `-P` on every boolean.
8. 📝 **Document:** the delta (`semanage export` diff), the module files, the
   rollback (`semodule -r`, `semanage … -d`).
9. 🌍 **Fleets:** canary → ring → estate; never the login path (confined users,
   `ssh_*` booleans) and its dependencies in one window.

## Part VIII — 📚 Quick reference

### 22. 🧰 Commands worth memorising

```bash
# 🔍 State
getenforce; sestatus
ps -eZ | grep SVC                        # domain of a process
ls -lZ PATH; id -Z
sudo semanage permissive -l              # leftover diagnostics?

# 🔖 Labels
sudo restorecon -nv PATH                 # should-be vs is (passive check; matchpathcon = legacy)
sudo restorecon -Rv PATH                 # the most common fix
sudo semanage fcontext -a -t TYPE 'PATH(/.*)?' && sudo restorecon -Rv PATH
sudo semanage fcontext -l -C             # local rules

# 🔛 Booleans / 🔌 Ports
getsebool -a | grep -i TOPIC
sudo setsebool -P BOOL on
sudo semanage port -a -t TYPE_port_t -p tcp PORT

# 📊 Denials (ausearch needs auditd; journald-only hosts: journalctl _TRANSPORT=audit)
sudo ausearch -m AVC,USER_AVC,SELINUX_ERR,USER_SELINUX_ERR -ts recent
sudo sealert -l '*'
sudo ausearch -m AVC -ts recent | audit2why
sudo semodule -DB   # reveal dontaudit …reproduce…
sudo semodule -B    # …and re-hide

# 📜 Policy
sudo ausearch -m AVC -ts recent | audit2allow -M NAME   # then READ NAME.te
sudo semodule -i NAME.pp; sudo semodule -r NAME
sesearch -A -s SRC_t -t TGT_t -c file -p read           # is it allowed?

# 🧪 Testing
runcon -t SOME_t COMMAND                 # run under a type (where entrypoints allow)
sudo semanage permissive -a DOM_t        # scoped diagnosis … -d to end it

# 💾 Delta
sudo semanage export                     # the host's whole local delta
```

### 23. 📋 Final checklist

Before declaring an SELinux change complete:

#### 🔛 Policy state

- ☐ `getenforce` says Enforcing (and `/etc/selinux/config` agrees)
- ☐ No leftover permissive domains (`semanage permissive -l`)
- ☐ dontaudit rules re-enabled (`semodule -B` ran after any `-DB`)
- ☐ Every boolean change was `-P` persistent
- ☐ Labels durable: `semanage fcontext` rules exist for every non-standard path
  (no bare `chcon`)
- ☐ Modules named, scoped, reviewed — and listed in the change record

#### 🧪 Behaviour

- ☐ The real workload ran clean under enforcing (scheduled jobs included)
- ☐ The negative is proven: a forbidden access is still denied
- ☐ Process domains verified (`ps -eZ`) — nothing silently `unconfined_t` that
  should be confined
- ☐ Login path unaffected — a fresh SSH session works (SSH guide §33)

#### 📊 Observability & closure

- ☐ AVC monitoring covers the changed domains; noise baseline updated
- ☐ Local delta exported and committed (`semanage export`)
- ☐ Rollback tested (`semodule -r`, `semanage … -d`, restorecon)
- ☐ 📝 Change documented: what, why, delta diff, who verified

### 24. 🧪 Verification status

A bare "verified" is worth nothing without its scope, so here is exactly what
was measured, what was merely executed, and what this repository cannot
establish at all.

#### 📐 Measured — the claim gate

`scripts/test_selinux_claims.sh` runs **8 rows** and asserts four things per row
against a real container of that distribution:

| Asserted                                     | Why it rots                                                              |
| -------------------------------------------- | ------------------------------------------------------------------------ |
| The policy package the distro actually ships | "SLES 15 has no policy" is copied from release notes and never rechecked |
| Which package owns `semanage`                | Stable everywhere — worth pinning so a change is noticed                 |
| Which package owns `sesearch`                | `setools-console` on EL and SUSE, plain `setools` on Debian              |
| Whether `audit2allow -C` exists              | Tracks policycoreutils >= 3.8, not a distribution                        |

Row outcomes and every measured value live in
`references/selinux-distro-matrix.md`. Two claims in the draft of this guide
were **wrong and were corrected by the measurement**: `getsebool` is not in
`policycoreutils` on any family, and `audit2allow -C` is not an EL 10 feature.

The gate carries a **false-green guard**. Before any availability answer is
believed, each row asks about a package that cannot exist. If the probe calls
that one available, the measuring instrument is broken: the row fails and its
other answers are discarded rather than reported as passes. The guard earned its
place — an earlier version of this gate reported a policycoreutils "version"
that was actually `semodule`'s usage text, because a flag that does not exist
prints usage to stdout and a naive capture stored the sentence.

#### 🧪 Executed — the command lane

`scripts/manifests/selinux.txt` runs **29 of this guide's own command lines**
inside an EL container with the policy package installed: the `semanage`
queries, `seinfo`, `sesearch`, `restorecon -nv`, `matchpathcon -V`, the
`checkmodule` + `semodule_package` build path, and `audit2allow` fed a literal
AVC record.

**28 of 29 exited clean, and none was missing.** The one that does not is
`id -Z`, and its failure is the honest kind: with SELinux disabled there is no
context to display, so it reports that and exits 1. A container cannot make that
command succeed, which is the same limitation [§16](#16--containers-vms-and-mcs)
states about `getenforce`.

A clean exit proves a command parses and runs. It does not prove the surrounding
advice is right.

⚠️ One row of this manifest was **wrong when first written**, in exactly the way
the gate probe had been: it called `semodule --version`, a flag that does not
exist. `semodule` answers it by printing its usage to stdout and exiting with
status 1. The lane caught it because a non-zero exit is recorded rather than
tolerated; a runner that only counted "did the binary exist" would have called
it fine. It now asks `rpm -q` instead.

#### 🚫 Not established here — and why

A container has no SELinux mode of its own. `getenforce` inside one reports the
**host** kernel's state; every row of this matrix measured `Disabled`, including
Alpine, which has no SELinux userspace at all. Nothing run inside a container
can change that. So none of the following is verified by this repository, and
each is documented from upstream sources rather than measured:

- **Enforcement behaviour** — that a denial actually denies, that permissive
  actually logs, that `setenforce` switches anything.
- **Relabeling** — `restorecon -Rv` changing real xattrs, `fixfiles -F onboot`,
  and the boot-time relabel pass.
- **Boolean effects** — `setsebool -P` is asserted to exist, not to unlock the
  behaviour its description claims.
- **AVC generation** — every denial shown in [§17](#17--reading-avc-denials) is
  a documented record shape, not one this repository produced.
- **`/sys/fs/selinux/disable` being gone on RHEL 9+** — a kernel property, and
  this harness has no SELinux-enforcing kernel to test it on. ⚠️ Note that
  `/sys/fs/selinux` **exists** in every container measured here, including
  Alpine — so its presence is not evidence either way.
- **The RHEL 10 newly-confined service list** ([§14](#14--systemd-interaction))
  — taken from vendor release notes.
- **`udica`, MCS category isolation, and confined-user lockout behaviour**
  ([§15](#15--confined-users), [§16](#16--containers-vms-and-mcs)) — all need an
  enforcing kernel and, for the user material, real login sessions.

If you need those verified for your estate, the honest path is a VM lane with an
enforcing kernel, not a container.

> ## 🎯 The point of all this
>
> **SELinux work is not "make the AVCs go away".**
>
> The goal is to keep every process in a domain that can do **everything its job
> requires and nothing else** — with labels that survive relabels, a local delta
> you can replay from code, and logs that tell you the moment something steps
> outside its box.

Field guide — verify version-specific behaviour against your own `sestatus` and
distribution documentation. Companion to
[`Operations_&_Security_Guide_ssh.md`](Operations_&_Security_Guide_ssh.md)
(SELinux×SSH: its §25–25.2) and
[`Trouble_Shooting_Linux.md`](Trouble_Shooting_Linux.md).
