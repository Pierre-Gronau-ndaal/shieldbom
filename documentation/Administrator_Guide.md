# ShieldBOM administrator guide

English, [Deutsch](Administrator_Guide.de.md),
[Français](Administrator_Guide.fr.md), [Español](Administrator_Guide.es.md),
[Italiano](Administrator_Guide.it.md)

This guide shows how to build, install, configure and operate ShieldBOM 0.3.5.
It covers the `shieldbom` command and the `shieldbom-server` HTTP API. It also
covers backup, recovery and the management of API keys.

For every option, default value and API field, see the
[reference](../REFERENCE.md). To scan an SBOM, see the
[user guide](User_Guide.md). To find the cause of a failure, see the
[troubleshooting guide](Troubleshooting_Guide.md).

## Safety and security messages

Read these messages before you install `shieldbom-server`. The messages apply to
all of this guide.

**NOTICE:** Unencrypted network traffic. `shieldbom-server` uses plain HTTP on
`0.0.0.0:3000`. API keys and scan reports can be read on the network. Put the
server behind a reverse proxy that terminates TLS. Block port 3000 for all other
hosts.

**NOTICE:** Open registration. Each client that can connect to the server can
create an account and an API key. The server has no rate limit and no email
verification. Let only trusted clients connect to the server.

**NOTICE:** No API to revoke keys. The server has no endpoint that revokes or
rotates an API key. To revoke a key, edit the database manually. See
[Revoke an API key](#revoke-an-api-key).

## Components

| Component          | Type         | Data                                           |
| ------------------ | ------------ | ---------------------------------------------- |
| `shieldbom`        | Command      | Local vulnerability data in `~/.shieldbom/`    |
| `shieldbom-server` | HTTP API     | SQLite file `shieldbom-server.db`              |
| `shieldbom-core`   | Rust library | None. The two programs above use this library. |

The `shieldbom` command does not need the server. The server is necessary only
for `shieldbom scan --sync`, which sends scan reports to a server.

## Platform support

The release workflow builds the `shieldbom` command for these targets:

| OS      | Architecture  | Target triple                |
| ------- | ------------- | ---------------------------- |
| Linux   | x86_64        | `x86_64-unknown-linux-gnu`   |
| Linux   | arm64         | `aarch64-unknown-linux-musl` |
| macOS   | Apple Silicon | `aarch64-apple-darwin`       |
| Windows | x86_64        | `x86_64-pc-windows-msvc`     |

CI runs the tests on `ubuntu-latest` only. Other targets build from source where
Rust and a C compiler are available. These targets are not tested.

The `db` commands and offline scans find the local data through the `HOME`
environment variable. If `HOME` is not set, these commands fail. On Windows, set
`HOME` before you use them.

## Deployment

### Prerequisites

- Git.
- A Rust toolchain with Cargo. CI uses the current stable toolchain. The
  workspace does not declare a minimum supported Rust version.
- A C compiler. The bundled SQLite and the `ring` TLS provider contain C code.
- On Linux, `readelf` from GNU binutils, for the hardening check.

### Build the command from source

1. Get the source code:

   ```bash
   git clone https://github.com/Pierre-Gronau-ndaal/shieldbom.git
   cd shieldbom
   ```

2. Build the `shieldbom` command:

   ```bash
   cargo build --release --locked -p shieldbom
   ```

3. Make sure that the binary starts:

   ```bash
   ./target/release/shieldbom --version
   ```

4. Make sure that the output is `shieldbom 0.3.5`.

5. Optional: install the binary in `$HOME/.cargo/bin`:

   ```bash
   cargo install --locked --path crates/shieldbom-cli
   ```

### Build the server from source

The release archives do not contain the server. Build the server from source.

1. In the source directory, build the server:

   ```bash
   cargo build --release --locked -p shieldbom-server
   ```

2. Copy `target/release/shieldbom-server` to the server host.

### Release archives

The workflow `.github/workflows/release.yml` starts when you push a `v*` tag. It
builds one archive for each target in [Platform support](#platform-support).
Each archive contains only the `shieldbom` binary.

The workflow does not publish checksums or signatures. This fork publishes no
GitHub releases. Thus, build from source, or get the archives from a release
that you control.

### Hardening of the binaries

The release build has these settings:

| Setting                    | Source                        | Result                                         |
| -------------------------- | ----------------------------- | ---------------------------------------------- |
| mimalloc, `secure` mode    | `Cargo.toml`, both `main.rs`  | Guard pages and encrypted free lists           |
| `panic = "abort"`          | `[profile.release]`           | A panic stops the process                      |
| `overflow-checks = true`   | `[profile.release]`           | An integer overflow causes a panic             |
| `relro-level=full`         | `.cargo/config.toml`          | Full RELRO on all Linux targets                |
| `-z noexecstack`           | `.cargo/config.toml`          | Non-executable stack (NX) on all Linux targets |
| `-static-pie`              | `.cargo/config.toml`          | PIE on the musl targets                        |
| `-fstack-protector-strong` | `.cargo/config.toml`, `[env]` | Stack canaries in the C code on Linux targets  |

The flags apply only when Cargo builds for a Linux target triple. Make sure that
each Linux binary has the hardening before you deploy it:

1. Run the check on the binaries:

   ```bash
   bash scripts/verify_elf_hardening.sh --no-emoji \
     target/release/shieldbom target/release/shieldbom-server
   ```

2. Make sure that the exit code is 0. Exit code 1 means that PIE, Full RELRO or
   NX is missing. Exit code 2 means that `readelf` is missing.

3. If the exit code is not 0, do not deploy the binary.

For the options of the script, see
[verify_elf_hardening.README.md](../scripts/verify_elf_hardening.README.md).

## Configuration reference

This section gives a summary. For the complete lists, see the
[reference](../REFERENCE.md).

### Environment variables

| Variable                | Used by                         | Purpose                                         |
| ----------------------- | ------------------------------- | ----------------------------------------------- |
| `SHIELDBOM_API_KEY`     | `scan --sync`                   | Default for `--api-key`                         |
| `SHIELDBOM_SERVER_URL`  | `scan --sync`                   | Default for `--server`                          |
| `SHIELDBOM_NVD_API_KEY` | `scan`                          | NVD API key. Decreases the delay between calls. |
| `HOME`                  | `scan --offline`, `db`          | Parent directory of `.shieldbom/vuln.db`        |
| `RUST_LOG`              | `shieldbom`, `shieldbom-server` | Log filter, for example `info` or `debug`       |

### Server settings

`shieldbom-server` has no command-line options and reads no configuration file.
The file `crates/shieldbom-server/src/main.rs` sets these values:

| Setting        | Value                                                  |
| -------------- | ------------------------------------------------------ |
| Listen address | `0.0.0.0:3000`, plain HTTP                             |
| Database       | `shieldbom-server.db` in the current working directory |
| Request body   | At most 2 MiB. A larger body gives HTTP 413.           |
| Logging        | `RUST_LOG`, output to stdout                           |

To change the address or the port, you must change the source code.

### Configuration files

`shieldbom init` writes `shieldbom.toml`. In version 0.3.5, `shieldbom` does not
read this file. All settings come from options and environment variables.

### Default server of the command

The default value of `--server` is `https://api.shieldbom.com`. This host is not
part of this repository.

> **NOTICE:** Data sent to an external host. If you do not set `--server` or
> `SHIELDBOM_SERVER_URL`, `scan --sync` sends the full report to
> `https://api.shieldbom.com`. Set `SHIELDBOM_SERVER_URL` to the URL of your own
> server on each host that uses `--sync`.

## Run the server

### Prerequisites for the server

- The `shieldbom-server` binary. See
  [Build the server from source](#build-the-server-from-source).
- A directory for the database. The service user must have write access to it.
- A reverse proxy that terminates TLS, for example nginx.
- A firewall that blocks TCP port 3000 for all hosts other than the proxy.

### Start the server

The server creates `shieldbom-server.db` in the current working directory. Thus,
the working directory sets the location of the database.

1. Go to the data directory:

   ```bash
   cd /var/lib/shieldbom-server
   ```

2. Start the server with the log level `info`:

   ```bash
   RUST_LOG=info /usr/local/bin/shieldbom-server
   ```

3. Make sure that the log shows `ShieldBOM server listening on 0.0.0.0:3000`.

4. In a second terminal, examine the health endpoint:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

5. Make sure that the output is `ok`.

The server has no graceful shutdown. To stop the server, send `SIGINT` or
`SIGTERM`.

### Run the server as a systemd service

This unit is an example. The project does not test it. `StateDirectory` creates
`/var/lib/shieldbom-server`, and `WorkingDirectory` puts the database there.

```ini
[Unit]
Description=ShieldBOM server
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/shieldbom-server
Environment=RUST_LOG=info
DynamicUser=yes
StateDirectory=shieldbom-server
WorkingDirectory=/var/lib/shieldbom-server
UMask=0077
Restart=on-failure
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes

[Install]
WantedBy=multi-user.target
```

`Restart=on-failure` is important. The release build stops the process on a
panic (`panic = "abort"`). Without a restart rule, the server stays stopped.

### Put the server behind a TLS reverse proxy

The server binds to all interfaces. You cannot change this without a change to
the source code. Thus, the firewall and the proxy must protect it.

This nginx example shows a proxy configuration for the steps below. Change the
host name, the certificate paths and the allowed network.

```nginx
server {
    listen 443 ssl;
    server_name shieldbom.example.com;
    ssl_certificate     /etc/ssl/shieldbom/fullchain.pem;
    ssl_certificate_key /etc/ssl/shieldbom/privkey.pem;
    client_max_body_size 2m;

    location = /api/v1/auth/register {
        allow 192.0.2.0/24;
        deny  all;
        proxy_pass http://127.0.0.1:3000;
    }

    location / {
        proxy_pass http://127.0.0.1:3000;
    }
}
```

1. Configure the firewall to block TCP port 3000 for all hosts other than the
   proxy.

2. Configure the proxy to terminate TLS and to send requests to port 3000.

3. Set the maximum request body in the proxy to 2 MiB or less. The server
   refuses larger bodies.

4. Optional: limit the access to `POST /api/v1/auth/register` in the proxy. For
   example, let only the network of the administrators use it.

5. From a client, examine the health endpoint through the proxy:

   ```bash
   curl https://shieldbom.example.com/health
   ```

6. Make sure that the output is `ok`.

7. From a host that is not the proxy, make sure that a connection to port 3000
   fails.

## Day-to-day operations

### Read the logs

Both programs write logs to stdout through `tracing`. `RUST_LOG` sets the
filter. If `RUST_LOG` is not set, only errors are written.

| `RUST_LOG` | Result                                           |
| ---------- | ------------------------------------------------ |
| not set    | Errors only. The server writes no start message. |
| `info`     | Also the start message of the server             |
| `debug`    | More details, also from the libraries            |

The server does not write one log line for each request. To record requests, use
the access log of the reverse proxy.

If the server runs as a systemd service, read the log with this command:

```bash
journalctl -u shieldbom-server.service
```

### Monitor the server

1. Send a request to the health endpoint:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

2. Make sure that the output is `ok` and that the HTTP status is 200.

3. If the request fails, read the log and start the server again.

The server uses one SQLite connection for all requests. The server processes the
requests one after the other. A slow request delays all other requests.

### Update the offline vulnerability data

Offline scans use the local file `~/.shieldbom/vuln.db`. An offline scan gives a
warning when the data is 7 days old or older. It stops with exit code 2 when the
data is 30 days old or older, unless you use `--allow-stale`.

Do these steps on a host with a network connection to `api.osv.dev`:

1. Download the vulnerability data:

   ```bash
   shieldbom db update
   ```

2. Show the status of the local data:

   ```bash
   shieldbom db info
   ```

3. Make sure that the line `Last updated:` shows the current date.

`db update` writes the date of the update also if some queries fail. Read the
errors on stderr after each update. For a schedule, run `db update` at least one
time each week.

### Move the vulnerability data to an isolated host

1. On the connected host, export the data:

   ```bash
   shieldbom db export vuln-db.sqlite
   ```

2. Copy `vuln-db.sqlite` to the isolated host.

3. On the isolated host, import the file:

   > **NOTICE:** Data replacement. The import replaces `~/.shieldbom/vuln.db`.
   > Export the current data first if you must keep it.

   ```bash
   shieldbom db import vuln-db.sqlite
   ```

4. Make sure that the output shows `Database imported successfully.`

## Backup and recovery

### Data to back up

| Data                     | Location                                      | Content                                |
| ------------------------ | --------------------------------------------- | -------------------------------------- |
| Server database          | `shieldbom-server.db` in the server directory | Accounts, API key hashes, scan reports |
| Local vulnerability data | `~/.shieldbom/vuln.db` of each user           | Data from `db update` or `db import`   |

The server database is the only copy of the accounts and the scan reports. You
can download the local vulnerability data again with `db update`.

### Back up the server database

The `sqlite3` command makes a consistent copy while the server runs.

1. Go to the data directory:

   ```bash
   cd /var/lib/shieldbom-server
   ```

2. Make a copy of the database:

   ```bash
   sqlite3 shieldbom-server.db ".backup 'shieldbom-server.backup.db'"
   ```

3. Examine the copy:

   ```bash
   sqlite3 shieldbom-server.backup.db "PRAGMA integrity_check;"
   ```

4. Make sure that the output is `ok`.

5. Move the copy to the backup storage.

> **NOTICE:** Sensitive data in the backup. The backup contains the email
> addresses, the hashes of the API keys and all scan reports. Keep the backup
> with the same access control as the server. Encrypt the backup storage.

Do not copy the database file with `cp` while the server runs. The copy can be
inconsistent.

### Restore the server database

> **NOTICE:** Data loss. The restore replaces all accounts, API keys and scans
> with the content of the backup. Data written after the backup is lost. Make a
> copy of the current database before you start.

1. Stop the server:

   ```bash
   systemctl stop shieldbom-server.service
   ```

2. Make a copy of the current database:

   ```bash
   cp /var/lib/shieldbom-server/shieldbom-server.db /root/shieldbom-server.old.db
   ```

3. Copy the backup to the data directory:

   ```bash
   cp shieldbom-server.backup.db /var/lib/shieldbom-server/shieldbom-server.db
   ```

4. Start the server:

   ```bash
   systemctl start shieldbom-server.service
   ```

5. Make sure that `GET /health` gives `ok`.

6. Make sure that a known API key can list its scans with `GET /api/v1/scans`.

The server has no schema migration. Restore only a backup from the same version
of ShieldBOM.

### Back up the local vulnerability data

1. Export the data:

   ```bash
   shieldbom db export vuln-db-backup.sqlite
   ```

2. To restore the data, import the file:

   ```bash
   shieldbom db import vuln-db-backup.sqlite
   ```

If you have no backup, run `shieldbom db update` to download the data again.

## Secret management

### Server API keys

The endpoint `POST /api/v1/auth/register` creates an account and one API key.
The endpoint needs no authentication.

- The key has the form `sk_live_` followed by 40 hexadecimal characters. The key
  comes from a cryptographically secure random number generator.
- The server shows the key one time only, in the response to the registration.
- The server keeps only the SHA-256 hash of the key and the first 15 characters
  (`key_prefix`). The server cannot show a key again.
- Each email address can register one time only. The API cannot give a second
  key to an account.

If a user loses the key, nobody can recover the key. The API has no function to
issue a replacement key.

### Revoke an API key

The table `api_keys` has the column `revoked_at`. The server refuses a key when
this column has a value. No endpoint and no command writes this column. Thus,
you must write the column with `sqlite3`.

> **NOTICE:** Loss of access. Nobody can use a revoked key again, and the API
> cannot issue a new key for the same account. Back up the database before you
> start. See [Back up the server database](#back-up-the-server-database).

1. Go to the data directory:

   ```bash
   cd /var/lib/shieldbom-server
   ```

2. Find the key of the account:

   ```bash
   sqlite3 shieldbom-server.db \
     "SELECT k.id, k.key_prefix, k.revoked_at FROM api_keys k
      JOIN accounts a ON a.id = k.account_id
      WHERE a.email = 'user@example.com';"
   ```

3. Write the revocation time for the key ID from step 2:

   ```bash
   sqlite3 shieldbom-server.db \
     "UPDATE api_keys SET revoked_at = datetime('now')
      WHERE id = 'key_00000000-0000-0000-0000-000000000000';"
   ```

4. Send a request with the revoked key to `GET /api/v1/scans`.

5. Make sure that the server gives HTTP 401 with `invalid or revoked API key`.

The change has an effect at the next request. A restart of the server is not
necessary.

### Keys of the command

| Secret         | Variable                | Purpose                          |
| -------------- | ----------------------- | -------------------------------- |
| Server API key | `SHIELDBOM_API_KEY`     | Authentication for `scan --sync` |
| NVD API key    | `SHIELDBOM_NVD_API_KEY` | Faster NVD queries during `scan` |

Follow these rules for the two keys:

- Set the keys as environment variables or as secrets of the CI system. Do not
  write the keys in `shieldbom.toml`, in scripts or in the repository.
- Do not use `--api-key` on a shared host. Other users can read the command line
  in the process list.
- The command sends the server API key in the `Authorization` header. Use an
  `https://` URL in `--server` or `SHIELDBOM_SERVER_URL`.
- The command sends the NVD API key only to `services.nvd.nist.gov`. An empty or
  invalid value gives a warning, and the command does not send it.

## Known limits

| Limit                                                        | Effect for the operator                           |
| ------------------------------------------------------------ | ------------------------------------------------- |
| Address, port and database path are fixed in the source code | Use a firewall, a proxy and the working directory |
| Plain HTTP only                                              | Use a TLS reverse proxy                           |
| Open registration, no rate limit                             | Limit the access in the proxy or the firewall     |
| No API to revoke or rotate keys                              | Revoke keys manually with `sqlite3`               |
| No schema migration                                          | Restore backups only into the same version        |
| One database connection for all requests                     | The server processes requests one after the other |
| A panic stops the server process                             | Use a service manager that restarts the server    |
| No release archive for the server                            | Build the server from source                      |
| `scan --db` is not read                                      | Offline scans always use `~/.shieldbom/vuln.db`   |

For the complete list of risks, see
[Risks and technical debt](arc42/en/11-risks-and-technical-debt.md).

## References

Documents in this repository:

- [Reference](../REFERENCE.md): all commands, options, environment variables and
  API fields.
- [User guide](User_Guide.md): scans, reports and CI use.
- [Troubleshooting guide](Troubleshooting_Guide.md): causes and corrections of
  failures.
- [Deployment view](arc42/en/07-deployment-view.md): build, release and
  operation in the architecture documentation.
- [Cross-cutting concepts](arc42/en/08-cross-cutting-concepts.md): security,
  logging and error handling.
- [SECURITY.md](../SECURITY.md): how to report a vulnerability.

External sources:

- [The Cargo book: `cargo build` and `cargo install`](https://doc.rust-lang.org/cargo/)
- [rustc code generation options: `relro-level` and `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [mimalloc: the allocator and its secure mode](https://github.com/microsoft/mimalloc)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [axum: the HTTP framework of the server](https://docs.rs/axum/latest/axum/)
- [tracing-subscriber: the `EnvFilter` syntax of `RUST_LOG`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [SQLite: the `sqlite3` command and `.backup`](https://sqlite.org/cli.html)
- [SQLite: `PRAGMA integrity_check`](https://sqlite.org/pragma.html#pragma_integrity_check)
- [systemd: `systemd.service`](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html)
- [systemd: `systemd.exec`](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html)
- [systemd: `journalctl`](https://www.freedesktop.org/software/systemd/man/latest/journalctl.html)
- [nginx: the proxy module](https://nginx.org/en/docs/http/ngx_http_proxy_module.html)
- [nginx: `client_max_body_size`](https://nginx.org/en/docs/http/ngx_http_core_module.html#client_max_body_size)
- [nginx: `allow` and `deny`](https://nginx.org/en/docs/http/ngx_http_access_module.html)
- [curl: the manual](https://curl.se/docs/manpage.html)
- [OSV.dev: the API](https://google.github.io/osv.dev/api/)
- [NVD: the CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NIST FIPS 180-4: the SHA-256 hash function](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)
- [ASD-STE100: Simplified Technical English](https://www.asd-ste100.org/)
