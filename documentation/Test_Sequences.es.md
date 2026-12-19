# Secuencias de prueba de bomscan

Este documento es la fuente de referencia, mantenida a mano, de las secuencias
de prueba ejecutables del espacio de trabajo de bomscan. Cada sección numerada
describe una capa de prueba. Indica el propósito, los requisitos previos y los
comandos. También indica el criterio de aprobación, la tarea de CI y el
inventario actual. La sección §13 enumera lo que exige la Definition of done de
ndaal y que todavía falta en este repositorio.

Ejecutar todos los comandos desde la raíz del repositorio, salvo que un paso
indique otro directorio. Actualizar este documento en el mismo cambio que añade,
elimina o renombra una prueba, un objetivo de fuzzing, una prueba formal o una
suite.

## Visión general

Las capas forman una pirámide. Las capas rápidas de la base se ejecutan en cada
pull request. Las capas lentas y profundas de la cima se ejecutan cada noche o a
mano.

| §   | Capa                              | Herramienta               | Inventario                          | Se ejecuta en CI                       |
| --- | --------------------------------- | ------------------------- | ----------------------------------- | -------------------------------------- |
| §1  | Unitarias y de integración        | `cargo test`              | 604 pruebas                         | `ci.yml`, tarea `test`                 |
| §2  | Basadas en propiedades            | proptest                  | 26 propiedades en 3 archivos        | `ci.yml`; pasada de `deep-testing.yml` |
| §3  | Known-answer en vivo              | `cargo test -- --ignored` | 4 pruebas                           | no                                     |
| §4  | Bancos de pruebas                 | criterion                 | 3 grupos en 1 archivo               | no                                     |
| §5  | Fuzzing                           | 4 motores                 | 4 objetivos por motor               | `deep-testing.yml`                     |
| §6  | Verificación de modelos           | Kani 0.68.0               | 4 pruebas formales                  | `deep-testing.yml`, tarea `kani`       |
| §7  | Comportamiento indefinido         | Miri                      | 3 módulos puros                     | `deep-testing.yml`, tarea `miri`       |
| §8  | Pruebas de mutación               | cargo-mutants             | `bomscan-core`, mínimo 90 %         | `deep-testing.yml`, tarea `mutants`    |
| §9  | Contrato de la API HTTP           | Bruno                     | 32 peticiones, 100 aserciones       | `ci.yml`, tarea `bruno`                |
| §10 | Representación de informes y a11y | Playwright con axe-core   | 30 pruebas en 3 navegadores         | `ci.yml`, tarea `playwright`           |
| §11 | Scripts de shell                  | bash -n, ShellCheck, bats | 3 scripts, 183 pruebas bats         | `ci.yml`, tarea `shell`                |
| §12 | Endurecimiento de binarios        | `verify_elf_hardening.sh` | 2 destinos, 4 controles por binario | `ci.yml`, tarea `elf-hardening`        |

`ci.yml` se ejecuta en cada push a `master` y en cada pull request.
`deep-testing.yml` se ejecuta cada noche a las 02:17 UTC y al lanzarlo a mano.

## §1 Pruebas unitarias y de integración

### Propósito

Las pruebas unitarias comprueban las funciones de los tres crates. Cubren el
análisis de SBOM, la comparación de versiones y rangos, y los clientes de
OSV.dev, NVD y CISA KEV. También cubren las comprobaciones de licencias, los
generadores de informes, la CLI y el servidor HTTP. Se ejecutan sin conexión.

### Requisitos previos

- La cadena de herramientas estable de Rust.

### Secuencia

1. Ejecutar todas las pruebas de todos los objetivos del espacio de trabajo.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Ejecutar las pruebas de documentación. La pasada `--all-targets` no las
   incluye, por eso esta pasada es obligatoria.

   ```bash
   cargo test --workspace --doc
   ```

### Criterio de aprobación

Ambos comandos terminan con el código 0. Cada línea `test result:` muestra
`0 failed`. El número de pruebas ignoradas es 6: las 4 pruebas en vivo de la §3
y las 2 pruebas en vivo de autoactualización de
`crates/bomscan-cli/tests/updater_live.rs`.

### CI

`ci.yml`, tarea `test`, ejecuta ambos comandos en cada pull request.

### Inventario

| Crate            | Ubicación                                                                                                         | Pruebas |
| ---------------- | ----------------------------------------------------------------------------------------------------------------- | ------- |
| `bomscan-core`   | módulos de `src/`                                                                                                 | 445     |
| `bomscan-core`   | `tests/capfs_boundary.rs`, `tests/db_home.rs`, `tests/test_path_security.rs`                                      | 64      |
| `bomscan` (CLI)  | `src/` (biblioteca y binario)                                                                                     | 45      |
| `bomscan` (CLI)  | `tests/capfs_cli.rs`, `offline_db_cli.rs`, `self_update_is_mandatory.rs`, `update_cli.rs`, `updater_transport.rs` | 42      |
| `bomscan-server` | `src/`                                                                                                            | 8       |

Las 445 pruebas de los módulos de `bomscan-core` incluyen 8 pruebas que el
atributo `test_fuzz` genera para los 4 envoltorios test-fuzz de la §5.4. Las
pruebas de los clientes de OSV.dev, NVD y CISA KEV reciben las respuestas de un
servidor HTTP local (`vuln::test_http`), por lo que también se ejecutan sin
conexión. Las 26 propiedades de proptest de la §2 y las pruebas en vivo
ignoradas de la §3 no figuran en esta tabla.

El espacio de trabajo aún no tiene pruebas de documentación. La pasada `--doc`
se ejecuta e informa de 0 pruebas. Mantener la pasada, para que un nuevo ejemplo
de documentación quede probado.

## §2 Pruebas basadas en propiedades

### Propósito

Las suites de proptest codifican invariantes, no ejemplos aislados. Generan
entradas, comprueban cada invariante y reducen un fallo a una entrada mínima. La
suite de analizadores llama a los mismos cuerpos `parser::fuzz_drive` que los
cuatro motores de fuzzing de la §5. Así, la puerta rápida `cargo test` cubre
también el contrato de fuzzing.

### Requisitos previos

- La cadena de herramientas estable de Rust.

### Secuencia

1. Ejecutar las tres suites con su número de casos predeterminado.

   ```bash
   cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

2. Opcional: ejecutar la pasada larga de la tarea nocturna.

   ```bash
   PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

### Criterio de aprobación

El comando termina con el código 0 y muestra `0 failed` para cada suite. Cuando
falla una propiedad, proptest escribe la entrada reducida en un archivo
`*.proptest-regressions` junto a la suite. Confirmar ese archivo con la
corrección. Las ejecuciones siguientes reproducen primero la entrada guardada.

### CI

- `ci.yml`, tarea `test`, ejecuta las suites con su número de casos
  predeterminado.
- `deep-testing.yml`, tarea `proptest-long`, las ejecuta con
  `PROPTEST_CASES=4096`.

### Inventario

Todas las suites están en `crates/bomscan-core/tests/`.

| Archivo               | Propiedades | Casos predeterminados | Invariantes                                                                                                                                                                                                              |
| --------------------- | ----------- | --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `proptest_version.rs` | 14          | 1024                  | el análisis de versiones nunca entra en pánico; la representación va y vuelve; el orden coincide con la igualdad, es antisimétrico y transitivo; límites de rangos; coincidencia de proveedores; CPE 2.2 y 2.3 coinciden |
| `proptest_license.rs` | 4           | 1024                  | cada problema queda contabilizado; una licencia ausente se notifica una vez; las licencias permisivas y propias no generan nada; el copyleft se detecta dentro de expresiones SPDX                                       |
| `proptest_parser.rs`  | 8           | 512                   | los cuatro analizadores son totales sobre bytes arbitrarios; los nombres de componentes con recorrido de rutas no superan ninguno de los cuatro analizadores                                                             |

`proptest_version.proptest-regressions` contiene dos casos de fallo guardados.

## §3 Pruebas known-answer en vivo

### Propósito

Las pruebas known-answer analizan SBOM pequeños contra los servicios en vivo
OSV.dev, NVD y CISA KEV. Comprueban que determinados CVE se notifican o no se
notifican. No comprueban totales, porque NVD cambia cada día. Estas pruebas
encuentran lagunas que las pruebas unitarias sin conexión no encuentran, por
ejemplo un formato de versión que la comparación no trata.

**NOTICE:** Estas pruebas envían los nombres y las versiones de los componentes
de los SBOM de prueba a OSV.dev, NVD y CISA KEV. Una política del equipo puede
prohibir este tráfico. Ejecutar las pruebas solo en un equipo que tenga permiso
para acceder a esos servicios.

### Requisitos previos

- La cadena de herramientas estable de Rust.
- Acceso de red a OSV.dev, NVD y CISA KEV.
- Opcional: una clave de API de NVD en `BOMSCAN_NVD_API_KEY`. Sin clave, NVD
  permite pocas peticiones y un análisis puede detenerse por un límite de tasa.

### Secuencia

1. Opcional: definir la propia clave de API de NVD.

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-nvd-api-key>'
   ```

2. Ejecutar las pruebas ignoradas de una en una.

   ```bash
   cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
   ```

### Criterio de aprobación

El comando termina con el código 0 y muestra `4 passed`. Un análisis incompleto
(código de salida 2 de `bomscan`) hace fallar la prueba. En la mayoría de los
casos la causa es el límite de tasa de NVD: definir `BOMSCAN_NVD_API_KEY` y
ejecutar las pruebas de nuevo.

### CI

Ningún workflow ejecuta estas pruebas. Son `#[ignore]` de forma predeterminada.

### Inventario

`crates/bomscan-cli/tests/known_answer_live.rs` contiene 4 pruebas. Los fixtures
están en `crates/bomscan-cli/tests/fixtures/known-answer/`.

| Prueba                                 | Fixture                           |
| -------------------------------------- | --------------------------------- |
| `openssl_3_0_8_generic`                | `openssl-3.0.8-generic.cdx.json`  |
| `openssl_1_1_1k_conan`                 | `openssl-1.1.1k-conan.cdx.json`   |
| `openssl_1_0_1f_generic_heartbleed`    | `openssl-1.0.1f-generic.cdx.json` |
| `openssl_1_0_1g_generic_no_heartbleed` | `openssl-1.0.1g-generic.cdx.json` |

## §4 Bancos de pruebas

### Propósito

Los bancos de pruebas de criterion miden las rutas críticas de un análisis.
Sirven para saber si una optimización funciona, en una máquina tranquila, frente
a una línea base guardada. No usarlos como puerta de fusión: un ejecutor de CI
compartido tiene demasiado ruido para comparar tiempos reales.

### Requisitos previos

- La cadena de herramientas estable de Rust.
- Una máquina tranquila. No ejecutar otras tareas pesadas durante la medición.

### Secuencia

1. Guardar una línea base antes del cambio.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Hacer el cambio.

3. Comparar con la línea base.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

### Criterio de aprobación

No hay un criterio de aprobación automático. Leer la variación que criterion
notifica para cada banco de pruebas. Una regresión fuera del umbral de ruido
necesita una justificación antes de fusionar el cambio.

### CI

Ningún workflow ejecuta los bancos de pruebas.

### Inventario

`crates/bomscan-core/benches/sbom.rs` construye sus entradas a partir de los
SBOM de ejemplo de `examples/`, con 10, 100, 1000 y 10.000 componentes.

| Grupo           | Bancos de pruebas                                         |
| --------------- | --------------------------------------------------------- |
| `parse_sbom`    | `cyclonedx_json` y `spdx_json`, uno por tamaño de entrada |
| `version`       | `semver_parse`, `range_contains`                          |
| `license_check` | uno por tamaño de entrada                                 |

## §5 Fuzzing

### Propósito

Los cuatro analizadores de SBOM leen entradas no fiables. Cuatro motores de
fuzzing buscan entradas que hagan entrar en pánico o bloquear a un analizador, o
que le hagan aceptar una salida insegura. Cada motor llama a los mismos cuerpos
de `parser::fuzz_drive`. Cada cuerpo ignora los bytes que no son UTF-8 y analiza
el texto. Entra en pánico a propósito cuando un SBOM analizado incumple un
invariante, por ejemplo un nombre de componente con recorrido de rutas. Así, un
fuzzer notifica una salida insegura como un fallo.

### Inventario

| Motor           | Ubicación                    | Objetivos                                                                                |
| --------------- | ---------------------------- | ---------------------------------------------------------------------------------------- |
| cargo-fuzz      | `crates/bomscan-core/fuzz/`  | `fuzz_cyclonedx_json`, `fuzz_cyclonedx_xml`, `fuzz_spdx_json`, `fuzz_spdx_tag_value`     |
| honggfuzz       | `crates/bomscan-core/hfuzz/` | `hfuzz_cyclonedx_json`, `hfuzz_cyclonedx_xml`, `hfuzz_spdx_json`, `hfuzz_spdx_tag_value` |
| AFL++           | `crates/bomscan-core/afl/`   | `afl_cyclonedx_json`, `afl_cyclonedx_xml`, `afl_spdx_json`, `afl_spdx_tag_value`         |
| test-fuzz 8.1.1 | `parser::fuzz_drive`         | `tf_cyclonedx_json`, `tf_cyclonedx_xml`, `tf_spdx_json`, `tf_spdx_tag_value`             |

El corpus inicial está en `crates/bomscan-core/fuzz/corpus/fuzz_<target>/`.
Tiene 10 archivos: 6 para `cyclonedx_json`, 2 para `spdx_json` y 1 para cada uno
de `cyclonedx_xml` y `spdx_tag_value`. Los espacios de trabajo de honggfuzz y
AFL++ tienen sus propios `Cargo.toml` y `Cargo.lock`.

### Requisitos previos

- La cadena de herramientas nightly de Rust.
- Para honggfuzz: las bibliotecas del sistema `binutils-dev` y `libunwind-dev`
  (nombres de paquete de Debian y Ubuntu).

### Criterio de aprobación

Para cada motor: la ejecución se detiene en el límite de tiempo y no notifica
ningún fallo. Una entrada que provoca un fallo es un caso de prueba. Añadirla al
corpus o a una prueba unitaria y después corregir el analizador.

### CI

| Motor      | Workflow y tarea                   | Qué hace la tarea                                       |
| ---------- | ---------------------------------- | ------------------------------------------------------- |
| cargo-fuzz | `deep-testing.yml`, tarea `fuzz`   | hace fuzzing de cada objetivo durante 15 minutos        |
| honggfuzz  | `deep-testing.yml`, `fuzz-engines` | compila los objetivos                                   |
| AFL++      | `deep-testing.yml`, `fuzz-engines` | compila los objetivos                                   |
| test-fuzz  | `deep-testing.yml`, `fuzz-engines` | captura el corpus, hace fuzzing de cada envoltorio 60 s |

Si falla, la tarea `fuzz` sube las entradas que provocan fallos como artefacto
`fuzz-artifacts-<target>`.

### §5.1 cargo-fuzz (libFuzzer)

1. Instalar cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Ir al crate principal.

   ```bash
   cd crates/bomscan-core
   ```

3. Crear un directorio de trabajo para las nuevas entradas del corpus.

   ```bash
   mkdir -p /tmp/corpus
   ```

4. Hacer fuzzing de un objetivo durante 15 minutos, como la tarea nocturna. Usar
   el corpus inicial como segundo directorio de corpus.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json /tmp/corpus fuzz/corpus/fuzz_cyclonedx_json -- -max_total_time=900
   ```

5. Repetir los pasos 3 y 4 para `cyclonedx_xml`, `spdx_json` y `spdx_tag_value`.

cargo-fuzz escribe una entrada que provoca un fallo en
`crates/bomscan-core/fuzz/artifacts/`.

### §5.2 honggfuzz

1. Instalar las bibliotecas del sistema.

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. Instalar cargo-hongg.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. Ir al espacio de trabajo de honggfuzz.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Compilar los objetivos. Este es el paso que ejecuta la tarea nocturna.

   ```bash
   cargo build
   ```

5. Hacer fuzzing de un objetivo. Detener la ejecución con Ctrl+C.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### §5.3 AFL++

1. Instalar cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Ir al espacio de trabajo de AFL++.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Compilar AFL++ y los objetivos. Este es el paso que ejecuta la tarea
   nocturna.

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Hacer fuzzing de un objetivo desde el corpus inicial compartido. Detener la
   ejecución con Ctrl+C.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

AFL++ escribe las entradas que provocan fallos en `out/default/crashes/`.

### §5.4 test-fuzz

El `cargo-test-fuzz` instalado debe tener la misma versión que la dependencia de
desarrollo `test-fuzz` (8.1.1).

1. Instalar cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Capturar el corpus a partir de los archivos iniciales. La prueba unitaria
   `parser::tests::test_fuzz_wrappers_take_the_seed_corpus` llama a cada
   envoltorio con el corpus inicial.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Hacer fuzzing de cada envoltorio durante 60 segundos, como la tarea nocturna.

   ```bash
   for t in tf_cyclonedx_json tf_cyclonedx_xml tf_spdx_json tf_spdx_tag_value; do cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 "parser::fuzz_drive::$t"; done
   ```

## §6 Verificación de modelos con Kani

### Propósito

Kani demuestra propiedades de la comparación de versiones para todas las
entradas dentro de un límite, no solo para muestras. Un orden de versiones o una
comprobación de rangos erróneos hace que el escáner notifique un CVE para una
versión corregida o pase por alto una versión vulnerable.

### Requisitos previos

- Kani 0.68.0. Usar esta versión fijada.
- Las pruebas formales solo compilan con `cfg(kani)`. `cargo test` no las
  ejecuta.

### Secuencia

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

### Criterio de aprobación

El comando termina con el código 0. Kani notifica `VERIFICATION:- SUCCESSFUL`
para cada arnés y termina con esta línea de resumen:

```text
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

### CI

`deep-testing.yml`, tarea `kani`, ejecuta la misma secuencia cada noche.

### Inventario

Los 4 arneses de prueba formal están en el módulo `proofs` de
`crates/bomscan-core/src/version.rs`.

| Prueba formal                       | Propiedad y límite                                                                 |
| ----------------------------------- | ---------------------------------------------------------------------------------- |
| `order_agrees_with_eq`              | `Ord` coincide con `Eq` y es antisimétrico; cuatro segmentos en 0..=255            |
| `half_open_range_agrees_with_order` | `[lo, hi)` contiene `v` exactamente cuando `lo <= v < hi`; segmentos en 0..=255    |
| `unparsed_range_matches_nothing`    | un rango con un límite no analizado no coincide con nada; cualquier forma de rango |
| `numeric_part_is_total`             | `parse_numeric_part` nunca entra en pánico; toda entrada de exactamente 3 bytes    |

## §7 Comportamiento indefinido con Miri

### Propósito

Miri ejecuta las pruebas en un intérprete que detecta comportamiento indefinido,
por ejemplo un acceso fuera de límites o un puntero no válido. Ejecuta los
módulos puros `version`, `license` y `parser` de `bomscan-core`. SQLite (código
C) y el código de red no pueden ejecutarse con Miri.

### Requisitos previos

- La cadena de herramientas nightly de Rust con el componente `miri`.

### Secuencia

1. Instalar el componente Miri.

   ```bash
   rustup +nightly component add miri
   ```

2. Ejecutar las pruebas de los módulos puros con Miri. El comando omite las
   pruebas de test-fuzz, porque inician procesos.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### Criterio de aprobación

El comando termina con el código 0. Miri no notifica ningún comportamiento
indefinido.

### CI

`deep-testing.yml`, tarea `miri`, ejecuta el mismo comando cada noche.

### Inventario

Dos pruebas leen entradas muy grandes y son demasiado lentas en el intérprete.
Llevan el atributo `#[cfg_attr(miri, ignore)]`, por lo que Miri las omite:

- `parser::tests::file_size_limit_is_inclusive`
- `parser::tests::component_limit_is_inclusive`

`cargo test` (§1) ejecuta ambas pruebas.

## §8 Pruebas de mutación con cargo-mutants

### Propósito

cargo-mutants modifica el código fuente en pasos pequeños, por ejemplo sustituye
`==` por `!=`, y ejecuta las pruebas para cada modificación (un mutante). Un
mutante que ninguna prueba detecta revela una laguna de pruebas. La cobertura de
líneas no puede revelar esta laguna.

### Requisitos previos

- La cadena de herramientas estable de Rust.
- cargo-mutants y cargo-nextest. `.cargo/mutants.toml` define
  `test_tool = "nextest"`.
- El perfil de Cargo `mutants` en el `Cargo.toml` raíz. Hereda de `test` y
  desactiva la información de depuración.
- Algunas horas de tiempo de máquina. La tarea nocturna tiene un límite de 360
  minutos.

### Secuencia

1. Instalar cargo-mutants y cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Ejecutar los mutantes del crate principal.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

3. Calcular la puntuación de mutación a partir de `mutants.out/outcomes.json`.

   ```bash
   jq '100 * .caught / (.caught + .missed + .timeout)' mutants.out/outcomes.json
   ```

4. Leer `mutants.out/missed.txt`. Para cada mutante no detectado, escribir una
   prueba que falle con ese mutante.

### Criterio de aprobación

La puntuación de mutación `caught / (caught + missed + timeout)` es del 90 % o
más. Los mutantes no viables (mutantes que no compilan) no cuentan para la
puntuación.

### CI

`deep-testing.yml`, tarea `mutants`, ejecuta el paso 2 cada noche, calcula la
puntuación y falla por debajo del 90 %. La tarea sube `mutants.out/` como
artefacto `mutants-out`.

### Inventario

`.cargo/mutants.toml` excluye de la mutación estas rutas y funciones:

- los scripts de compilación, las pruebas, los bancos de pruebas y los ejemplos;
- los espacios de trabajo de fuzzing `fuzz/`, `hfuzz/` y `afl/`;
- las implementaciones de `Debug` y `Display`;
- las pruebas formales de Kani (`proofs::`), porque solo `cargo kani` las
  ejecuta;
- los cuerpos de fuzzing (`fuzz_drive::`), porque su única comprobación es «sin
  pánico».

La ejecución nocturna del 19 de diciembre de 2026 sobre el commit `7fd92fb`
midió un 76 % en todo `bomscan-core`: 787 mutantes, 538 detectados, 167 no
detectados, 3 con tiempo agotado y 79 no viables. Está por debajo del mínimo,
así que la tarea falló. La mayoría de los mutantes no detectados estaban en los
clientes de OSV.dev, NVD y CISA KEV, en los generadores de informes y en las
funciones de la base de datos basadas en `$HOME`; las pruebas añadidas después
de esa ejecución van dirigidas a ellos. Una ejecución parcial anterior midió un
99 % solo en `version.rs`, `parser/mod.rs` y `license/mod.rs` (109 mutantes, 98
detectados, 0 no detectados, 1 con tiempo agotado, 10 no viables).

La ejecución sobre el commit `224ccfa`, con esas pruebas, midió 96,9 %: 858
mutantes, 742 detectados, 18 no detectados, 6 timeouts y 92 no viables. 13 de
los 18 no detectados están en funciones que solo pasan la dirección real de
OSV.dev, NVD o CISA KEV, o la salida estándar real, a una función probada
(`query_batch`, `fetch_kev_lookup`, `match_vulnerabilities`, `render`). 2 no
pueden cambiar el comportamiento. Las pruebas para los otros 3 se añadieron
después de esa ejecución.

## §9 Contrato de la API HTTP con Bruno

### Propósito

La colección de Bruno comprueba el contrato HTTP de `bomscan-server`: códigos de
estado, cuerpos de error, autenticación, aislamiento de cuentas, paginación,
límites de tamaño y rutas desconocidas. Todas las opciones de
`test/bruno/run.sh` están en
[la referencia del ejecutor](../test/bruno/run.README.md).

### Requisitos previos

- La cadena de herramientas estable de Rust.
- `node`, `npm` y `curl`. El ejecutor lanza la CLI de Bruno fijada
  (`@usebruno/cli@3.2.2`) mediante `npm`.
- El puerto 3000 en `127.0.0.1` está libre.

El ejecutor no inicia el servidor. El servidor crea `bomscan-server.db` en su
directorio de trabajo. Iniciarlo en un directorio temporal, para que la base de
datos de prueba no ensucie el clon.

### Secuencia

1. Compilar el servidor.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Guardar la ruta del repositorio.

   ```bash
   repo="$(pwd)"
   ```

3. Ir a un nuevo directorio temporal.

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

### Criterio de aprobación

`run.sh` termina con el código 0. Cada carpeta debe aprobar, y el número de
peticiones que ejecutó la CLI de Bruno debe ser igual al número de archivos
`.bru` de la carpeta. Una ejecución truncada falla. Los informes JUnit y JSON
están en `test/bruno/results/`, salvo que `BRUNO_RESULTS_DIR` defina otro
directorio.

### CI

`ci.yml`, tarea `bruno`, compila el servidor, lo inicia, espera a `/health`,
ejecuta `bash test/bruno/run.sh --no-emoji development` y detiene el servidor.
La tarea sube los informes como artefacto `bruno-results`.

### Inventario

La colección está en `test/bruno/collections/`. El entorno es
`test/bruno/environments/development.bru`.

| Carpeta  | Peticiones | Aserciones de prueba | Alcance                                                                              |
| -------- | ---------- | -------------------- | ------------------------------------------------------------------------------------ |
| `auth`   | 8          | 27                   | registro, entrada duplicada y no válida, método incorrecto, límite de tamaño         |
| `health` | 3          | 9                    | comprobación de estado, método incorrecto, ruta desconocida                          |
| `scans`  | 21         | 64                   | credenciales, creación, consulta, listado, paginación, aislamiento, límite de tamaño |
| Total    | 32         | 100                  |                                                                                      |

## §10 Representación de informes y accesibilidad con Playwright

### Propósito

bomscan no tiene interfaz web. Su salida para el navegador es el informe de
análisis HTML y el informe CRA de la UE. La suite de Playwright comprueba ambos
informes en Chromium, Firefox y WebKit: el contenido, la inyección de scripts,
la ausencia de peticiones externas y WCAG 2.2 AA con axe-core. Todas las
opciones de `test/playwright/run.sh` están en
[la referencia del ejecutor](../test/playwright/run.README.md).

### Requisitos previos

- La cadena de herramientas estable de Rust.
- `node`, `npm`, `sqlite3`, `openssl` y `curl`.
- El puerto 8443 está libre. `PLAYWRIGHT_PORT` define otro puerto.

El ejecutor construye una base de datos de vulnerabilidades de prueba a partir
de `test/fixtures/vuln-db.sql` en un `HOME` temporal. Genera cuatro informes sin
conexión, los sirve por HTTPS con un certificado de desarrollo local, ejecuta la
suite y detiene el servidor.

### Secuencia

1. Compilar la CLI.

   ```bash
   cargo build --locked -p bomscan
   ```

2. Ir al directorio de la suite.

   ```bash
   cd test/playwright
   ```

3. Instalar los paquetes npm fijados.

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

### Criterio de aprobación

`run.sh` termina con el código 0 y Playwright muestra `30 passed`. Para ver el
informe HTML de la última ejecución, ejecutar `npm run report` en
`test/playwright`.

### CI

`ci.yml`, tarea `playwright`, instala los navegadores con sus dependencias del
sistema, comprueba los tipos de la suite y ejecuta
`bash test/playwright/run.sh --no-emoji`. La tarea sube `playwright-report/` y
`test-results/` como artefacto `playwright-report`.

### Inventario

`test/playwright/tests/reports.spec.ts` contiene 10 pruebas. Cada prueba se
ejecuta en 3 proyectos de navegador (`chromium`, `firefox`, `webkit`), por lo
que una ejecución tiene 30 pruebas. Las versiones están fijadas:
`@playwright/test` 1.65.2 y `@axe-core/playwright` 4.14.1.

| Grupo                                 | Pruebas | Comprobación                                                                          |
| ------------------------------------- | ------- | ------------------------------------------------------------------------------------- |
| informe de análisis HTML              | 1       | resumen, componentes, vulnerabilidades y problemas de licencia                        |
| informe CRA de la UE                  | 1       | identificación del producto y lista de comprobación                                   |
| inyección de scripts                  | 4       | las cargas útiles en el SBOM, la base de datos y los metadatos se muestran como texto |
| informes autónomos                    | 2       | un informe no carga nada aparte de sí mismo                                           |
| accesibilidad (WCAG 2.2 AA, axe-core) | 2       | ninguna infracción de WCAG 2.2 AA                                                     |

## §11 Scripts de shell y pruebas bats asociadas

### Propósito

Cada script de Bash del repositorio tiene un archivo de prueba `.bats` contiguo
y un `.README.md` contiguo. Las comprobaciones encuentran errores de sintaxis,
avisos de ShellCheck y cambios en el contrato de línea de comandos de los
scripts.

### Requisitos previos

- Bash, ShellCheck y bats 1.5.0 o posterior.
- Opcional: shfmt. Sin shfmt, las pruebas de shfmt se omiten.

### Secuencia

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

### Criterio de aprobación

Los tres comandos terminan con el código 0. bats muestra `1..183` y ninguna
línea que empiece por `not ok`. Una prueba que no encuentra una herramienta
opcional muestra `# skip` y no falla.

### CI

`ci.yml`, tarea `shell`, ejecuta los tres comandos.

### Inventario

| Script                            | Archivo bats                        | Pruebas |
| --------------------------------- | ----------------------------------- | ------- |
| `scripts/verify_elf_hardening.sh` | `scripts/verify_elf_hardening.bats` | 63      |
| `test/bruno/run.sh`               | `test/bruno/run.bats`               | 59      |
| `test/playwright/run.sh`          | `test/playwright/run.bats`          | 61      |
| Total                             |                                     | 183     |

## §12 Comprobación del endurecimiento ELF

### Propósito

`scripts/verify_elf_hardening.sh` lee ejecutables ELF de Linux con `readelf` y
comprueba cuatro propiedades: PIE, RELRO, Full RELRO y una pila no ejecutable
(NX). Las opciones de compilación son configuración. El binario es la prueba. Un
archivo ausente, un enlace simbólico o un archivo que `readelf` no puede leer es
un fallo. Los detalles están en
[la referencia del script](../scripts/verify_elf_hardening.README.md).

### Requisitos previos

- Linux con GNU binutils (`readelf`).
- La cadena de herramientas estable de Rust con el destino
  `x86_64-unknown-linux-gnu`.

### Secuencia

1. Compilar los binarios de release para el destino Linux.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Comprobar ambos binarios.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

### Criterio de aprobación

Código de salida 0: cada binario superó los cuatro controles. Código de salida
1: al menos un control falló.

### CI

`ci.yml`, tarea `elf-hardening`, compila y comprueba los binarios de release
para dos destinos: `bomscan` y `bomscan-server` para `x86_64-unknown-linux-gnu`,
y `bomscan` para `aarch64-unknown-linux-musl` (compilado con `cross`). El
workflow de release ejecuta la misma comprobación en cada binario de Linux antes
de empaquetarlo.

## §13 Carencias frente a la Definition of done

La Definition of done de ndaal para código Rust exige más capas de prueba de las
que tiene este repositorio. Esta sección registra las carencias. No es un
procedimiento: ninguna de estas secuencias existe todavía en el repositorio.

| Requisito de la Definition of done                                                                                                     | Estado en este repositorio                                                                                                                                                                                            |
| -------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Pasada de sqlmap para cada endpoint que recibe entradas dinámicas                                                                      | Ninguna secuencia de sqlmap. `GET /api/v1/scans` acepta `limit` y `offset`, y los cuerpos JSON de `POST /api/v1/auth/register` y `POST /api/v1/scans` son entradas dinámicas. El servidor guarda los datos en SQLite. |
| Cobertura de líneas del 85 % o más (`cargo tarpaulin --fail-under 85`)                                                                 | Ninguna medición de cobertura y ninguna puerta de cobertura.                                                                                                                                                          |
| Puntuación de mutación del 90 % o más en cada crate                                                                                    | La puerta nocturna solo cubre `bomscan-core`. `bomscan` (CLI) y `bomscan-server` no se mutan.                                                                                                                         |
| Prueba TLS con testssl.sh                                                                                                              | Ninguna prueba TLS. `bomscan-server` sirve HTTP sin cifrar en el puerto 3000 y no tiene escucha TLS.                                                                                                                  |
| Prueba de carga (goose u oha)                                                                                                          | Ninguna prueba de carga.                                                                                                                                                                                              |
| Análisis DAST (OWASP ZAP u otro escáner)                                                                                               | Ningún análisis DAST.                                                                                                                                                                                                 |
| Casos base de Bruno para peticiones condicionales y `_links` de HATEOAS                                                                | Aún no aplicable: la API no envía ni `ETag` ni `_links`. La suite de Bruno cubre los demás casos base.                                                                                                                |
| Scripts ejecutores de puertas en `tests/scripts/` (por ejemplo `test_proptest.sh`, `test_fuzzing_targets.sh`, `test_cargo_mutants.sh`) | No existen. Los workflows de CI llaman directamente a las herramientas.                                                                                                                                               |
| Ejecuciones de fuzzing con cada motor (skills/rust-fuzzing)                                                                            | Solo cargo-fuzz hace fuzzing en CI. Las tareas de honggfuzz y AFL++ compilan los objetivos, pero no hacen fuzzing.                                                                                                    |

## Referencias

Especificaciones y servicios:

- [Especificación SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Visión general de la especificación CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentación de la API de OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Solicitud de clave de API de NVD](https://nvd.nist.gov/developers/request-an-api-key)
- [Catálogo de CISA de Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: especificación de nombres CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Herramientas:

- [El libro de Cargo: `cargo test` y `cargo bench`](https://doc.rust-lang.org/cargo/)
- [El libro de rustdoc: pruebas de documentación](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [El libro de proptest](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [Opciones de libFuzzer](https://llvm.org/docs/LibFuzzer.html)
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
- [Manual de jq](https://jqlang.org/manual/)
- [SQLite: el comando `sqlite3`](https://sqlite.org/cli.html)
- [Manual de curl](https://curl.se/docs/manpage.html)

Documentos relacionados en este repositorio:

- [Guía del desarrollador](Developer_Guide.es.md)
- [Referencia de bomscan: comandos, opciones y API HTTP](../REFERENCE.md)
- [Guía de contribución](../CONTRIBUTING.md)
- [Referencia del ejecutor de Bruno](../test/bruno/run.README.md)
- [Referencia del ejecutor de Playwright](../test/playwright/run.README.md)
- [Referencia del script de endurecimiento ELF](../scripts/verify_elf_hardening.README.md)
- [Documentación de arquitectura arc42](arc42/en/)
