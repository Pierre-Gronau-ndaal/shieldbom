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
        ShieldbomCLI(("ShieldbomCLI")):::process
        SbomFile[("SbomFile")]:::datastore
        VulnDB[("VulnDB")]:::datastore
        ReportFiles[("ReportFiles")]:::datastore
    end

    subgraph ServerHost["Server host"]
        ShieldbomServer(("ShieldbomServer")):::process
        ShieldbomServerDB[("ShieldbomServerDB")]:::datastore
    end

    subgraph GitHubActions["GitHub Actions"]
        ReleaseWorkflow(("ReleaseWorkflow")):::process
    end

    Operator <-->|"DF01: arguments, env vars, console output"| ShieldbomCLI
    SbomFile -->|"DF02: SBOM text"| ShieldbomCLI
    ShieldbomCLI <-->|"DF03: SQLite lookups, import, export"| VulnDB
    ShieldbomCLI -->|"DF04: reports, badge, CI files"| ReportFiles
    ShieldbomCLI <-->|"DF05: HTTPS PURL queries"| OSVAPI
    ShieldbomCLI <-->|"DF06: HTTPS CVE queries"| NVDAPI
    ShieldbomCLI <-->|"DF07: HTTPS KEV download"| CISAKEV
    ShieldbomCLI <-->|"DF08: scan upload with Bearer key"| ShieldbomServer
    EndUser <-->|"DF09: HTTP register, list, read"| ShieldbomServer
    ShieldbomServer <-->|"DF10: SQLite"| ShieldbomServerDB
    ReleaseWorkflow -->|"DF11: release archives"| Operator

    style OperatorHost fill:none,stroke:#e31a1c,stroke-width:3px,stroke-dasharray: 5 5
    style ServerHost fill:none,stroke:#e31a1c,stroke-width:3px,stroke-dasharray: 5 5
    style GitHubActions fill:none,stroke:#e31a1c,stroke-width:3px,stroke-dasharray: 5 5

    linkStyle default stroke:#666666,stroke-width:2px
```

## Element Table

| Element           | Type                | TMT Category          | Description                                        | Trust Boundary             |
| ----------------- | ------------------- | --------------------- | -------------------------------------------------- | -------------------------- |
| Operator          | External Interactor | SE.EI.TMCore.User     | Person or CI job that runs `shieldbom`             | — (outside all boundaries) |
| EndUser           | External Interactor | SE.EI.TMCore.User     | Any HTTP client of `shieldbom-server`              | — (outside all boundaries) |
| ShieldbomCLI      | Process             | SE.P.TMCore.NonMS     | `shieldbom` binary with `shieldbom-core`           | OperatorHost               |
| SbomFile          | Data Store          | SE.DS.TMCore.FS       | SBOM file passed to `scan` or `validate`           | OperatorHost               |
| VulnDB            | Data Store          | SE.DS.TMCore.SQL      | `$HOME/.shieldbom/vuln.db`                         | OperatorHost               |
| ReportFiles       | Data Store          | SE.DS.TMCore.FS       | Reports, SVG badge, `init` CI files                | OperatorHost               |
| ShieldbomServer   | Process             | SE.P.TMCore.WebSvc    | axum API on `0.0.0.0:3000`                         | ServerHost                 |
| ShieldbomServerDB | Data Store          | SE.DS.TMCore.SQL      | `shieldbom-server.db` in the working directory     | ServerHost                 |
| ReleaseWorkflow   | Process             | SE.P.TMCore.OSProcess | `.github/workflows/release.yml`                    | GitHubActions              |
| OSVAPI            | External Interactor | SE.EI.TMCore.WebSvc   | `https://api.osv.dev/v1/query`                     | — (outside all boundaries) |
| NVDAPI            | External Interactor | SE.EI.TMCore.WebSvc   | `https://services.nvd.nist.gov/rest/json/cves/2.0` | — (outside all boundaries) |
| CISAKEV           | External Interactor | SE.EI.TMCore.WebSvc   | KEV JSON feed on `www.cisa.gov`                    | — (outside all boundaries) |

## Data Flow Table

| ID   | Source          | Target            | Protocol                                          | Description                                                                                                               |
| ---- | --------------- | ----------------- | ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| DF01 | Operator        | ShieldbomCLI      | Process arguments, environment, stdout and stderr | Subcommands and flags, `SHIELDBOM_API_KEY`, `SHIELDBOM_SERVER_URL`, `SHIELDBOM_NVD_API_KEY`; console output and exit code |
| DF02 | SbomFile        | ShieldbomCLI      | File read                                         | `std::fs::metadata` then `read_to_string` in `parse_sbom`                                                                 |
| DF03 | ShieldbomCLI    | VulnDB            | SQLite file I/O, file copy                        | Offline lookups, `db update` inserts, `db import` and `db export` copies                                                  |
| DF04 | ShieldbomCLI    | ReportFiles       | stdout, file write                                | Rendered report, `--badge` SVG, `init` workflow and `shieldbom.toml`                                                      |
| DF05 | ShieldbomCLI    | OSVAPI            | HTTPS (rustls)                                    | `POST /v1/query` with PURL and version; also used by `db update`                                                          |
| DF06 | ShieldbomCLI    | NVDAPI            | HTTPS (rustls)                                    | `GET /rest/json/cves/2.0` by CPE or keyword; optional `apiKey` header                                                     |
| DF07 | ShieldbomCLI    | CISAKEV           | HTTPS (rustls)                                    | `GET` of `known_exploited_vulnerabilities.json`                                                                           |
| DF08 | ShieldbomCLI    | ShieldbomServer   | HTTPS or HTTP, as given in `--server`             | `POST /api/v1/scans` with `Authorization: Bearer` and the full report                                                     |
| DF09 | EndUser         | ShieldbomServer   | HTTP on port 3000                                 | `GET /health`, `POST /api/v1/auth/register`, `POST`/`GET /api/v1/scans`, `GET /api/v1/scans/{id}`                         |
| DF10 | ShieldbomServer | ShieldbomServerDB | SQLite file I/O                                   | Parameterized SQL through one `Mutex<Connection>`                                                                         |
| DF11 | ReleaseWorkflow | Operator          | HTTPS download from GitHub Releases               | `tar.gz` and `zip` archives of the `shieldbom` binary                                                                     |

## Trust Boundary Table

| Boundary      | Description                                                                 | Contains                                    |
| ------------- | --------------------------------------------------------------------------- | ------------------------------------------- |
| OperatorHost  | Workstation or CI runner where the CLI runs with the invoking user's rights | ShieldbomCLI, SbomFile, VulnDB, ReportFiles |
| ServerHost    | Host that runs `shieldbom-server` and holds its database file               | ShieldbomServer, ShieldbomServerDB          |
| GitHubActions | GitHub-hosted runners that execute the release workflow                     | ReleaseWorkflow                             |

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
