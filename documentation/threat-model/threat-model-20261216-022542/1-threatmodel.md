# Threat Model

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.

## Data Flow Diagram

```mermaid
%%{init: {'theme': 'base', 'themeVariables': { 'background': '#ffffff', 'primaryColor': '#ffffff', 'lineColor': '#666666' }}}%%
flowchart LR
    classDef process fill:#6baed6,stroke:#2171b5,stroke-width:2px,color:#000000
    classDef external fill:#fdae61,stroke:#d94701,stroke-width:2px,color:#000000
    classDef datastore fill:#74c476,stroke:#238b45,stroke-width:2px,color:#000000

    Operator["Operator"]:::external
    EndUser["EndUser"]:::external
    OSVAPI["OSVAPI"]:::external
    NVDAPI["NVDAPI"]:::external
    CISAKEV["CISAKEV"]:::external

    subgraph OperatorHost["Operator host or CI runner"]
        BomscanCLI(("BomscanCLI")):::process
        SbomFile[("SbomFile")]:::datastore
        VulnDB[("VulnDB")]:::datastore
        ReportFiles[("ReportFiles")]:::datastore
    end

    subgraph ServerHost["Server host"]
        BomscanServer(("BomscanServer")):::process
        BomscanServerDB[("BomscanServerDB")]:::datastore
    end

    subgraph GitHubActions["GitHub Actions"]
        ReleaseWorkflow(("ReleaseWorkflow")):::process
    end

    Operator <-->|"DF01: arguments, env vars, console output"| BomscanCLI
    SbomFile -->|"DF02: SBOM text"| BomscanCLI
    BomscanCLI <-->|"DF03: SQLite lookups, import, export"| VulnDB
    BomscanCLI -->|"DF04: reports, badge, CI files"| ReportFiles
    BomscanCLI <-->|"DF05: HTTPS PURL queries"| OSVAPI
    BomscanCLI <-->|"DF06: HTTPS CVE queries"| NVDAPI
    BomscanCLI <-->|"DF07: HTTPS KEV download"| CISAKEV
    BomscanCLI <-->|"DF08: scan upload with Bearer key"| BomscanServer
    EndUser <-->|"DF09: HTTP register, list, read"| BomscanServer
    BomscanServer <-->|"DF10: SQLite"| BomscanServerDB
    ReleaseWorkflow -->|"DF11: release archives"| Operator

    style OperatorHost fill:none,stroke:#e31a1c,stroke-width:3px,stroke-dasharray: 5 5
    style ServerHost fill:none,stroke:#e31a1c,stroke-width:3px,stroke-dasharray: 5 5
    style GitHubActions fill:none,stroke:#e31a1c,stroke-width:3px,stroke-dasharray: 5 5

    linkStyle default stroke:#666666,stroke-width:2px
```

## Element Table

| Element         | Type                | TMT Category          | Description                                        | Trust Boundary             |
| --------------- | ------------------- | --------------------- | -------------------------------------------------- | -------------------------- |
| Operator        | External Interactor | SE.EI.TMCore.User     | Person or CI job that runs `bomscan`               | — (outside all boundaries) |
| EndUser         | External Interactor | SE.EI.TMCore.User     | Any HTTP client of `bomscan-server`                | — (outside all boundaries) |
| BomscanCLI      | Process             | SE.P.TMCore.NonMS     | `bomscan` binary with `bomscan-core`               | OperatorHost               |
| SbomFile        | Data Store          | SE.DS.TMCore.FS       | SBOM file passed to `scan` or `validate`           | OperatorHost               |
| VulnDB          | Data Store          | SE.DS.TMCore.SQL      | `$HOME/.bomscan/vuln.db`                           | OperatorHost               |
| ReportFiles     | Data Store          | SE.DS.TMCore.FS       | Reports, SVG badge, `init` CI files                | OperatorHost               |
| BomscanServer   | Process             | SE.P.TMCore.WebSvc    | axum API on `0.0.0.0:3000`                         | ServerHost                 |
| BomscanServerDB | Data Store          | SE.DS.TMCore.SQL      | `bomscan-server.db` in the working directory       | ServerHost                 |
| ReleaseWorkflow | Process             | SE.P.TMCore.OSProcess | `.github/workflows/release.yml`                    | GitHubActions              |
| OSVAPI          | External Interactor | SE.EI.TMCore.WebSvc   | `https://api.osv.dev/v1/query`                     | — (outside all boundaries) |
| NVDAPI          | External Interactor | SE.EI.TMCore.WebSvc   | `https://services.nvd.nist.gov/rest/json/cves/2.0` | — (outside all boundaries) |
| CISAKEV         | External Interactor | SE.EI.TMCore.WebSvc   | KEV JSON feed on `www.cisa.gov`                    | — (outside all boundaries) |

## Data Flow Table

| ID   | Source          | Target          | Protocol                                          | Description                                                                                                         |
| ---- | --------------- | --------------- | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| DF01 | Operator        | BomscanCLI      | Process arguments, environment, stdout and stderr | Subcommands and flags, `BOMSCAN_API_KEY`, `BOMSCAN_SERVER_URL`, `BOMSCAN_NVD_API_KEY`; console output and exit code |
| DF02 | SbomFile        | BomscanCLI      | File read                                         | `std::fs::metadata` then `read_to_string` in `parse_sbom`                                                           |
| DF03 | BomscanCLI      | VulnDB          | SQLite file I/O, file copy                        | Offline lookups, `db update` inserts, `db import` and `db export` copies                                            |
| DF04 | BomscanCLI      | ReportFiles     | stdout, file write                                | Rendered report, `--badge` SVG, `init` workflow and `bomscan.toml`                                                  |
| DF05 | BomscanCLI      | OSVAPI          | HTTPS (rustls)                                    | `POST /v1/query` with PURL and version; also used by `db update`                                                    |
| DF06 | BomscanCLI      | NVDAPI          | HTTPS (rustls)                                    | `GET /rest/json/cves/2.0` by CPE or keyword; optional `apiKey` header                                               |
| DF07 | BomscanCLI      | CISAKEV         | HTTPS (rustls)                                    | `GET` of `known_exploited_vulnerabilities.json`                                                                     |
| DF08 | BomscanCLI      | BomscanServer   | HTTPS or HTTP, as given in `--server`             | `POST /api/v1/scans` with `Authorization: Bearer` and the full report                                               |
| DF09 | EndUser         | BomscanServer   | HTTP on port 3000                                 | `GET /health`, `POST /api/v1/auth/register`, `POST`/`GET /api/v1/scans`, `GET /api/v1/scans/{id}`                   |
| DF10 | BomscanServer   | BomscanServerDB | SQLite file I/O                                   | Parameterized SQL through one `Mutex<Connection>`                                                                   |
| DF11 | ReleaseWorkflow | Operator        | HTTPS download from GitHub Releases               | `tar.gz` and `zip` archives of the `bomscan` binary                                                                 |

## Trust Boundary Table

| Boundary      | Description                                                                 | Contains                                  |
| ------------- | --------------------------------------------------------------------------- | ----------------------------------------- |
| OperatorHost  | Workstation or CI runner where the CLI runs with the invoking user's rights | BomscanCLI, SbomFile, VulnDB, ReportFiles |
| ServerHost    | Host that runs `bomscan-server` and holds its database file                 | BomscanServer, BomscanServerDB            |
| GitHubActions | GitHub-hosted runners that execute the release workflow                     | ReleaseWorkflow                           |

## References

### Methodology

- [Microsoft Threat Modeling Tool](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool)
- [STRIDE threat categories](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats)
- [Mermaid diagram syntax](https://mermaid.js.org/intro/)
- [Traffic Light Protocol 2.0 (FIRST)](https://www.first.org/tlp/)

### Specifications and External Services

- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OSV API](https://google.github.io/osv.dev/api/)
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [GitHub Actions documentation](https://docs.github.com/en/actions)
- [axum 0.8](https://docs.rs/axum/0.8/axum/)
- [rustls](https://docs.rs/rustls/)
- [SQLite documentation](https://www.sqlite.org/docs.html)

### Internal Documents

- [Assessment summary](0-assessment.md)
- [Architecture overview](0.1-architecture.md)
- [Data flow diagram source](1.1-threatmodel.mmd)
- [STRIDE and abuse case analysis](2-stride-analysis.md)
- [Security findings](3-findings.md)
- [Threat inventory](threat-inventory.json)
- [STRIDE overview of bomscan](../stride.md)
- [Microsoft Threat Modeling Tool model](../bomscan.tm7)
- [Release workflow](../../../.github/workflows/release.yml)

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
