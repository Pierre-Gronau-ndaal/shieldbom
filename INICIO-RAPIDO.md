# Inicio rápido de bomscan

Esta guía compila bomscan desde el código fuente y ejecuta una primera
comprobación y un primer análisis del SBOM de ejemplo incluido en el
repositorio.

## Requisitos previos

- Git.
- Una cadena de herramientas de Rust con Cargo. La CI usa la cadena estable
  actual. El espacio de trabajo no declara una versión mínima de Rust.
- Un compilador de C. SQLite (incluido) y el proveedor TLS `ring` compilan
  código C.
- Acceso a la red a GitLab y crates.io para la compilación.
- Acceso a la red a `api.osv.dev`, `services.nvd.nist.gov` y `www.cisa.gov` para
  un análisis en línea.

Estos pasos no requieren permisos de administrador.

## Instalación

1. Clonar el repositorio y entrar en el directorio:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Compilar el binario `bomscan`:

   ```bash
   cargo build --release --locked -p bomscan
   ```

   La compilación deja el binario en `target/release/bomscan`.

### Otros métodos de instalación

Los primeros pasos usan el SBOM de ejemplo del repositorio clonado, así que
también hay que clonarlo con estos métodos. Después, ejecutar `bomscan` en lugar
de `./target/release/bomscan`.

- Instalar desde crates.io. Cargo compila el binario desde el código fuente:

  ```bash
  cargo install bomscan --locked
  ```

- Instalar el binario precompilado de la
  [versión de GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
  con [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

  ```bash
  cargo binstall bomscan
  ```

- Descargar el binario precompilado de la versión de GitLab y verificarlo con
  `bomscan-0.3.6-SHA256SUMS.txt` mediante `sha256sum -c` (Linux) o
  `shasum -a 256 -c` (macOS). La sección «Instalación» del LEEME muestra los
  comandos.

## Comprobar la instalación

Mostrar la versión:

```bash
./target/release/bomscan --version
```

El comando muestra el nombre y la versión, por ejemplo `bomscan 0.3.6`.

## Primeros pasos

1. Comprobar el SBOM de ejemplo. Este paso no usa la red:

   ```bash
   ./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
   ```

   El comando muestra `Valid SPDX 2.3 (JSON) with 9 components`.

2. Analizar el SBOM de ejemplo. Este paso usa la red:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
   ```

   El comando muestra las vulnerabilidades y los problemas de licencias en una
   tabla. El ejemplo contiene componentes con vulnerabilidades conocidas, así
   que el comando termina con el código de salida 1. El código de salida 2
   significa que falló una consulta y el análisis está incompleto.

3. Escribir el resultado en formato JSON en un archivo:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Configuración

Sin clave de API de NVD, cada consulta a NVD tarda unos 6,5 segundos por
componente. Para acelerarlas, definir la clave antes del análisis:

```bash
export BOMSCAN_NVD_API_KEY="<your-nvd-api-key>"
```

Sustituir `<your-nvd-api-key>` por la clave enviada por NVD.

## Próximos pasos

- [README.md](README.md): funciones, formatos de salida y análisis sin conexión.
- [Guía de usuario](documentation/User_Guide.md): análisis, informes y uso en
  CI.
- [Guía de administración](documentation/Administrator_Guide.md): instalación,
  base de datos y servidor.
- [Guía de solución de problemas](documentation/Troubleshooting_Guide.md):
  fallos habituales.
- [REFERENCE.md](REFERENCE.md): todos los comandos, opciones y códigos de
  salida.

## Desinstalación

Para quitar el software, borrar el directorio clonado `ndaal_public_bomscan`. Si
se instaló con `cargo install` o `cargo binstall`, ejecutar también
`cargo uninstall bomscan`.

`bomscan db update` escribe la base de datos local de vulnerabilidades en
`~/.bomscan/vuln.db`. Borrar el clon no elimina este archivo.

> **AVISO:** El siguiente comando borra la base de datos local de
> vulnerabilidades. Los análisis sin conexión no son posibles hasta volver a
> ejecutar `bomscan db update` o `bomscan db import`.

```bash
rm -r ~/.bomscan
```

## Referencias

- [Install Rust](https://www.rust-lang.org/tools/install): la guía oficial de
  instalación de Rust y Cargo.
- [cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html): la
  referencia del comando de Cargo para el paso de compilación.
- [Documentación de Git](https://git-scm.com/doc): la referencia de `git clone`.
- [Especificación SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/): el formato
  del SBOM de ejemplo.
- [API de OSV.dev](https://google.github.io/osv.dev/api/): la API de
  vulnerabilidades que consulta el análisis.
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities): la API de
  NVD que consulta el análisis.
- [Solicitud de clave de API de NVD](https://nvd.nist.gov/developers/request-an-api-key):
  dónde obtener una clave para `BOMSCAN_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog):
  el catálogo que descarga el análisis.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [Guía de usuario](documentation/User_Guide.md),
  [Guía de administración](documentation/Administrator_Guide.md) y
  [Guía de solución de problemas](documentation/Troubleshooting_Guide.md): los
  documentos de bomscan relacionados.
