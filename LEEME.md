# bomscan

[English](README.md) · [Deutsch](LIESMICH.md) · [Français](LISEZMOI.md) ·
[Español](LEEME.md) · [Italiano](LEGGIMI.md)

bomscan es un analizador de vulnerabilidades de SBOM y un comprobador de
licencias de línea de comandos para equipos que entregan software embebido e
IoT.

[![CI](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml/badge.svg)](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml)
[![Licencia](https://img.shields.io/github/license/Pierre-Gronau-ndaal/shieldbom)](https://github.com/Pierre-Gronau-ndaal/shieldbom/blob/master/LICENSE)

![Demostración de bomscan: análisis de un SBOM de ejemplo en un terminal](assets/demo.gif)

bomscan lee archivos SBOM (SPDX, CycloneDX), compara los componentes con
vulnerabilidades conocidas y detecta conflictos de licencias. Es un único
binario. Está pensado para equipos de sistemas embebidos e IoT que trabajan con
cadenas de suministro C/C++, dependencias de compilación cruzada y entornos de
compilación aislados de la red.

Este repositorio es un fork de
[kazu11max17/shieldbom](https://github.com/kazu11max17/shieldbom), de Kazuma
Koga. El proyecto original se llama ShieldBOM; este fork se ha renombrado como
bomscan.

## Funciones

- **Lectura de SBOM**: SPDX 2.3 (JSON, tag-value) y CycloneDX 1.4 a 1.7 (JSON,
  XML).
- **Búsqueda de vulnerabilidades**: OSV.dev por PURL, NVD por CPE o por palabra
  clave, con la gravedad CVSS y el catálogo CISA KEV. En los análisis en línea,
  una consulta que falló o que no fue posible se informa como tal, nunca como
  «sin vulnerabilidades».
- **Detección de conflictos de licencias**: señala combinaciones incompatibles
  conocidas, por ejemplo GPL-3.0 junto con código propietario.
- **Formatos de salida**: tabla en el terminal, JSON, SARIF 2.1.0, HTML y un
  informe de preparación para el CRA de la UE.
- **Modo sin conexión**: analiza contra una instantánea local de la base de
  datos. Un análisis sin conexión cubre menos que uno en línea (véase «Análisis
  en línea y sin conexión» en «Uso»).
- **Binario único**: el flujo de publicación genera archivos para Linux, macOS y
  Windows.
- **Códigos de salida para CI**: un código de salida distinto de cero hace
  fallar el build cuando hay hallazgos en el umbral de gravedad o por encima.

### Formatos de SBOM admitidos

| Estándar  | Versiones          | Tipos de archivo                  |
| --------- | ------------------ | --------------------------------- |
| SPDX      | 2.3                | `.spdx.json`, `.spdx` (tag-value) |
| CycloneDX | 1.4, 1.5, 1.6, 1.7 | `.cdx.json`, `.cdx.xml`           |

De cada componente CycloneDX de primer nivel, bomscan lee el nombre, la versión,
el purl, el CPE, el proveedor, las licencias y (solo en JSON) los hashes. Los
componentes anidados y `metadata.component` todavía no se leen. Los demás
campos, incluidos los añadidos en CycloneDX 1.6 y 1.7, se ignoran. En CycloneDX
XML, las expresiones de licencia (`<expression>`, y `<expression-detailed>`,
añadido en 1.7) todavía no se leen, así que las licencias escritas de esa forma
se notifican como ausentes y no se comprueban. Un archivo CycloneDX cuya versión
falta o no aparece en la tabla se lee de la misma forma y se muestra como
«CycloneDX 1.4».

### Por qué bomscan

La mayoría de las herramientas SCA están pensadas para aplicaciones web y
ecosistemas de contenedores. El software embebido tiene otras carencias:

- **Las cadenas de suministro C/C++ son difíciles de ver.** Conan y vcpkg
  admiten los SBOM de forma limitada, los binarios de los proveedores llegan sin
  metadatos y la mayoría de las herramientas esperan árboles de dependencias de
  npm, pip o Maven.
- **Los entornos aislados son habituales.** Los servidores de compilación de
  fábrica, los sistemas de CI de automoción y los entornos clasificados no
  pueden consultar una API en la nube en cada build.
- **El coste es una barrera.** Las herramientas comerciales con cobertura real
  de sistemas embebidos tienen precios para grandes empresas. bomscan es libre y
  de código abierto.

## Instalación

El repositorio principal es
[vPierre/ndaal_public_bomscan en GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
[Pierre-Gronau-ndaal/shieldbom en GitHub](https://github.com/Pierre-Gronau-ndaal/shieldbom)
es una réplica. Las versiones de GitLab son las versiones canónicas.

### Desde crates.io

Este fork publica la CLI en crates.io como `bomscan` y la biblioteca como
`bomscan-core`. `cargo install` compila el binario desde el código fuente, por
lo que se necesitan una cadena de herramientas de Rust y un compilador de C:

```bash
cargo install bomscan --locked
```

El proyecto original publica su CLI en crates.io como `shieldbom`. Ese paquete
se compila desde el repositorio original, no desde este fork, por lo que su
versión y su contenido pueden diferir de esta rama.

```bash
cargo install shieldbom --locked
```

`bomscan-server` no se publica en crates.io. Compilarlo desde el código fuente.

### Binarios precompilados

Cada
[versión de GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
contiene un binario sin empaquetar `bomscan-<version>-<target>` para cada
destino indicado en «Compatibilidad», con el sufijo `.exe` en Windows. Cada
binario tiene cinco archivos de suma de comprobación: `.sha-256`, `.sha-512`,
`.sha3-512`, `.blake3-512` y `.shake256-512`. El archivo
`bomscan-<version>-SHA256SUMS.txt` contiene las sumas SHA-256 de todos los
binarios de la versión.

Descargar el binario del destino y la lista de sumas, verificar el binario y
ejecutarlo:

```bash
version=0.3.9
target=x86_64-unknown-linux-musl
base="https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases/v${version}/downloads"
curl -fLO "${base}/bomscan-${version}-${target}"
curl -fLO "${base}/bomscan-${version}-SHA256SUMS.txt"
grep " bomscan-${version}-${target}\$" "bomscan-${version}-SHA256SUMS.txt" | sha256sum -c -
chmod +x "bomscan-${version}-${target}"
"./bomscan-${version}-${target}" --version
```

En macOS, usar `shasum -a 256 -c -` en lugar de `sha256sum -c -`. Continuar solo
si la comprobación muestra `OK`. Las herramientas de publicación y el archivo
acumulado de sumas `release/SHA256SUMS` se describen en
[release/README.md](release/README.md).

La réplica de GitHub conserva el flujo `.github/workflows/release.yml`. Genera
archivos tar y zip para cuatro destinos cuando se sube una etiqueta `v*` y los
publica sin sumas de comprobación ni firmas. Usar en su lugar la versión de
GitLab.

### `cargo binstall`

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) descarga el
binario precompilado para el destino del equipo desde la versión de GitLab. Si
ningún binario coincide con el destino del equipo, compila desde el código
fuente:

```bash
cargo binstall bomscan
```

`cargo binstall` no comprueba los archivos de suma de comprobación. Para
verificar el binario, seguir los pasos de «Binarios precompilados».

### Compilación desde el código fuente

Requisitos previos:

- Git.
- Una cadena de herramientas de Rust con Cargo. La CI compila con la cadena
  estable actual; el espacio de trabajo no declara una versión mínima de Rust.
- Un compilador de C. SQLite (incluido) y el proveedor TLS `ring` compilan
  código C.

```bash
git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
cd ndaal_public_bomscan
cargo build --release --locked -p bomscan
./target/release/bomscan --version
```

El binario queda en `target/release/bomscan`. Para copiarlo a
`$HOME/.cargo/bin`, ejecutar este comando desde el mismo directorio:

```bash
cargo install --locked --path crates/bomscan-cli
```

### Autoactualización

`bomscan` 0.3.7 y posteriores pueden sustituirse por la release estable más
nueva de GitLab. La versión 0.3.6 y anteriores no pueden actualizarse a sí
mismas: instalar la nueva versión una vez con uno de los métodos anteriores.

```bash
bomscan --check-update   # report whether a newer release exists, then exit
bomscan --self-update    # download, verify and install it, then exit
```

Las dos opciones actúan, imprimen una línea y terminan; un comando indicado
junto a ellas no se ejecuta. No usarlas juntas (código de salida 2).

| Código de salida | Significado                                                                                         |
| ---------------- | --------------------------------------------------------------------------------------------------- |
| 0                | Actualizado, actualización instalada o servidor de actualizaciones inaccesible (no se cambió nada). |
| 1                | `--self-update` falló; el binario instalado no se modificó.                                         |
| 3                | `--self-update` está desactivada por política.                                                      |
| 10               | `--check-update`: hay una release más nueva disponible.                                             |

Un error de red nunca hace fallar `--check-update`: informa de que el servidor
de actualizaciones no era accesible y termina con 0.

`--self-update` descarga el binario para el destino del ejecutable en curso.
Solo los destinos de «Compatibilidad» tienen un binario de release. Un binario
compilado para otro destino, por ejemplo con `cargo install` en Linux
(`-linux-gnu`) o Windows (`-windows-msvc`), no puede actualizarse a sí mismo y
termina con 1. Instalar en su lugar un binario de release, o actualizarlo con
`cargo install bomscan --locked`.

**Modelo de confianza.** La descarga sustituye el ejecutable solo después de que
su SHA-256 coincida con la línea de su nombre de archivo exacto en
`bomscan-<version>-SHA256SUMS.txt` de la misma release. Esto prueba la
integridad, no la autenticidad: quien puede cambiar la release también puede
cambiar su archivo de sumas. La release no está firmada.

Para desactivarla, por ejemplo en una instalación gestionada por paquetes o
bloqueada, usar `--no-self-update` o definir `BOMSCAN_NO_SELF_UPDATE=1` (`1`,
`true`, `yes` y `on` cuentan como verdadero). `--check-update` sigue disponible.
Todas las opciones de actualización están en [REFERENCE.md](REFERENCE.md).

## Inicio rápido

Validar y analizar el SBOM de ejemplo incluido en el repositorio. Ejecutar estos
comandos desde la raíz del repositorio después de la compilación:

```bash
./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
```

El análisis consulta OSV.dev, NVD y el catálogo CISA KEV, por lo que necesita
acceso a la red. Para una primera ejecución paso a paso, véase
[QUICKSTART.md](QUICKSTART.md).

Ejemplo de salida, abreviado:

```text
$ bomscan scan examples/smart-gateway-firmware.spdx.json

bomscan Scan Results
File: examples/smart-gateway-firmware.spdx.json
Format: SPDX 2.3 (JSON)
Components: 9

  15 Critical  43 High  44 Medium  7 Low
  21 of the 114 findings are unconfirmed (it could not be confirmed from NVD's data whether this version is affected); check whether they apply.

Vulnerabilities
--------------------------------------------------------------------------------
  [LOW] CVE-2025-46394 busybox @ 1.36.0
    In tar in BusyBox through 1.37.0, a TAR archive can have filenames hidden from a listing through the...
  [MEDIUM] CVE-2025-60876 busybox @ 1.36.0
    BusyBox wget thru 1.3.7 accepted raw CR (0x0D)/LF (0x0A) and other C0 control bytes in the HTTP requ...
  ...

License Issues
--------------------------------------------------------------------------------
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected
             - may conflict with proprietary distribution
```

Este análisis dio 114 hallazgos en noviembre de 2026: los 109 contados arriba
más 5 sin puntuación de gravedad. Las cifras cambian al actualizarse las bases
de datos. Tres de los nueve componentes (`freertos`, `lwip`, `cjson`) no tienen
CPE en este SBOM, así que sus 32 hallazgos proceden de la búsqueda por palabra
clave. Para 21 de ellos, NVD aún no ha analizado qué productos y versiones están
afectados, por lo que se marcan como no confirmados. Una revisión manual de esos
21 en noviembre de 2026 halló que 6 eran aplicables, 12 se referían a otros
productos u otras versiones y 3 no podían decidirse a partir de la descripción.

## Uso

### `scan`: analizar un SBOM en busca de vulnerabilidades y problemas de licencias

```bash
# Basic scan (table output, severity >= medium)
bomscan scan product.spdx.json

# JSON output for CI pipelines
bomscan scan product.spdx.json --format json

# SARIF output for GitHub Code Scanning / IDE integration
bomscan scan product.cdx.xml --format sarif > results.sarif

# Only fail on critical/high severity
bomscan scan product.cdx.json --severity high

# Also query NVD for every component
bomscan scan product.cdx.json --nvd

# Write an SVG badge after the scan
bomscan scan product.cdx.json --badge bomscan-badge.svg
```

`--severity` acepta `critical`, `high`, `medium` (predeterminado), `low` y
`none`.

### `validate`: comprobar el formato y la integridad de un SBOM

```bash
bomscan validate vendor-sbom.cdx.json
```

### `db`: gestionar la base de datos local de vulnerabilidades

```bash
# Download or update the local database
bomscan db update

# Show database status
bomscan db info

# Copy the database to a file for an air-gapped host, and load it there
bomscan db export vuln-snapshot.db
bomscan db import vuln-snapshot.db
```

### `init`: generar una configuración de CI

```bash
bomscan init --ci github
```

`init` escribe `.github/workflows/bomscan.yml` (`--ci github`, el valor
predeterminado) o `gitlab-bomscan.yml` (`--ci gitlab`), y siempre
`bomscan.toml`. `--ci none` escribe solo `bomscan.toml`. Los archivos existentes
se conservan salvo con `--force`. La CLI actual no lee `bomscan.toml`.

### Códigos de salida

| Código | Significado                                                                                                                                               |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0      | Ningún problema por encima del umbral de gravedad                                                                                                         |
| 1      | Se detectaron vulnerabilidades o conflictos de licencias                                                                                                  |
| 2      | Error de entrada (SBOM mal formado, archivo inexistente) o análisis incompleto (falló al menos una consulta de vulnerabilidades); tiene prioridad sobre 1 |

`--check-update` y `--self-update` tienen sus propios códigos de salida; ver
«Autoactualización».

### Formatos de salida

- **Tabla** (predeterminado): un resumen legible en el terminal, con los
  recuentos por gravedad y los componentes afectados.
- **JSON** (`--format json`): un informe estructurado para herramientas
  posteriores y paneles.
- **SARIF** (`--format sarif`): SARIF 2.1.0 para GitHub Code Scanning, VS Code y
  otras herramientas SARIF.
- **HTML** (`--format html`): un informe independiente para compartir.
- **CRA** (`--format cra`): un informe HTML referido al anexo I del CRA de la UE
  (véase más abajo).

### Dónde se busca cada componente

- **PURL con datos en [OSV.dev](https://osv.dev/)**: OSV.dev. Abarca los
  ecosistemas de lenguajes (`pkg:cargo`, `pkg:npm`, `pkg:pypi`, `pkg:maven`,
  `pkg:golang`, `pkg:nuget`, `pkg:gem`, `pkg:composer`, `pkg:hex`, `pkg:pub`,
  `pkg:cran`, `pkg:swift`, `pkg:hackage`, `pkg:bitnami`) y las distribuciones
  `pkg:deb/debian`, `pkg:deb/ubuntu`, `pkg:rpm/redhat`, `pkg:rpm/rocky-linux` y
  `pkg:rpm/suse`. OSV.dev indexa Debian y Ubuntu por paquete *fuente*
  (`openssl`, `zlib`), no por paquete binario (`libssl3`, `zlib1g`). Cuando una
  PURL `pkg:deb` tiene el calificador `upstream` (como lo emite Syft), se
  consulta a OSV.dev por ese paquete fuente. Sin él, el paquete fuente es
  desconocido: el componente se busca además en NVD, y pueden faltar hallazgos
  de paquetes binarios. Si un componente así no tiene hallazgos, se informa como
  no verificado y el informe CRA no otorga `PASS` al punto de vulnerabilidades
  (el código de salida no se ve afectado). El calificador `distro` no se envía a
  OSV.dev, así que los resultados abarcan todas las versiones de la distribución
  y algunos pueden estar ya corregidos en la versión que se entrega.
- **Todo lo demás**: [NVD](https://nvd.nist.gov/), por CPE cuando el SBOM la
  incluye y, si no, por palabra clave. Esto incluye las PURL `pkg:deb` sin
  calificador `upstream` (además de OSV.dev), los componentes sin PURL,
  `pkg:generic` (habitual en SBOM embebidos), `pkg:github`, `pkg:conan`,
  `pkg:apk` y otras distribuciones como OpenWrt, Raspbian, CentOS o Fedora. Las
  coincidencias por palabra clave son imprecisas: pueden incluir falsos
  positivos y omitir vulnerabilidades. Una coincidencia por palabra clave se
  marca como no confirmada cuando NVD no tiene datos de producto o versión para
  la CVE, o cuando NVD la asocia solo a un producto de nombre parecido (por
  ejemplo `openssl.js` u `openssl-feedstock`). Los hallazgos no confirmados
  cuentan igualmente para el código de salida. Añadir CPE al SBOM mejora los
  resultados.
- `--nvd` consulta NVD para cada componente, además de OSV.dev.

NVD limita la frecuencia de consultas: unos 6,5 segundos por componente sin
clave de API. Definir `BOMSCAN_NVD_API_KEY`
([solicitar una clave](https://nvd.nist.gov/developers/request-an-api-key)) hace
las consultas a NVD unas diez veces más rápidas.

### Análisis en línea y sin conexión

**En los análisis en línea, una consulta fallida nunca se informa como «sin
vulnerabilidades».** Si una consulta falla (error de red, límite de frecuencia,
error de la API, resultado demasiado grande para leerlo completo) o un
componente no puede consultarse, el análisis se marca como `SCAN INCOMPLETE` en
todos los formatos de salida. Los componentes afectados se enumeran (los 50
primeros en los informes, los 10 primeros en stderr, con el recuento del resto),
el código de salida es 2 y el informe CRA no otorga `PASS` al punto de
vulnerabilidades. En SARIF esto aparece como
`invocations[].executionSuccessful: false`, con una notificación por cada
consulta fallida enumerada.

Esto no se aplica a `--offline`. Un análisis sin conexión solo conoce el
contenido de la instantánea local, no consulta el catálogo CISA KEV y no marca
los componentes de los que la instantánea no tiene datos. Los informes HTML y
CRA sin conexión y la insignia lo indican en lugar de mostrar un resultado
limpio. Un resultado limpio sin conexión significa «nada encontrado en la
instantánea», no «análisis completo».

`bomscan db update` llena `~/.bomscan/vuln.db` desde OSV.dev con una lista fija
de paquetes iniciales. No es una copia completa de OSV.dev ni de NVD. Si un
paquete no se puede obtener por completo, la actualización lo indica, termina
con el código de salida 2 y conserva la fecha de la última actualización
completa. Un análisis sin conexión rechaza una base de datos de 30 días o más,
salvo con `--allow-stale`.

```bash
bomscan db update
bomscan scan --offline product.spdx.json
```

### Informe sobre la Ley de Ciberresiliencia de la UE

El
[EU Cyber Resilience Act (Regulation 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng)
entró en vigor el 10 de diciembre de 2024. La obligación del artículo 14 de
notificar vulnerabilidades explotadas activamente e incidentes graves se aplica
desde el **11 de septiembre de 2026**. Las principales obligaciones de los
fabricantes se aplican desde el **11 de diciembre de 2027**.

El reglamento exige a los fabricantes identificar y documentar las
vulnerabilidades y los componentes de los productos con elementos digitales,
entre otras cosas mediante un SBOM (anexo I, parte II). bomscan ayuda con una
parte de ese trabajo: la identificación de vulnerabilidades a partir del SBOM y
la documentación de los componentes. El cumplimiento completo del CRA implica
más obligaciones de las que una sola herramienta puede abordar.

`--format cra` genera un informe HTML que relaciona el análisis del SBOM con las
referencias del anexo I del CRA, con una lista de comprobación y las pruebas de
cada estado:

```bash
bomscan scan sbom.spdx.json --format cra \
  --product-name "Smart Gateway" \
  --product-version "2.4.1" \
  --manufacturer "Acme Industrial GmbH" \
  --support-period "5 years from 2026-01-01" \
  --update-mechanism "Signed OTA updates over HTTPS" \
  > cra-report.html
```

Las opciones CRA son opcionales. Si falta `--product-name`, `--product-version`
o `--manufacturer`, la CLI emite una advertencia y el informe lleva el aviso
**DRAFT — NOT FOR COMPLIANCE USE**. Un informe sin identificación del producto
no puede servir como documentación técnica conforme al anexo VII.

**Este informe es una entrada para el trabajo de cumplimiento, no una evaluación
de la conformidad.** La evaluación de la conformidad es un procedimiento
jurídico según el artículo 32 y el anexo VIII, que realiza el fabricante o un
organismo notificado, no una herramienta. El propio informe lo indica.

| Estado   | Significado                                                                   |
| -------- | ----------------------------------------------------------------------------- |
| `PASS`   | Determinable a partir del SBOM y cumplido                                     |
| `FAIL`   | Determinable a partir del SBOM y no cumplido                                  |
| `REVIEW` | Hay hallazgos que esta herramienta no puede resolver; decisión del fabricante |
| `N/A`    | No determinable a partir de un SBOM; requiere una declaración del fabricante  |

- **La gravedad no es la explotabilidad.** El anexo I, parte I, punto 2, letra
  a, se refiere a las vulnerabilidades *explotables conocidas*. En un análisis
  en línea, `PASS` solo se otorga si no se encontraron vulnerabilidades
  conocidas y todas las consultas tuvieron éxito. Una entrada del
  [catálogo CISA KEV](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
  da `FAIL`; los demás hallazgos, y cualquier análisis incompleto, dan `REVIEW`.
  Con `--offline`, este punto es siempre `REVIEW`.
- **Ejecutar un análisis no es un proceso.** «Proceso de gestión de
  vulnerabilidades implantado» es siempre `N/A`. El anexo I, parte II exige
  corregir sin demora y realizar pruebas periódicas, algo que ningún análisis
  aislado demuestra.

### Comprobar el propio analizador

Un análisis que dice «0 vulnerabilidades» quizá no pudo consultar nada. Los SBOM
de
[`crates/bomscan-cli/tests/fixtures/known-answer/`](crates/bomscan-cli/tests/fixtures/known-answer/)
contienen componentes con vulnerabilidades conocidas, por ejemplo
`pkg:generic/openssl@3.0.8`, afectado por CVE-2023-2650. Pasarlos por cualquier
analizador que se use. Si una CVE conocida no aparece y no hay advertencia, el
analizador no ve ese tipo de componente.

### Limitaciones

- No genera SBOM a partir de binarios ni de firmware.
- Las versiones se comparan como semver, con los sufijos de letra al estilo de
  OpenSSL (`1.0.1g`) contemplados. Las versiones de cuatro partes (`1.2.3.4`) y
  las basadas en fechas no se comparan correctamente.
- Las reglas de conflicto de licencias son un conjunto integrado; no se admiten
  políticas propias.
- Los metadatos del informe CRA se pasan en cada invocación; no existe un perfil
  de producto guardado.
- `scan --db <path>` se acepta pero aún no se usa: los análisis siempre usan
  `~/.bomscan/vuln.db`.
- Un análisis sin conexión sin base de datos local se detiene con un error y el
  código de salida 1, el mismo que para los hallazgos. `bomscan db info` muestra
  si la base de datos existe.

## Idiomas de la interfaz gráfica admitidos

bomscan no tiene interfaz gráfica: es una herramienta de línea de comandos y una
API HTTP, ambas en inglés, y los informes HTML y CRA se generan en inglés. Esta
sección está vacía a propósito.

## Configuración

| Ajuste                   | Tipo                | Valor predeterminado        | Finalidad                                                |
| ------------------------ | ------------------- | --------------------------- | -------------------------------------------------------- |
| `BOMSCAN_NVD_API_KEY`    | variable de entorno | sin definir                 | Clave de API de NVD; eleva el límite de NVD              |
| `BOMSCAN_API_KEY`        | variable de entorno | sin definir                 | Clave de API para `scan --sync` (o `--api-key`)          |
| `BOMSCAN_SERVER_URL`     | variable de entorno | `https://api.shieldbom.com` | Servidor para `scan --sync` (o `--server`)               |
| `~/.bomscan/vuln.db`     | archivo             | creado por `db update`      | Base de datos local de vulnerabilidades para `--offline` |
| `BOMSCAN_NO_SELF_UPDATE` | variable de entorno | sin definir                 | `1` desactiva `--self-update` (o `--no-self-update`)     |

Todos los ajustes y opciones están en [REFERENCE.md](REFERENCE.md) y en la
[guía de administración](documentation/Administrator_Guide.md).

## Seguridad

- Un análisis en línea envía los identificadores de los componentes (PURL, CPE,
  o nombre y versión) a `api.osv.dev` y `services.nvd.nist.gov`, y descarga el
  catálogo CISA KEV desde `www.cisa.gov`. Usar `--offline` cuando el contenido
  del SBOM no deba salir del equipo.
- `scan --sync` sube los resultados del análisis al servidor indicado en
  `--server` (`https://api.shieldbom.com` de forma predeterminada). Sin `--sync`
  no se sube nada.
- `init`, `--badge`, `db export` y `db import` solo escriben dentro del
  directorio de destino: una ruta con `..` o un enlace simbólico que sale de él
  se rechaza, no se sigue. `db import` sustituye `~/.bomscan/vuln.db` de forma
  atómica.
- `--check-update` y `--self-update` contactan con `gitlab.com` por HTTPS, y
  solo cuando se indica una de ellas; `bomscan` nunca busca actualizaciones por
  su cuenta. Una autoactualización se verifica contra la lista SHA-256 de la
  misma release, que no es una firma. Ver «Autoactualización».
- Los binarios usan el asignador mimalloc en modo seguro. La CI y el flujo de
  publicación comprueban PIE, Full RELRO y NX en los binarios de Linux con
  [`scripts/verify_elf_hardening.sh`](scripts/verify_elf_hardening.sh).
- Los avisos de seguridad en formato CSAF 2.1 están en [`csaf/`](csaf/).
- Para notificar una vulnerabilidad, véase [SECURITY.md](SECURITY.md).

## Compatibilidad

La versión de GitLab contiene binarios precompilados para estos destinos:

| Sistema | Arquitectura | Tripleta de destino          |
| ------- | ------------ | ---------------------------- |
| Linux   | x86_64       | `x86_64-unknown-linux-musl`  |
| Linux   | arm64        | `aarch64-unknown-linux-musl` |
| macOS   | x86_64       | `x86_64-apple-darwin`        |
| macOS   | arm64        | `aarch64-apple-darwin`       |
| Windows | x86_64       | `x86_64-pc-windows-gnu`      |
| Windows | arm64        | `aarch64-pc-windows-gnullvm` |

El flujo `release.yml` de la réplica de GitHub genera archivos para
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`
y `x86_64-pc-windows-msvc`.

La CI ejecuta las pruebas solo en `ubuntu-latest`. Los demás destinos se
compilan desde el código fuente allí donde haya Rust y un compilador de C, pero
no se prueban.

## Documentación

- [QUICKSTART.md](QUICKSTART.md): el primer análisis, paso a paso.
- [Guía de usuario](documentation/User_Guide.md): análisis, informes y uso en
  CI.
- [Guía de administración](documentation/Administrator_Guide.md): instalación,
  base de datos, servidor y operación.
- [Guía de solución de problemas](documentation/Troubleshooting_Guide.md):
  fallos habituales y sus causas.
- [Guía para desarrolladores](documentation/Developer_Guide.md): arquitectura,
  pruebas y herramientas.
- [Arquitectura (arc42)](documentation/arc42/en/): la documentación de
  arquitectura.
- [Wiki del código](documentation/wiki/en/overview.md): dónde está cada parte
  del código y cómo encajan las partes; el
  [mapa del código](documentation/wiki/en/codemap.md) recorre el repositorio
  directorio por directorio.
- [REFERENCE.md](REFERENCE.md): comandos, opciones, endpoints de la API y
  códigos de salida.
- [structure.md](structure.md): la estructura del repositorio.
- [CHANGELOG.md](CHANGELOG.md): los cambios de cada versión.

## Desarrollo

```bash
cargo build --workspace
cargo test --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
```

Son los comandos que ejecuta la CI.

El espacio de trabajo tiene tres crates: `crates/bomscan-core` (analizadores,
búsqueda, informes), `crates/bomscan-cli` (el binario `bomscan`) y
`crates/bomscan-server` (una API HTTP). Además de las pruebas unitarias y de
integración, el repositorio incluye pruebas de propiedades, objetivos de
fuzzing, demostraciones Kani, ejecuciones de Miri, pruebas de mutación, bancos
de pruebas, una batería de API de Bruno (`test/bruno`) y una batería de informes
de Playwright (`test/playwright`). Los fuzzers, Kani, Miri y las pruebas de
mutación se ejecutan cada noche en `.github/workflows/deep-testing.yml`; la
puntuación de mutación de `bomscan-core` debe ser del 90 % o más. La
[guía para desarrolladores](documentation/Developer_Guide.md) explica cómo
ejecutarlas.

## Contribuir

Las contribuciones son bienvenidas. Leer [CONTRIBUTING.md](CONTRIBUTING.md)
antes de abrir una *pull request*. [AUTHORS.md](AUTHORS.md) nombra a los autores
y [MAINTAINERS.md](MAINTAINERS.md) a los mantenedores actuales. Ante la duda de
si un cambio encaja en el proyecto, abrir primero una incidencia.

### Hoja de ruta

El trabajo se centra ahora en la precisión de las consultas: menos falsos
positivos y omisiones, y hacer visible cuándo una consulta no fue posible. Ideas
**no programadas**, que solo se abordarán si los usuarios las piden: integración
con Yocto y Buildroot, generación de SBOM a partir de binarios, integraciones de
CI/CD y un panel web. Si alguna de ellas es importante, abrir una incidencia.

## Licencia

Licenciado bajo la Apache License, Version 2.0 (`Apache-2.0`). Véase
[LICENSE](LICENSE).

Salvo indicación expresa en contrario, toda contribución enviada
intencionadamente para su inclusión en este proyecto, tal como se define en la
licencia Apache-2.0, se licencia en los mismos términos, sin condiciones
adicionales.
