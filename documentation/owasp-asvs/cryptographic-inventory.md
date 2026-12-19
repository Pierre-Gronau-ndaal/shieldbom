# Cryptographic Inventory

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.

> OWASP ASVS 5.0.0 V11.1 — Cryptographic Inventory and Documentation. Last
> updated: 2026-12-16T05:00:00Z · Owner: bomscan maintainers · Source state:
> commit `d22ef42`, `Cargo.lock` of that commit.

This inventory lists every place where bomscan 0.3.9 uses cryptography or
cryptographic randomness. It is derived from the source code and `Cargo.lock`,
not from documentation. bomscan itself implements no cryptographic algorithm; it
uses the crates named below.

## 1. Cryptographic assets (V11.1.2)

| Asset                        | Algorithm / suite                                                                                                                                                                                | Key size / params                                                                                                                                             | Purpose                                                                                                | Where it MAY be used                                                       | Where it MUST NOT be used                                                                                | Data types protected                                                                                | Rotation                                                      | Source / library                                                                                                        | Owner          |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- | -------------- |
| Outbound TLS client (CLI)    | TLS 1.3: `TLS13_AES_256_GCM_SHA384`, `TLS13_AES_128_GCM_SHA256`, `TLS13_CHACHA20_POLY1305_SHA256`; TLS 1.2 (feature `tls12` on): `ECDHE_ECDSA` and `ECDHE_RSA` with AES-GCM or ChaCha20-Poly1305 | Key exchange X25519, secp256r1, secp384r1; no RSA key exchange; certificate signatures ECDSA P-256/P-384, Ed25519, RSA PKCS#1 v1.5 and PSS (2048 to 8192 bit) | Confidentiality and server authentication for OSV.dev, NVD, CISA KEV, `db update` and `--sync` uploads | Every outbound HTTPS request built by `bomscan_core::http::client_builder` | Not for the server's own listener (it has none); not for any request built without `client_builder`      | PURLs, CPEs and versions of the scanned SBOM, the NVD API key, the server API key, uploaded reports | Ephemeral per connection                                      | rustls 0.23.49 with *ring* 0.17.14 provider (`crates/bomscan-core/src/http.rs`)                                         | Maintainers    |
| Trust anchors                | Mozilla CA root set                                                                                                                                                                              | As issued by each CA                                                                                                                                          | Verify the certificates of the HTTPS services above                                                    | Server authentication for outbound TLS only                                | Not for code signing; the OS trust store is never used                                                   | —                                                                                                   | Updated with each `webpki-root-certs` release in `Cargo.lock` | webpki-root-certs 1.0.12                                                                                                | Maintainers    |
| Server API key (secret)      | 20 random bytes, hex-encoded, prefix `sk_live_`                                                                                                                                                  | 160 bits of entropy                                                                                                                                           | Bearer credential for `/api/v1/scans*`                                                                 | `Authorization: Bearer` header to the bomscan server, `BOMSCAN_API_KEY`    | Not in URLs, logs or command lines (FIND-16 in the threat model notes that `--api-key` still accepts it) | Access to one account's stored scans                                                                | None: no expiry, no rotation, no revocation path in code      | `rand::fill` (rand 0.10.5, ChaCha-based thread RNG seeded through getrandom 0.4.2) in `crates/bomscan-server/src/db.rs` | Account holder |
| Server API key verifier      | SHA-256 (FIPS 180-4), hex                                                                                                                                                                        | 256-bit digest, unsalted                                                                                                                                      | Store and look up API keys without storing the secret                                                  | `api_keys.key_hash` comparison in `verify_api_key`                         | Not for passwords or other low-entropy secrets                                                           | API keys at rest                                                                                    | Follows the key (none)                                        | sha2 0.11.3 (`hash_key`), known-answer tests in `db.rs`                                                                 | Maintainers    |
| API key prefix               | First 15 characters of the key (`sk_live_` plus 7 hex)                                                                                                                                           | 28 bits of the secret                                                                                                                                         | Display and identification of a key                                                                    | Stored in `api_keys.key_prefix` and returned at registration               | Not as a credential                                                                                      | —                                                                                                   | Follows the key                                               | `crates/bomscan-server/src/db.rs`                                                                                       | Maintainers    |
| Account and scan identifiers | UUID version 4                                                                                                                                                                                   | 122 random bits                                                                                                                                               | Unguessable ids for accounts, keys and scans                                                           | Database primary keys, `GET /api/v1/scans/{id}`                            | Not as an authentication secret (access is checked against the account)                                  | —                                                                                                   | —                                                             | uuid 1.29.3 (feature `v4`, getrandom 0.4.2)                                                                             | Maintainers    |
| NVD API key                  | Opaque secret issued by NIST                                                                                                                                                                     | Not defined by bomscan                                                                                                                                        | Higher NVD rate limit                                                                                  | `apiKey` request header to `services.nvd.nist.gov` only, marked sensitive  | Not in logs, reports or other hosts                                                                      | —                                                                                                   | Per NIST policy                                               | Environment variable `BOMSCAN_NVD_API_KEY` (`crates/bomscan-core/src/vuln/nvd.rs`)                                      | Operator       |
| SBOM component hashes        | As declared in the SBOM (for example SHA-1, SHA-256, MD5)                                                                                                                                        | —                                                                                                                                                             | Parsed and carried as data                                                                             | Report content                                                             | Not used for any integrity decision; bomscan does not verify them                                        | —                                                                                                   | —                                                             | `crates/bomscan-core/src/parser/spdx.rs`                                                                                | SBOM author    |
| CSAF advisory sidecars       | SHA-256, SHA-512, SHA3-512, BLAKE3-512, SHAKE256-512                                                                                                                                             | —                                                                                                                                                             | Integrity of the files in `csaf/`                                                                      | Verification by consumers of the advisories                                | Not produced or checked by bomscan code                                                                  | CSAF JSON documents                                                                                 | Regenerated with each advisory change                         | Tooling outside the workspace crates                                                                                    | Maintainers    |
| Release binary sidecars      | SHA-256, SHA-512, SHA3-512, BLAKE3-512, SHAKE256-512                                                                                                                                             | —                                                                                                                                                             | Integrity of the raw binaries of a GitLab release                                                      | Verification by users (`sha256sum -c`, `shasum -a 256 -c`)                 | Not produced or checked by bomscan code                                                                  | `bomscan` release binaries, `bomscan-<version>-SHA256SUMS.txt`, `release/SHA256SUMS`                | Generated for each release                                    | `release/` tooling                                                                                                      | Maintainers    |
| Dependency checksums         | SHA-256                                                                                                                                                                                          | —                                                                                                                                                             | Integrity of crates downloaded by Cargo                                                                | `cargo` builds with `Cargo.lock`                                           | —                                                                                                        | Third-party source code                                                                             | With each lock file update                                    | `Cargo.lock` `checksum` fields                                                                                          | Maintainers    |

The server listener (`0.0.0.0:3000`) uses no cryptography: it serves plain HTTP.
The GitLab releases (from 0.3.6) publish five checksum sidecars and a SHA-256
list for each binary, but no signatures. The archives of the workflow
`release.yml` on the GitHub mirror have no checksums or signatures. The plain
HTTP listener and these archives are open findings in the threat model (FIND-07,
FIND-13).

`mimalloc` is built with its `secure` feature (encrypted free lists, guard
pages). This is heap hardening with internal random values, not a cryptographic
asset, and is listed here only for completeness.

## 2. Certificates

bomscan owns no certificate and no private key. It only verifies the
certificates of the services it calls.

| Subject / SAN                             | Issuer                                                       | Sig algorithm               | Valid until                     | Purpose                 | Rotation                                                                     |
| ----------------------------------------- | ------------------------------------------------------------ | --------------------------- | ------------------------------- | ----------------------- | ---------------------------------------------------------------------------- |
| `api.osv.dev`                             | Public CA in the Mozilla root set                            | As presented by the service | Managed by the service operator | OSV.dev queries         | Service operator                                                             |
| `services.nvd.nist.gov`                   | Public CA in the Mozilla root set                            | As presented by the service | Managed by the service operator | NVD CVE API 2.0 queries | Service operator                                                             |
| `www.cisa.gov`                            | Public CA in the Mozilla root set                            | As presented by the service | Managed by the service operator | CISA KEV download       | Service operator                                                             |
| Host in `--server` / `BOMSCAN_SERVER_URL` | Public CA in the Mozilla root set (only for `https://` URLs) | As presented by the server  | Managed by the server operator  | `--sync` upload         | Server operator; for the bundled `bomscan-server` none exists, it has no TLS |

## 3. Key-management policy (V11.1.1)

- Standard: NIST SP 800-57 Part 1 is the reference for the lifecycle below.
  bomscan implements only part of it; the gaps are stated.
- Generation: server API keys come from `rand::fill` (cryptographically secure
  thread RNG). TLS session keys are generated by rustls per connection.
- Distribution: the API key is returned once in the registration response. On
  the bundled server this response travels over plain HTTP (gap, FIND-07).
- Storage: the server stores only the SHA-256 digest and a 15-character prefix.
  A fast unsalted hash is acceptable because the secret has 160 bits of entropy.
  Clients keep the key in `BOMSCAN_API_KEY`.
- Rotation, revocation and destruction: not implemented. `api_keys.revoked_at`
  exists and is honored by the lookup, but no code sets it (gap, FIND-09).
- Sharing limits: each API key belongs to one account. An account shared by a
  team shares one key across several people, which exceeds the V11.1.1 limit;
  operators should give each user or pipeline its own account until per-user
  keys exist.
- Passwords: bomscan has no passwords, so Argon2id is not used.

## 4. Cryptographic discovery (V11.1.3)

- Method: search of the workspace sources and manifests for crypto crates and
  calls (`sha2`, `Sha256`, `rand`, `ring`, `rustls`, `webpki`, `uuid`, `hmac`,
  `aes`, `chacha`, `blake3`, `sha3`, `checksum`, `signature`), and review of the
  rustls *ring* provider source for the negotiated suites, key exchange groups
  and signature algorithms.
- Coverage: `crates/bomscan-core`, `crates/bomscan-cli`,
  `crates/bomscan-server`, workspace `Cargo.toml`, `Cargo.lock`,
  `.github/workflows/release.yml`. Encryption: TLS only. Hashing: SHA-256 for
  API keys. Signing: none in bomscan code.
- Last run: 2026-12-16 at commit `d22ef42`. Repeat on every change to
  `Cargo.toml`, `Cargo.lock` or `crates/bomscan-core/src/http.rs`.

## 5. Post-quantum migration plan (V11.1.4)

- Quantum-vulnerable assets: the TLS key exchange (X25519, secp256r1, secp384r1)
  and the certificate signatures (ECDSA, Ed25519, RSA) used for outbound HTTPS.
  The API key itself has 160 random bits, so a quantum search (Grover's
  algorithm) would still need about 2^80 operations; raising the key to 32
  random bytes restores a 128-bit margin. SHA-256 as the digest needs no change.
- Current blocker: the *ring* provider offers no post-quantum key exchange. The
  code comment in `crates/bomscan-core/src/http.rs` records this choice:
  `X25519MLKEM768` needs the aws-lc-rs provider, which was avoided to keep the
  static musl release free of the aws-lc C build.
- Target: hybrid `X25519MLKEM768` key exchange for all outbound TLS, through the
  aws-lc-rs provider or a *ring*-compatible provider once one supports ML-KEM.
  Certificate signatures follow the Web PKI and change when the CAs and services
  move to ML-DSA.
- Trigger: the first of (a) a pure-Rust or *ring* ML-KEM provider for rustls,
  (b) a successful aws-lc-rs build for all four release targets, including
  `aarch64-unknown-linux-musl`, or (c) a policy requirement for
  quantum-resistant transport.
- Also required before any PQC change: TLS for the bundled server (FIND-07),
  because today that link has no cryptographic protection at all.

## Deviations from the ndaal baseline

| Baseline                              | bomscan state                                                                                   | Reference              |
| ------------------------------------- | ----------------------------------------------------------------------------------------------- | ---------------------- |
| TLS 1.3 only, Rustls                  | Rustls is used, but TLS 1.2 is also enabled (`rustls` feature `tls12`) for outbound connections | Workspace `Cargo.toml` |
| ECC / PFS suites, no RSA key exchange | Met: all suites use ECDHE; RSA appears only as a certificate signature                          | rustls *ring* provider |
| Post-quantum readiness                | Not met: no hybrid ML-KEM key exchange                                                          | Section 5              |
| TLS for every network service         | Not met: `bomscan-server` serves plain HTTP                                                     | FIND-07                |
| Argon2id for passwords                | Not applicable: no passwords                                                                    | Section 3              |
| Five-hash integrity sidecars          | Present for CSAF advisories and GitLab release binaries; absent for the GitHub mirror archives  | FIND-13                |

## References

- [OWASP ASVS 5.0.0](https://owasp.org/www-project-application-security-verification-standard/)
- [NIST SP 800-57 Part 1 Rev. 5: Recommendation for Key Management](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final)
- [FIPS 180-4: Secure Hash Standard](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)
- [FIPS 203: Module-Lattice-Based Key-Encapsulation Mechanism (ML-KEM)](https://csrc.nist.gov/pubs/fips/203/final)
- [RFC 8446: TLS 1.3](https://www.rfc-editor.org/rfc/rfc8446)
- [rustls documentation](https://docs.rs/rustls/)
- [rand documentation](https://docs.rs/rand/)
- [Traffic Light Protocol 2.0 (FIRST)](https://www.first.org/tlp/)
- [STRIDE-A threat model](../threat-model/stride.md)
- [Validation architecture](validation-architecture.md)

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
