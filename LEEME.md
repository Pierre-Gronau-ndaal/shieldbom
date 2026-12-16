# ShieldBOM

[English](README.md) · [Deutsch](LIESMICH.md) · [Français](LISEZMOI.md) ·
[Español](LEEME.md) · [Italiano](LEGGIMI.md)

ShieldBOM es un analizador de vulnerabilidades de SBOM y un comprobador de
licencias de línea de comandos para equipos que entregan software embebido e
IoT.

[![CI](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml/badge.svg)](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml)
[![Licencia](https://img.shields.io/github/license/Pierre-Gronau-ndaal/shieldbom)](https://github.com/Pierre-Gronau-ndaal/shieldbom/blob/master/LICENSE)

![Demostración de ShieldBOM: análisis de un SBOM de ejemplo en un terminal](assets/demo.gif)

ShieldBOM lee archivos SBOM (SPDX, CycloneDX), compara los componentes con
vulnerabilidades conocidas y detecta conflictos de licencias. Es un único
binario. Está pensado para equipos de sistemas embebidos e IoT que trabajan con
cadenas de suministro C/C++, dependencias de compilación cruzada y entornos de
compilación aislados de la red.

Este repositorio es un fork de
[kazu11max17/shieldbom](https://github.com/kazu11max17/shieldbom), de Kazuma
Koga.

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

De cada componente CycloneDX de primer nivel, ShieldBOM lee el nombre, la
versión, el purl, el CPE, el proveedor, las licencias y (solo en JSON) los
hashes. Los componentes anidados y `metadata.component` todavía no se leen. Los
demás campos, incluidos los añadidos en CycloneDX 1.6 y 1.7, se ignoran. En
CycloneDX XML, las expresiones de licencia (`<expression>`, y
`<expression-detailed>`, añadido en 1.7) todavía no se leen, así que las
licencias escritas de esa forma se notifican como ausentes y no se comprueban.
Un archivo CycloneDX cuya versión falta o no aparece en la tabla se lee de la
misma forma y se muestra como «CycloneDX 1.4».

### Por qué ShieldBOM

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
  de sistemas embebidos tienen precios para grandes empresas. ShieldBOM es libre
  y de código abierto.

## Instalación

### Compilación desde el código fuente

Requisitos previos:

- Git.
- Una cadena de herramientas de Rust con Cargo. La CI compila con la cadena
  estable actual; el espacio de trabajo no declara una versión mínima de Rust.
- Un compilador de C. SQLite (incluido) y el proveedor TLS `ring` compilan
  código C.

```bash
git clone https://github.com/Pierre-Gronau-ndaal/shieldbom.git
cd shieldbom
cargo build --release --locked -p shieldbom
./target/release/shieldbom --version
```

El binario queda en `target/release/shieldbom`. Para copiarlo a
`$HOME/.cargo/bin`, ejecutar este comando desde el mismo directorio:

```bash
cargo install --locked --path crates/shieldbom-cli
```

### Desde crates.io

El proyecto original publica la CLI en crates.io como `shieldbom`. Ese paquete
se compila desde el repositorio original, no desde este fork, por lo que su
versión y su contenido pueden diferir de esta rama.

```bash
cargo install shieldbom --locked
```

### Binarios precompilados y `cargo binstall`

Este fork no publica versiones en GitHub, así que no hay archivos precompilados
que descargar y `cargo binstall` no encuentra nada en él. El flujo de
publicación (`.github/workflows/release.yml`) genera archivos cuando se sube una
etiqueta `v*`, para los destinos indicados en «Compatibilidad». No publica sumas
de comprobación ni firmas, y el crate no tiene la sección
`[package.metadata.binstall]`.

## Inicio rápido

Validar y analizar el SBOM de ejemplo incluido en el repositorio. Ejecutar estos
comandos desde la raíz del repositorio después de la compilación:

```bash
./target/release/shieldbom validate examples/smart-gateway-firmware.spdx.json
./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json
```

El análisis consulta OSV.dev, NVD y el catálogo CISA KEV, por lo que necesita
acceso a la red. Para una primera ejecución paso a paso, véase
[QUICKSTART.md](QUICKSTART.md).

Ejemplo de salida, abreviado:

```text
$ shieldbom scan examples/smart-gateway-firmware.spdx.json

ShieldBOM Scan Results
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
shieldbom scan product.spdx.json

# JSON output for CI pipelines
shieldbom scan product.spdx.json --format json

# SARIF output for GitHub Code Scanning / IDE integration
shieldbom scan product.cdx.xml --format sarif > results.sarif

# Only fail on critical/high severity
shieldbom scan product.cdx.json --severity high

# Also query NVD for every component
shieldbom scan product.cdx.json --nvd

# Write an SVG badge after the scan
shieldbom scan product.cdx.json --badge shieldbom-badge.svg
```

`--severity` acepta `critical`, `high`, `medium` (predeterminado), `low` y
`none`.

### `validate`: comprobar el formato y la integridad de un SBOM

```bash
shieldbom validate vendor-sbom.cdx.json
```

### `db`: gestionar la base de datos local de vulnerabilidades

```bash
# Download or update the local database
shieldbom db update

# Show database status
shieldbom db info

# Copy the database to a file for an air-gapped host, and load it there
shieldbom db export vuln-snapshot.db
shieldbom db import vuln-snapshot.db
```

### `init`: generar una configuración de CI

```bash
shieldbom init --ci github
```

`init` escribe `.github/workflows/shieldbom.yml` (`--ci github`, el valor
predeterminado) o `gitlab-shieldbom.yml` (`--ci gitlab`), y siempre
`shieldbom.toml`. `--ci none` escribe solo `shieldbom.toml`. Los archivos
existentes se conservan salvo con `--force`. La CLI actual no lee
`shieldbom.toml`.

### Códigos de salida

| Código | Significado                                                                                                                                               |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0      | Ningún problema por encima del umbral de gravedad                                                                                                         |
| 1      | Se detectaron vulnerabilidades o conflictos de licencias                                                                                                  |
| 2      | Error de entrada (SBOM mal formado, archivo inexistente) o análisis incompleto (falló al menos una consulta de vulnerabilidades); tiene prioridad sobre 1 |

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
clave de API. Definir `SHIELDBOM_NVD_API_KEY`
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

`shieldbom db update` llena `~/.shieldbom/vuln.db` desde OSV.dev con una lista
fija de paquetes iniciales y consultas por ecosistema. No es una copia completa
de OSV.dev ni de NVD. Un análisis sin conexión rechaza una base de datos de 30
días o más, salvo con `--allow-stale`.

```bash
shieldbom db update
shieldbom scan --offline product.spdx.json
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
entre otras cosas mediante un SBOM (anexo I, parte II). ShieldBOM ayuda con una
parte de ese trabajo: la identificación de vulnerabilidades a partir del SBOM y
la documentación de los componentes. El cumplimiento completo del CRA implica
más obligaciones de las que una sola herramienta puede abordar.

`--format cra` genera un informe HTML que relaciona el análisis del SBOM con las
referencias del anexo I del CRA, con una lista de comprobación y las pruebas de
cada estado:

```bash
shieldbom scan sbom.spdx.json --format cra \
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
[`crates/shieldbom-cli/tests/fixtures/known-answer/`](crates/shieldbom-cli/tests/fixtures/known-answer/)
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
  `~/.shieldbom/vuln.db`.
- Un análisis sin conexión sin base de datos local se detiene con un error y el
  código de salida 1, el mismo que para los hallazgos. `shieldbom db info`
  muestra si la base de datos existe.

## Idiomas de la interfaz gráfica admitidos

ShieldBOM no tiene interfaz gráfica: es una herramienta de línea de comandos y
una API HTTP, ambas en inglés, y los informes HTML y CRA se generan en inglés.
Esta sección está vacía a propósito.

## Configuración

| Ajuste                  | Tipo                | Valor predeterminado        | Finalidad                                                |
| ----------------------- | ------------------- | --------------------------- | -------------------------------------------------------- |
| `SHIELDBOM_NVD_API_KEY` | variable de entorno | sin definir                 | Clave de API de NVD; eleva el límite de NVD              |
| `SHIELDBOM_API_KEY`     | variable de entorno | sin definir                 | Clave de API para `scan --sync` (o `--api-key`)          |
| `SHIELDBOM_SERVER_URL`  | variable de entorno | `https://api.shieldbom.com` | Servidor para `scan --sync` (o `--server`)               |
| `~/.shieldbom/vuln.db`  | archivo             | creado por `db update`      | Base de datos local de vulnerabilidades para `--offline` |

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
- Los binarios usan el asignador mimalloc en modo seguro. La CI y el flujo de
  publicación comprueban PIE, Full RELRO y NX en los binarios de Linux con
  [`scripts/verify_elf_hardening.sh`](scripts/verify_elf_hardening.sh).
- Los avisos de seguridad en formato CSAF 2.1 están en [`csaf/`](csaf/).
- Para notificar una vulnerabilidad, véase [SECURITY.md](SECURITY.md).

## Compatibilidad

El flujo de publicación genera estos destinos:

| Sistema | Arquitectura  | Tripleta de destino          |
| ------- | ------------- | ---------------------------- |
| Linux   | x86_64        | `x86_64-unknown-linux-gnu`   |
| Linux   | arm64         | `aarch64-unknown-linux-musl` |
| macOS   | Apple Silicon | `aarch64-apple-darwin`       |
| Windows | x86_64        | `x86_64-pc-windows-msvc`     |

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

El espacio de trabajo tiene tres crates: `crates/shieldbom-core` (analizadores,
búsqueda, informes), `crates/shieldbom-cli` (el binario `shieldbom`) y
`crates/shieldbom-server` (una API HTTP). Además de las pruebas unitarias y de
integración, el repositorio incluye pruebas de propiedades, objetivos de
fuzzing, demostraciones Kani, ejecuciones de Miri, pruebas de mutación, bancos
de pruebas, una batería de API de Bruno (`test/bruno`) y una batería de informes
de Playwright (`test/playwright`). La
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
