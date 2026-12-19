# Guía del desarrollador de bomscan

Esta guía está dirigida a quienes modifican el código fuente de bomscan.
Describe la organización del workspace, las convenciones de código, los
principios de diseño y cada nivel de pruebas de este repositorio, con los
comandos exactos para ejecutarlos.

## Visión general de la arquitectura

bomscan es un workspace de Rust con tres crates miembro. El archivo `Cargo.toml`
de la raíz fija la versión común (0.3.9), la edición (2021), la licencia y todas
las versiones de dependencias en `[workspace.dependencies]`. Los crates miembro
las heredan con `workspace = true`.

| Crate            | Ruta                    | Tipo       | Responsabilidad                                                                                                                                                                |
| ---------------- | ----------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `bomscan-core`   | `crates/bomscan-core`   | biblioteca | Analizadores de SBOM (SPDX JSON y tag-value, CycloneDX JSON y XML), búsqueda de vulnerabilidades (OSV.dev, NVD, CISA KEV), control de licencias, informes, base de datos local |
| `bomscan`        | `crates/bomscan-cli`    | binario    | La línea de comandos `bomscan`: `scan`, `validate`, `db`, `init` y `version`                                                                                                   |
| `bomscan-server` | `crates/bomscan-server` | binario    | La API HTTP de axum que guarda los informes de análisis por cuenta en SQLite; no se publica en crates.io                                                                       |

### Límites entre los crates

- `bomscan-core` contiene toda la lógica de dominio. Sus módulos son `parser`,
  `vuln` (`osv`, `nvd`, `kev`), `license`, `version`, `report` (tabla, JSON,
  SARIF, HTML, informe EU CRA e insignia), `db`, `models`, `errors` y `http`.
- `bomscan-core` tiene una única característica opcional, `cli` (activa por
  defecto). Solo deriva `clap::ValueEnum` para el formato de salida de los
  informes. Los crates de fuzzing usan la biblioteca con
  `default-features = false`.
- `bomscan` (la CLI) procesa los argumentos en `src/cli.rs`, genera la
  estructura del proyecto en `src/init.rs` y llama a `bomscan-core` desde
  `src/main.rs`. No contiene lógica de análisis ni de búsqueda.
- `bomscan-server` solo usa de `bomscan-core` el tipo `models::AnalysisReport`.
  Las rutas están en `src/routes/` (`auth.rs`, `scans.rs`, `mod.rs`), el
  almacenamiento en `src/db.rs` y la conversión de errores en `src/errors.rs`.
- Toda petición HTTPS saliente pasa por `bomscan-core/src/http.rs`.

Los objetivos de fuzzing están en tres workspaces de Cargo independientes bajo
`crates/bomscan-core/`: `fuzz/` (cargo-fuzz), `hfuzz/` (honggfuzz) y `afl/`
(AFL++). Cada uno tiene su propio `Cargo.lock`, de modo que las dependencias de
fuzzing nunca entran en el workspace principal.

### Documentación de arquitectura adicional

La descripción completa de la arquitectura, con las vistas de contexto, de
bloques de construcción, de ejecución y de despliegue, está en la
[documentación arc42](arc42/en/).

## Principios de diseño

Los siguientes principios son visibles en el código. Deben mantenerse al
modificarlo.

- **Entrada acotada.** Los analizadores rechazan un archivo SBOM de más de 50
  MiB antes de leerlo, y también un SBOM con más de 100 000 componentes. El
  servidor limita el tamaño de página de las listas de análisis.
- **Salida saneada.** Cada analizador pasa los nombres de componentes por
  `sanitize_component_name`, que elimina las secuencias de recorrido de rutas.
  Los cuerpos de fuzzing comprueban este invariante.
- **Un cuerpo de fuzzing por analizador.** `bomscan_core::parser::fuzz_drive`
  contiene una función por analizador. Los cuatro motores de fuzzing y la suite
  de proptest llaman a la misma función.
- **Confianza fijada.** Los clientes HTTP usan rustls con el proveedor `ring` y
  solo confían en los certificados raíz de Mozilla incluidos en el binario. No
  se usa el almacén de certificados del sistema operativo.
- **Escrituras por capacidades.** Cada archivo que escribe bomscan pasa por un
  `cap_std::fs::Dir` de `bomscan_core::capfs`. Solo `capfs::open_ambient_dir`
  usa la autoridad ambiental; todo lo que está por debajo recibe un `&Dir`, de
  modo que una ruta con `..` o un enlace simbólico que sale del directorio se
  rechaza. Escribir los archivos nuevos con `capfs`, no con `std::fs`. SQLite
  sigue abriendo `vuln.db` por su ruta. La prueba
  `crates/bomscan-core/tests/capfs_boundary.rs` falla ante un nuevo uso de
  `std::fs` sin comentario `// allow-std-fs: <motivo>`, ante una escritura con
  la autoridad ambiental y ante `ambient_authority` fuera de `capfs.rs`
  (skills/rust-path-security).
- **Binarios endurecidos.** El perfil de release usa LTO completa («fat»), una
  sola unidad de generación de código, `panic = "abort"` y
  `overflow-checks = true`. Ambos binarios usan mimalloc en modo seguro como
  asignador global. Los objetivos Linux reciben PIE, Full RELRO y una pila no
  ejecutable desde `.cargo/config.toml`.
- **Evidencia antes que configuración.** Un indicador de endurecimiento solo se
  da por bueno cuando una comprobación del binario construido lo confirma
  (`scripts/verify_elf_hardening.sh`).
- **Sin conexión por defecto.** `cargo test` no accede a la red. Las pruebas que
  consultan servicios en línea están marcadas con `#[ignore]` y solo se ejecutan
  a petición.

## Convenciones de código

### Formato y análisis estático

El repositorio no tiene `rustfmt.toml` ni `clippy.toml`. Se aplican el estilo
predeterminado de rustfmt y el conjunto de lints predeterminado de Clippy. La CI
rechaza cualquier advertencia de Clippy.

Antes de cada commit, ejecutar estos comandos en la raíz del repositorio:

```bash
cargo fmt --check
```

```bash
cargo clippy -- -D warnings
```

### Configuración de los lints

El `Cargo.toml` de la raíz no tiene una tabla `[workspace.lints]`. El único
ajuste de lints está en `crates/bomscan-core/Cargo.toml`: declara `cfg(kani)`
como configuración esperada, para que los arneses de prueba de Kani no activen
la advertencia `unexpected_cfgs`.

### Estilo de código

`CONTRIBUTING.md` establece estas reglas:

- Seguir las convenciones habituales de Rust; `cargo fmt` impone el formato.
- Mantener las funciones específicas y pequeñas.
- Preferir el manejo explícito de errores a `.unwrap()`.
- Documentar las API públicas con comentarios de documentación.

### Hook de pre-commit

El repositorio incluye un hook de pre-commit de Git en `.githooks/pre-commit`.
En una primera fase corrige lo que se puede corregir: `cargo fmt --all`,
`cargo clippy --fix`, `cargo update --workspace` y, si está instalado,
`lineguard --fix`. En una segunda fase detiene el commit en el primer fallo de
estas comprobaciones: typos, lineguard, lintscout, `cargo fmt --all --check`,
`cargo check`, `cargo clippy` con `-D warnings`, `cargo test --all-targets`,
`cargo test --doc` y `cargo doc --no-deps`. `.githooks/hooks.env` define
`RUST_LINTSCOUT_PATH=crates`.

Para activar el hook en el clon propio:

1. Instalar los componentes rustfmt y Clippy.

   ```bash
   rustup component add rustfmt clippy
   ```

2. Apuntar Git al directorio de hooks versionado.

   ```bash
   git config core.hooksPath .githooks
   ```

3. Opcional: instalar `typos`, `lineguard` y `lintscout`. El hook omite
   `lineguard` y `lintscout` si no están instalados.

Para omitir el hook en un commit, definir `SKIP_RUST_HOOKS=1`. La cabecera de
`.githooks/pre-commit` enumera todos los demás ajustes.

### Auditoría de dependencias

`deny.toml` configura las comprobaciones `advisories` y `bans` de `cargo deny`.
Ninguna tarea de CI las ejecuta; ejecutarlas antes de cada versión:

```bash
cargo deny check advisories bans
```

## Niveles de pruebas

| Nivel                              | Herramienta               | Ubicación                                     | Se ejecuta en la CI                   |
| ---------------------------------- | ------------------------- | --------------------------------------------- | ------------------------------------- |
| Pruebas unitarias y de integración | `cargo test`              | todos los crates                              | `ci.yml`, cada push y PR              |
| Pruebas basadas en propiedades     | proptest                  | `crates/bomscan-core/tests/`                  | `ci.yml`; pasada larga cada noche     |
| Pruebas de respuesta conocida      | `cargo test -- --ignored` | `crates/bomscan-cli/tests/`                   | no                                    |
| Fuzzing (libFuzzer)                | cargo-fuzz                | `crates/bomscan-core/fuzz/`                   | `deep-testing.yml`, cada noche        |
| Fuzzing (honggfuzz)                | cargo-hongg               | `crates/bomscan-core/hfuzz/`                  | `deep-testing.yml`, solo compilación  |
| Fuzzing (AFL++)                    | cargo-afl                 | `crates/bomscan-core/afl/`                    | `deep-testing.yml`, solo compilación  |
| Fuzzing (test-fuzz)                | cargo-test-fuzz 8.1.1     | `parser::fuzz_drive::tf_*`                    | `deep-testing.yml`, 60 s por objetivo |
| Verificación de modelos            | Kani 0.68.0               | `version.rs`, módulo `proofs`                 | `deep-testing.yml`, cada noche        |
| Comportamiento indefinido          | Miri                      | módulos puros de `bomscan-core`               | `deep-testing.yml`, cada noche        |
| Pruebas de mutación                | cargo-mutants             | `bomscan-core`                                | `deep-testing.yml`, mínimo del 90 %   |
| Bancos de pruebas                  | criterion                 | `crates/bomscan-core/benches/sbom.rs`         | no                                    |
| Contrato de la API HTTP            | Bruno                     | `test/bruno/`                                 | `ci.yml`                              |
| Renderizado de informes y a11y     | Playwright con axe-core   | `test/playwright/`                            | `ci.yml`                              |
| Scripts de shell                   | bash -n, ShellCheck, bats | `scripts/`, `test/bruno/`, `test/playwright/` | `ci.yml`                              |
| Endurecimiento de binarios         | `verify_elf_hardening.sh` | `scripts/`                                    | `ci.yml` y `release.yml`              |

`deep-testing.yml` se ejecuta cada noche a las 02:17 UTC y al lanzarlo
manualmente.

[Las secuencias de prueba](Test_Sequences.es.md) indican para cada capa los
comandos ejecutables, el criterio de aprobación y el inventario actual.

## Ejecutar las pruebas unitarias, de integración y de propiedades

1. Ejecutar todas las pruebas de todos los objetivos del workspace.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Ejecutar las pruebas de documentación.

   ```bash
   cargo test --workspace --doc
   ```

Las suites de proptest ejecutan 512 o 1024 casos en una ejecución normal. Para
la pasada larga de la tarea nocturna, definir `PROPTEST_CASES`:

```bash
PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
```

### Pruebas del código que usa la red o `$HOME`

Las pruebas unitarias se ejecutan sin conexión. Tres convenciones permiten
probar sin red el código que habla con OSV.dev, NVD, CISA KEV o la base de datos
local:

- Cada cliente tiene una función privada que recibe la dirección como parámetro:
  `osv::query_batch_at`, `nvd::query_batch_at` (también las cabeceras de la
  petición y la pausa entre peticiones) y `kev::fetch_kev_lookup_at`. La función
  pública solo pasa la dirección real. Las pruebas llaman a la función `*_at`.
- `vuln::test_http` (solo en compilaciones de prueba) ofrece `serve`, que
  responde con una respuesta HTTP predefinida por conexión en `127.0.0.1` y
  después deja de escuchar, `response`, que construye esa respuesta, y
  `block_on`. Una prueba de paginación, de un reintento o de un fallo pasa a
  `serve` la secuencia de respuestas que necesita. Una dirección en la que nada
  escucha produce un error de conexión.
- Las funciones de la base de datos que leen `$HOME` (`default_db_path`,
  `import`, `export`, `info`, `staleness_days`, `lookup_offline`) se prueban en
  `crates/bomscan-core/tests/db_home.rs`. `$HOME` es compartido por todo el
  proceso, así que ese archivo contiene una sola prueba; no añadir una segunda.

Los generadores de informes escriben en un `std::io::Write`.
`report::write_report` recibe la salida y el flujo de errores, de modo que una
prueba genera un informe en dos búferes. `render_with_product` pasa stdout y
stderr. La anulación de `colored` es global; una prueba que la define toma el
bloqueo `COLOUR` de `report::tests`.

### Pruebas de respuesta conocida en línea

Las pruebas de respuesta conocida de
`crates/bomscan-cli/tests/known_answer_live.rs` analizan SBOM pequeños contra
los servicios en línea OSV.dev, NVD y CISA KEV. Comprueban que determinadas CVE
se notifican o no.

**NOTICE:** Estas pruebas envían los nombres y las versiones de los componentes
de los SBOM de prueba a servicios externos. Ejecutarlas solo en un equipo que
tenga permiso para acceder a esos servicios.

```bash
cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
```

## Ejecutar los motores de fuzzing

Los cuatro motores prueban los mismos cuatro objetivos de analizador:
`cyclonedx_json`, `cyclonedx_xml`, `spdx_json` y `spdx_tag_value`. El corpus
inicial está en `crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. Las tareas de
CI de los motores de fuzzing usan la cadena de herramientas nightly.

### cargo-fuzz (libFuzzer)

1. Instalar cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Ir al crate principal.

   ```bash
   cd crates/bomscan-core
   ```

3. Probar un objetivo durante un tiempo fijo. Este ejemplo dura 60 segundos.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json -- -max_total_time=60
   ```

Un fallo se guarda en `crates/bomscan-core/fuzz/artifacts/`. La tarea nocturna
prueba cada objetivo durante 15 minutos.

### honggfuzz

1. Instalar las bibliotecas del sistema (nombres de paquete de Debian y Ubuntu).

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. Instalar cargo-hongg.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. Ir al workspace de honggfuzz.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Probar un objetivo.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### AFL++

1. Instalar cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Ir al workspace de AFL++.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Compilar AFL++ y los objetivos. `--force` vuelve a compilar el runtime LLVM
   de AFL++ cuando se compiló para otra versión nightly de Rust; sin esta
   opción, `cargo afl config` se detiene con "AFL LLVM runtime was already
   built".

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Probar un objetivo a partir del corpus inicial común.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

### test-fuzz

Los envoltorios de test-fuzz son `tf_cyclonedx_json`, `tf_cyclonedx_xml`,
`tf_spdx_json` y `tf_spdx_tag_value` en `parser::fuzz_drive`. El
`cargo-test-fuzz` instalado debe tener la misma versión que la dependencia de
desarrollo `test-fuzz` (8.1.1).

1. Instalar cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Capturar el corpus a partir de los archivos iniciales.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Probar un envoltorio durante 60 segundos. cargo-test-fuzz 8 recibe el
   objetivo como último argumento, con su ruta completa; no tiene la opción
   `--target`. `cargo test-fuzz -p bomscan-core --list` muestra los nombres.
   `--exit-code` desactiva la pantalla de AFL++ y termina con 0 cuando se
   alcanza el límite de tiempo.

   ```bash
   cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 parser::fuzz_drive::tf_spdx_json
   ```

## Ejecutar las comprobaciones formales y dinámicas

### Pruebas formales con Kani

Los arneses de prueba están en el módulo `proofs` de
`crates/bomscan-core/src/version.rs`. Solo se compilan con `cfg(kani)`.

1. Instalar Kani en la versión fijada.

   ```bash
   cargo install --locked kani-verifier --version 0.68.0
   ```

2. Configurar Kani.

   ```bash
   cargo kani setup
   ```

3. Ir al crate principal.

   ```bash
   cd crates/bomscan-core
   ```

4. Ejecutar todas las pruebas formales.

   ```bash
   cargo kani
   ```

### Miri

Miri ejecuta los módulos puros `version`, `license` y `parser`. El código de
SQLite y de red no puede ejecutarse con Miri. Las pruebas que leen entradas muy
grandes están marcadas con `#[cfg_attr(miri, ignore)]`.

1. Instalar el componente Miri para la cadena de herramientas nightly.

   ```bash
   rustup +nightly component add miri
   ```

2. Ejecutar las pruebas con Miri.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### cargo-mutants

La configuración está en `.cargo/mutants.toml`. Usa el perfil de Cargo `mutants`
del `Cargo.toml` de la raíz y ejecuta las pruebas con cargo-nextest. Excluye las
pruebas, los bancos de pruebas, los envoltorios de fuzzing y las pruebas
formales de Kani. La tarea nocturna falla si la puntuación de mutación de
`bomscan-core` es inferior al 90 %.

1. Instalar cargo-mutants y cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Ejecutar los mutantes del crate principal.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

Los resultados están en `mutants.out/`. El archivo `mutants.out/outcomes.json`
contiene el número de mutantes detectados, no detectados, con tiempo agotado y
no viables.

La tarea nocturna calcula la puntuación como detectados / (detectados + no
detectados + tiempo agotado). Los mutantes no viables no cuentan. Una ejecución
completa tarda alrededor de una hora en el runner de CI. Para comprobar un solo
archivo en local, indicar su ruta y dejar que cargo-mutants ejecute solo las
pruebas de la biblioteca:

```bash
cargo mutants -p bomscan-core --file crates/bomscan-core/src/vuln/nvd.rs -j 2 -- --lib
```

`mutants.out/missed.txt` enumera los mutantes que ninguna prueba detectó. Falta
una prueba cuando un mutante no detectado cambia algo que un usuario puede
observar. Algunos mutantes no pueden cambiar el comportamiento, por ejemplo `|`
por `^` en bits que nunca se solapan; esos se dejan.

## Ejecutar los bancos de pruebas

Los bancos de pruebas de criterion en `crates/bomscan-core/benches/sbom.rs`
miden las rutas críticas de un análisis con 10, 100, 1000 y 10.000 componentes.
Sirven para comparar un cambio con una referencia guardada en una máquina sin
carga. No deben usarse como condición de fusión.

1. Guardar una referencia antes del cambio.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Hacer el cambio.

3. Comparar con la referencia.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

## Ejecutar las suites de extremo a extremo

### Pruebas de la API con Bruno

La colección de Bruno en `test/bruno/collections/` comprueba el contrato HTTP de
`bomscan-server` en tres carpetas: `auth`, `health` y `scans`. El script
`test/bruno/run.sh` no inicia el servidor. Necesita `node` y `npm` y ejecuta la
CLI de Bruno fijada (`@usebruno/cli@3.2.2`) mediante `npm`. Todas las opciones
están en la [referencia del script](../test/bruno/run.README.md).

El servidor crea `bomscan-server.db` en su directorio de trabajo y escucha en el
puerto 3000. Iniciarlo en un directorio temporal, para que la base de datos de
prueba no ensucie el clon.

1. Compilar el servidor.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Guardar la ruta del repositorio.

   ```bash
   repo="$(pwd)"
   ```

3. Ir a un directorio temporal nuevo.

   ```bash
   cd "$(mktemp -d)"
   ```

4. Iniciar el servidor en segundo plano.

   ```bash
   "${repo}/target/debug/bomscan-server" &
   ```

5. Volver al repositorio.

   ```bash
   cd "${repo}"
   ```

6. Comprobar que el servidor responde. La salida esperada es `ok`.

   ```bash
   curl --silent --fail http://127.0.0.1:3000/health
   ```

7. Ejecutar la colección con el entorno `development`.

   ```bash
   bash test/bruno/run.sh development
   ```

8. Detener el servidor.

   ```bash
   kill %1
   ```

El código de salida 0 indica que todas las carpetas han pasado y han ejecutado
todas sus peticiones. Los informes JUnit y JSON están en `test/bruno/results/`,
salvo que `BRUNO_RESULTS_DIR` indique otro directorio.

### Pruebas de informes con Playwright

La suite de Playwright comprueba el informe HTML y el informe EU CRA en
Chromium, Firefox y WebKit: renderizado, inyección de scripts, ausencia de
peticiones externas y WCAG 2.2 AA con axe-core. El script
`test/playwright/run.sh` construye una base de datos de vulnerabilidades de
prueba a partir de `test/fixtures/vuln-db.sql`, genera cuatro informes sin
conexión, los sirve por HTTPS con un certificado de desarrollo local y ejecuta
la suite. Necesita `node`, `sqlite3`, `openssl` y `curl`. Todas las opciones
están en la [referencia del script](../test/playwright/run.README.md).

1. Compilar la CLI.

   ```bash
   cargo build --locked -p bomscan
   ```

2. Ir al directorio de la suite.

   ```bash
   cd test/playwright
   ```

3. Instalar los paquetes de npm fijados.

   ```bash
   npm ci
   ```

4. Instalar los tres navegadores.

   ```bash
   npm run install:browser
   ```

5. Comprobar los tipos de la suite.

   ```bash
   npm run typecheck
   ```

6. Volver a la raíz del repositorio.

   ```bash
   cd ../..
   ```

7. Generar los informes y ejecutar la suite.

   ```bash
   bash test/playwright/run.sh
   ```

El código de salida 0 indica que todas las pruebas han pasado. Para ver el
informe HTML de la última ejecución, ejecutar `npm run report` en
`test/playwright`.

## Ejecutar las comprobaciones de shell y de endurecimiento

### Scripts de shell y pruebas bats asociadas

Cada script de Bash tiene un archivo de pruebas `.bats` y un archivo
`.README.md` asociados. Los archivos bats necesitan bats 1.5.0 o posterior.

1. Comprobar la sintaxis de los scripts.

   ```bash
   bash -n scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

2. Ejecutar ShellCheck con todas las comprobaciones opcionales.

   ```bash
   shellcheck -o all scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

3. Ejecutar las pruebas bats.

   ```bash
   bats scripts/verify_elf_hardening.bats test/bruno/run.bats test/playwright/run.bats
   ```

### Comprobación del endurecimiento ELF

`scripts/verify_elf_hardening.sh` lee ejecutables ELF de Linux con `readelf` y
comprueba cuatro propiedades: PIE, RELRO, Full RELRO y una pila no ejecutable.
Necesita GNU binutils y se ejecuta en Linux. Los detalles están en la
[referencia del script](../scripts/verify_elf_hardening.README.md).

1. Compilar los binarios de release para el objetivo Linux.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Comprobar los dos binarios.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

El código de salida 0 indica que cada binario ha superado las cuatro
comprobaciones. El código de salida 1 indica que al menos una comprobación ha
fallado. El flujo de release ejecuta la misma comprobación en cada binario de
Linux antes de empaquetarlo.

## Avisos de seguridad

Los avisos de seguridad son documentos CSAF 2.1 ubicados en
`csaf/<year>/<number>/bomscan-sa-<year>-<number>.json`. Junto a cada aviso hay
cinco archivos de sumas de comprobación, con los sufijos `.sha-256`, `.sha-512`,
`.sha3-512`, `.shake256-512` y `.blake3-512`. Este repositorio no contiene
ningún script que genere avisos ni sumas de comprobación. Las vulnerabilidades
se notifican como se describe en la [política de seguridad](../SECURITY.md).

## Proceso de contribución

La [guía de contribución](../CONTRIBUTING.md) es la referencia. En resumen:

1. Abrir primero una incidencia para cualquier cambio no trivial.
2. Hacer un fork del repositorio y crear una rama de funcionalidad a partir de
   `master`.
3. Escribir pruebas para el comportamiento nuevo. Para una corrección de
   errores, añadir una prueba de regresión.
4. Ejecutar `cargo fmt`, `cargo clippy -- -D warnings` y `cargo test`.
5. Abrir una pull request que explique qué ha cambiado y por qué.

La CI (`.github/workflows/ci.yml`) ejecuta en cada pull request las tareas de
formato, Clippy, pruebas, endurecimiento ELF, shell, Bruno y Playwright. Una
pull request debe superarlas todas. El [registro de cambios](../CHANGELOG.md)
enumera los cambios de cada versión.

## Documentos relacionados

- [README del repositorio](../README.md)
- [Guía de contribución](../CONTRIBUTING.md)
- [Política de seguridad](../SECURITY.md)
- [Registro de cambios](../CHANGELOG.md)
- [SBOM de ejemplo](../examples/README.md)
- [Documentación de arquitectura arc42](arc42/en/)

## Referencias

Especificaciones:

- [Especificación SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Visión general de la especificación CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentación de la API de OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Catálogo de CISA de Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [Especificación OASIS CSAF 2.1](https://docs.oasis-open.org/csaf/csaf/v2.1/)
- [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Herramientas y bibliotecas:

- [El libro de Cargo](https://doc.rust-lang.org/cargo/)
- [Documentación de rustfmt](https://rust-lang.github.io/rustfmt/)
- [Documentación de Clippy](https://doc.rust-lang.org/clippy/)
- [Documentación de Git (`core.hooksPath`)](https://git-scm.com/doc)
- [Corrector ortográfico typos](https://github.com/crate-ci/typos)
- [axum: el framework HTTP del servidor](https://docs.rs/axum/latest/axum/)
- [rustls: la biblioteca TLS de los clientes HTTP](https://docs.rs/rustls/latest/rustls/)
- [mimalloc: el asignador y su modo seguro](https://github.com/microsoft/mimalloc)
- [El libro de proptest](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [honggfuzz](https://github.com/google/honggfuzz)
- [cargo-hongg (crate `hongg`)](https://docs.rs/hongg)
- [Documentación de AFL++](https://aflplus.plus/docs/)
- [Rust Fuzz Book: afl.rs](https://rust-fuzz.github.io/book/afl.html)
- [test-fuzz](https://github.com/trailofbits/test-fuzz)
- [Documentación de Kani Rust Verifier](https://model-checking.github.io/kani/)
- [Miri](https://github.com/rust-lang/miri)
- [Documentación de cargo-mutants](https://mutants.rs/)
- [cargo-nextest](https://nexte.st/)
- [Guía del usuario de Criterion.rs](https://bheisler.github.io/criterion.rs/book/)
- [Documentación de la CLI de Bruno](https://docs.usebruno.com/bru-cli/overview)
- [Documentación de Playwright Test](https://playwright.dev/docs/intro)
- [axe-core para Playwright](https://playwright.dev/docs/accessibility-testing)
- [Documentación de bats-core](https://bats-core.readthedocs.io/)
- [ShellCheck](https://www.shellcheck.net/)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [Manual de curl](https://curl.se/docs/manpage.html)

Documentos relacionados en este repositorio:

- [Secuencias de prueba](Test_Sequences.es.md)
- [Referencia de bomscan: comandos, opciones y API HTTP](../REFERENCE.md)
- [Guía del usuario](User_Guide.es.md)
- [Guía del administrador](Administrator_Guide.es.md)
- [Guía de contribución](../CONTRIBUTING.md)
- [Documentación de arquitectura arc42](arc42/en/)
