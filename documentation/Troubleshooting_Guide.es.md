# Guía de solución de problemas de bomscan

Esta guía ayuda a encontrar y corregir fallos de bomscan 0.3.9: la herramienta
de línea de comandos `bomscan` y la API HTTP `bomscan-server`. Cada entrada
indica el síntoma (el mensaje visible), la causa y el remedio. Los mensajes
están copiados del código fuente.

Para fallos del host (CPU, memoria, disco, red, systemd, kernel), consultar las
secciones al final de esta guía.

## Uso de esta guía

1. Anotar el código de salida del comando (ver
   [Códigos de salida](#c%C3%B3digos-de-salida)).
2. Anotar el mensaje de la salida de error estándar.
3. Buscar en esta guía el inicio del mensaje.
4. Ejecutar los pasos del remedio.
5. Ejecutar de nuevo el comando y comprobar que el mensaje ya no aparece.

## Códigos de salida

`bomscan scan` usa estos códigos de salida:

| Código | Significado                                                                                                                                |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------ |
| 0      | El análisis está completo. Ninguna vulnerabilidad en el umbral `--severity` o por encima, y ningún problema de licencia.                   |
| 1      | El análisis está completo y encontró vulnerabilidades en el umbral o por encima, o problemas de licencia. Ver también el aviso.            |
| 2      | La entrada no es válida, la base de datos sin conexión es demasiado antigua, o el análisis está incompleto (una o más consultas fallaron). |

> **AVISO:** El código de salida 1 tiene dos significados. Según `--help`, los
> errores dan el código 2. Eso solo es cierto para errores de entrada, una base
> de datos sin conexión caducada y lagunas del análisis. Los demás errores
> terminan el programa con el código 1, el mismo código que «hallazgos por
> encima del umbral». Ejemplos: `--sync` sin clave de API, una subida fallida y
> una base de datos sin conexión ausente. En una canalización de CI, leer la
> salida de error estándar antes de concluir que el código 1 significa
> hallazgos.

Estos errores dan el código de salida 1 y empiezan por `Error:`:

- Los errores de `bomscan db update`, `db export` y `db import`.
- Una base de datos sin conexión ausente durante `bomscan scan --offline`.
- Todos los errores de `--sync`.
- Los errores de `bomscan init`.
- Una salida estándar que se cierra antes de que se escriba el informe, por
  ejemplo en `bomscan scan ... | head`: `Error: Broken pipe (os error 32)`.

`bomscan validate` da el código de salida 2 y el mensaje `Validation failed:` si
el archivo no es un SBOM válido.

## Recopilar datos de diagnóstico

Ejecutar estos pasos antes de informar de un problema.

1. Anotar la versión:

   ```bash
   bomscan version
   ```

2. Anotar el estado de la base de datos sin conexión:

   ```bash
   bomscan db info
   ```

3. Validar el archivo SBOM sin consulta de vulnerabilidades:

   ```bash
   bomscan validate sbom.cdx.json
   ```

4. Ejecutar de nuevo el análisis con registros de depuración. El filtro de
   registros es la variable de entorno `RUST_LOG`:

   ```bash
   RUST_LOG=debug bomscan scan sbom.cdx.json
   ```

   Las líneas de registro van a la salida estándar, junto con el informe. Usar
   el formato de tabla predeterminado para recopilar registros. No usar los
   registros como informe JSON.

5. Anotar el código de salida:

   ```bash
   echo "$?"
   ```

## Fallos del archivo de entrada

`bomscan scan` y `bomscan validate` leen el archivo SBOM con el mismo
analizador. Los errores de esta sección dan el código de salida 2.

### El archivo no se puede leer

**Síntoma:** `Error: Failed to read metadata: <path>: No such file or directory`
o `Error: Failed to read file: <path>: ...`.

**Causa:** La ruta es incorrecta, el usuario no puede leer el archivo, o el
archivo no es texto UTF-8 válido.

**Remedio:**

1. Comprobar que la ruta es correcta.

2. Comprobar que el usuario puede leer el archivo:

   ```bash
   ls -l sbom.cdx.json
   ```

3. Comprobar que el archivo es texto UTF-8:

   ```bash
   file sbom.cdx.json
   ```

### El archivo supera los 50 MiB

**Síntoma:** `Error: Input file too large: <n> bytes (max 50 MB)`.

**Causa:** bomscan no lee archivos de más de 50 MiB (52.428.800 bytes). Este
límite protege el proceso frente al agotamiento de memoria.

**Remedio:**

1. Comprobar que el archivo es un SBOM y no un archivo comprimido o un registro.
2. Dividir el SBOM en SBOM más pequeños, por ejemplo un SBOM por imagen o por
   subproyecto.
3. Analizar cada SBOM más pequeño.

### El SBOM tiene más de 100.000 componentes

**Síntoma:** `Error: Too many components: <n> (max 100,000)`.

**Causa:** bomscan no acepta un SBOM con más de 100.000 componentes.

**Remedio:** Dividir el SBOM en SBOM más pequeños. Analizar cada SBOM más
pequeño.

### bomscan no detecta el formato

**Síntoma:**
`Error: Unsupported SBOM format: Could not detect format for: <path>`.

**Causa:** bomscan determina el formato primero por el nombre del archivo y
después por el contenido:

| El nombre del archivo termina en | Formato        |
| -------------------------------- | -------------- |
| `.spdx.json`                     | SPDX JSON      |
| `.spdx`, `.spdx.tv`              | SPDX tag-value |
| `.cdx.json`, `.bom.json`         | CycloneDX JSON |
| `.cdx.xml`, `.bom.xml`           | CycloneDX XML  |

| Contenido                                                        | Formato        |
| ---------------------------------------------------------------- | -------------- |
| Objeto JSON con la clave `spdxVersion`                           | SPDX JSON      |
| Objeto JSON con la clave `bomFormat`                             | CycloneDX JSON |
| Texto que empieza por `SPDXVersion:`                             | SPDX tag-value |
| Texto que empieza por `<` y contiene `cyclonedx` (en minúsculas) | CycloneDX XML  |

Si no se aplica ninguna regla, el formato es desconocido.

**Remedio:**

1. Renombrar el archivo con una de las extensiones de la primera tabla.
2. Si no es posible renombrar el archivo, comprobar que el contenido cumple una
   de las reglas de la segunda tabla.
3. Comprobar que el archivo es SPDX 2.3 o CycloneDX 1.4 a 1.7. bomscan no lee
   otros formatos.

### El analizador rechaza el contenido

**Síntoma:** Uno de estos mensajes:

- `Error: Failed to parse SBOM: SPDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX XML: <detail>`

**Causa:** El nombre del archivo o el contenido seleccionó un analizador, pero
el contenido no es válido para ese formato. Una causa frecuente es una extensión
incorrecta, por ejemplo contenido XML en un archivo llamado `sbom.cdx.json`.

**Remedio:**

1. Leer `<detail>`. Indica la línea, la columna o el campo incorrecto.
2. Comprobar que la extensión corresponde al contenido.
3. Generar de nuevo el SBOM con el generador de SBOM.
4. Ejecutar `bomscan validate <file>` para comprobar que el archivo es correcto.

### El archivo XML contiene una declaración DOCTYPE o ENTITY

**Síntoma:**

```text
Error: Failed to parse SBOM: XML DOCTYPE/ENTITY declarations are not allowed for security reasons
```

**Causa:** El archivo CycloneDX XML contiene el texto `<!DOCTYPE` o `<!ENTITY`
(en mayúsculas o minúsculas, en cualquier posición, también en un comentario).
bomscan rechaza estas declaraciones para impedir ataques de entidad externa XML
(XXE) y de expansión de entidades.

**Remedio:**

1. Encontrar la declaración:

   ```bash
   grep -n -i -e '<!DOCTYPE' -e '<!ENTITY' sbom.cdx.xml
   ```

2. Comprobar que el archivo procede de una fuente de confianza.

3. Generar de nuevo el SBOM sin declaración de tipo de documento, o usar
   CycloneDX JSON.

> **AVISO:** No eliminar la declaración de un SBOM que no sea de confianza. Una
> declaración de entidad inesperada puede ser un ataque. Averiguar primero el
> origen del archivo.

### El SBOM no contiene componentes

**Síntoma:**
`Warning: No components found in SBOM file. The file may be malformed or empty.`
El código de salida es 2.

**Causa:** El analizador leyó el archivo sin error, pero no encontró ningún
componente. Ejemplos: un archivo CycloneDX sin la matriz `components`, o un
archivo SPDX sin paquetes. bomscan no consulta vulnerabilidades para un SBOM
vacío.

**Remedio:**

1. Comprobar que el generador de SBOM encontró las dependencias del proyecto.
2. Comprobar que los componentes están en la matriz `components` de nivel
   superior (CycloneDX) o en `packages` (SPDX).
3. Generar de nuevo el SBOM.

## Fallos de la consulta de vulnerabilidades

Un análisis en línea envía consultas a estos servicios:

| Servicio | Se usa para                                                                                         |
| -------- | --------------------------------------------------------------------------------------------------- |
| OSV.dev  | Componentes con una URL de paquete (PURL) de un tipo que cubre OSV.dev                              |
| NVD      | Componentes sin PURL, con un tipo de PURL que OSV.dev no cubre, o todos los componentes con `--nvd` |
| CISA KEV | El catálogo de vulnerabilidades explotadas conocidas, para los hallazgos                            |

Una consulta fallida no detiene el análisis. bomscan la registra como laguna del
análisis.

### El análisis está incompleto (código de salida 2)

**Síntoma:**

```text
Warning: SCAN INCOMPLETE - <n> vulnerability lookup(s) failed or were not possible. The result is NOT evidence of absence of vulnerabilities (exit code 2).
  - <component> @ <version> [<source>]: <reason>
```

bomscan muestra las 10 primeras lagunas y después `... and <n> more`.

**Causa:** Una o más consultas no dieron resultado. El informe está incompleto.
bomscan da el código de salida 2 también cuando hay hallazgos, porque el
resultado no es fiable.

**Remedio:** Buscar la `<reason>` en esta tabla y aplicar el remedio
correspondiente.

| Motivo                                                                 | Remedio                                                                                            |
| ---------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| `no version in SBOM; not queried`                                      | Añadir la versión del componente al SBOM.                                                          |
| `not queried: OSV.dev unreachable or not responding`                   | Ver [OSV.dev o NVD no está accesible](#osvdev-o-nvd-no-est%C3%A1-accesible).                       |
| `not queried: NVD unreachable or not responding`                       | Ver [OSV.dev o NVD no está accesible](#osvdev-o-nvd-no-est%C3%A1-accesible).                       |
| `request timed out`, `could not connect`, `request failed`             | Ver [OSV.dev o NVD no está accesible](#osvdev-o-nvd-no-est%C3%A1-accesible).                       |
| `unreadable response`                                                  | Repetir el análisis más tarde. El servicio envió una respuesta que bomscan no puede leer.          |
| `HTTP <code>` (other status)                                           | Repetir el análisis más tarde. El servicio envió un estado de error.                               |
| `rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later`      | Ver [NVD es lento o limita la tasa](#nvd-es-lento-o-limita-la-tasa).                               |
| `HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`                   | Ver [NVD es lento o limita la tasa](#nvd-es-lento-o-limita-la-tasa).                               |
| `results truncated ...`                                                | Ver [Los resultados están truncados](#los-resultados-est%C3%A1n-truncados).                        |
| `catalogue unavailable; known-exploited status not checked` (CISA KEV) | Ver [El catálogo CISA KEV no está disponible](#el-cat%C3%A1logo-cisa-kev-no-est%C3%A1-disponible). |

> **AVISO:** No aceptar un análisis con código de salida 2 como resultado
> limpio. La ausencia de un hallazgo no demuestra que el componente no tenga
> vulnerabilidades.

### OSV.dev o NVD no está accesible

**Síntoma:** Lagunas del análisis con el motivo `could not connect`,
`request timed out` o `request failed`, seguidas de lagunas con el motivo
`not queried: OSV.dev unreachable or not responding` o
`not queried: NVD unreachable or not responding`. El código de salida es 2.

**Causa:** El host no puede abrir una conexión HTTPS con `api.osv.dev` o
`services.nvd.nist.gov`. Tras 3 fallos seguidos porque un host no es accesible,
bomscan deja de consultar ese servicio. Registra los componentes restantes como
lagunas. Así se evita que un trabajo de CI espere muchos tiempos de espera
agotados.

**Remedio:**

1. Comprobar que el host puede resolver y alcanzar los servicios:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' https://api.osv.dev/v1/query \
     -H 'Content-Type: application/json' -d '{}'
   curl -sS -o /dev/null -w '%{http_code}\n' \
     'https://services.nvd.nist.gov/rest/json/cves/2.0?resultsPerPage=1'
   ```

   Cualquier código de estado HTTP indica que la conexión funciona. `000` indica
   que la conexión falló.

2. Comprobar que el cortafuegos permite el puerto TCP 443 saliente hacia estos
   hosts.

3. Comprobar la resolución DNS y la ruta de red. Ver
   [Diagnóstico de Linux a nivel de host](#diagn%C3%B3stico-de-linux-a-nivel-de-host).

4. Si el host no tiene acceso a Internet, usar un análisis sin conexión. Ver
   [Fallos de la base de datos sin conexión](#fallos-de-la-base-de-datos-sin-conexi%C3%B3n).

### TLS falla detrás de un proxy de inspección

**Síntoma:** Todas las consultas en línea fallan con `request failed` o
`could not connect`, pero `curl` a la misma URL funciona en el mismo host.

**Causa:** bomscan solo confía en los certificados raíz de Mozilla integrados en
el binario. No usa el almacén de certificados del sistema operativo. Un
dispositivo de red que inspecciona TLS y firma certificados con una autoridad de
certificación privada no es de confianza. No es posible añadir una autoridad de
certificación a bomscan.

**Remedio:**

1. Pedir al administrador de red que excluya `api.osv.dev`,
   `services.nvd.nist.gov` y `www.cisa.gov` de la inspección TLS.
2. Si no es posible, ejecutar el análisis en un host con acceso directo a
   Internet, o usar un análisis sin conexión.

### NVD es lento o limita la tasa

**Síntoma:** El análisis tarda mucho cuando muchos componentes van a NVD. O las
lagunas del análisis tienen el motivo
`rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later` o
`HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`.

**Causa:** NVD limita la tasa de peticiones. bomscan envía una petición cada
vez:

| Condición                           | Pausa entre peticiones |
| ----------------------------------- | ---------------------- |
| Sin clave de API de NVD             | 6,5 s                  |
| `BOMSCAN_NVD_API_KEY` está definida | 0,65 s                 |

bomscan intenta cada página hasta 3 veces tras un HTTP 429, un error del
servidor (5xx) o un tiempo de espera agotado. Un HTTP 403 suele indicar una
clave de API que NVD no acepta. Si la clave está vacía o contiene caracteres no
válidos en una cabecera HTTP, bomscan muestra este mensaje:

```text
Warning: BOMSCAN_NVD_API_KEY is empty or contains invalid characters; querying NVD without an API key.
```

**Remedio:**

1. Solicitar una clave de API a NVD.

2. Definir la clave en el entorno del análisis:

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-key>'
   ```

3. Comprobar que la clave no contiene espacios ni saltos de línea.

4. Añadir una PURL a cada componente que la tenga. Los componentes con una PURL
   de un tipo que cubre OSV.dev van a OSV.dev, no a NVD.

5. Usar `--nvd` solo cuando sea necesario consultar NVD para todos los
   componentes.

> **AVISO:** Mantener secreta la clave de API de NVD. No escribirla en un
> archivo de CI, un script ni un registro. Usar el almacén de secretos del
> sistema de CI.

### Los resultados están truncados

**Síntoma:** Una laguna del análisis con uno de estos motivos:

```text
results truncated (more than 10 result pages)
results truncated (<n> of <total> CVEs read); add a CPE to this SBOM entry to narrow the lookup
```

El primer motivo procede de OSV.dev; el segundo, de NVD.

**Causa:** La consulta dio más resultados de los que bomscan lee para un
componente. En NVD ocurre sobre todo con una búsqueda por palabra clave: un
componente sin CPE se busca por su nombre, y un nombre común coincide con muchas
CVE. bomscan conserva los hallazgos leídos, pero registra el componente como
laguna.

**Remedio:**

1. Añadir una CPE al componente en el SBOM (campo `cpe` en CycloneDX, referencia
   externa en SPDX).
2. Añadir una PURL al componente si la tiene.
3. Ejecutar de nuevo el análisis.

### El catálogo CISA KEV no está disponible

**Síntoma:** Una laguna del análisis
`[CISA KEV]: catalogue unavailable; known-exploited status not checked`.

**Causa:** bomscan no pudo descargar ni leer el catálogo de CISA de
vulnerabilidades explotadas conocidas desde `www.cisa.gov`. Sin el catálogo, el
informe no puede indicar qué hallazgos se sabe que se explotan. bomscan registra
esta laguna solo cuando el análisis tiene hallazgos.

**Remedio:**

1. Comprobar que el host puede alcanzar el catálogo:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' \
     https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json
   ```

2. Si el resultado no es `200`, repetir el análisis más tarde.

### Los componentes de Debian o Ubuntu no están verificados

**Síntoma:**

```text
Note: <n> Debian/Ubuntu component(s) have no source package information (no usable `upstream` qualifier) and no findings. ...
```

El código de salida no cambia.

**Causa:** OSV.dev guarda las vulnerabilidades de Debian y Ubuntu con el nombre
del paquete fuente. La PURL del componente solo da el nombre del paquete binario
y no tiene el calificador `upstream`. Para un nombre que no conoce, OSV.dev
puede responder «sin vulnerabilidades».

**Remedio:** Generar el SBOM con un generador que escriba el calificador
`upstream` en las PURL de Debian y Ubuntu, por ejemplo
`pkg:deb/debian/libssl3@3.0.11-1~deb12u2?upstream=openssl`.

## Fallos de la base de datos sin conexión

`bomscan scan --offline` usa la base de datos SQLite local `~/.bomscan/vuln.db`.
El directorio procede de la variable de entorno `HOME`. Para leer otro archivo
de base de datos, páselo con `--db`, por ejemplo
`bomscan scan --offline --db /srv/bomscan/vuln.db sbom.json`. Las comprobaciones
siguientes se aplican entonces a ese archivo. `--db` sin `--offline` es un error
de uso (código de salida 2).

### La base de datos no existe

**Síntoma:**

```text
Error: Database error: Local vulnerability database not found at <path>. Run 'bomscan db update' first.
```

El código de salida es 1.

**Causa:** El archivo `~/.bomscan/vuln.db` no existe para el usuario que ejecuta
el análisis. Un ejecutor de CI o una cuenta de servicio suele tener un `HOME`
distinto del de la cuenta que creó la base de datos.

**Remedio:**

1. Mostrar la ubicación esperada:

   ```bash
   bomscan db info
   ```

2. Ejecutar uno de estos pasos:

   - En un host con acceso a Internet, ejecutar `bomscan db update`.
   - En un host sin acceso a Internet, importar una base de datos exportada (ver
     [La importación rechaza el archivo](#la-importaci%C3%B3n-rechaza-el-archivo)).

3. Ejecutar el análisis con el mismo usuario y el mismo `HOME`.

### La base de datos es demasiado antigua

**Síntoma:**

```text
Error: Vulnerability database is <n> days old (last updated >30 days ago).
Run 'bomscan db update' to refresh, or pass --allow-stale to override.
```

El código de salida es 2.

Entre 7 y 29 días, bomscan solo muestra
`Warning: Vulnerability database is <n> days old. Run 'bomscan db update' to refresh.`

**Causa:** El valor `last_updated` de la base de datos tiene 30 días o más. Una
base de datos antigua no contiene las vulnerabilidades nuevas.

**Remedio:**

1. Actualizar la base de datos:

   ```bash
   bomscan db update
   ```

2. En un host aislado, importar una exportación nueva.

3. Usar `--allow-stale` solo si se acepta que las vulnerabilidades nuevas no
   estén en el resultado. Documentar esta decisión.

### La actualización está incompleta

**Síntoma:** `bomscan db update` muestra líneas como
`FAILED: request timed out`, `FAILED: HTTP <code>` o
`FAILED: results truncated (more than 10 result pages)`, después
`Warning: UPDATE INCOMPLETE` con la lista de paquetes fallidos, y termina con el
código de salida 2.

**Causa:** Al menos un paquete inicial no se pudo obtener hasta su última página
de resultados. bomscan conserva los avisos leídos, pero no cambia
`last_updated`: `bomscan db info` muestra la fecha anterior en `Last updated` y
los paquetes fallidos en `Seed packages`. Una red lenta puede provocar tiempos
de espera agotados: cada petición tiene 30 segundos.

**Remedio:**

1. Leer la lista de paquetes fallidos.
2. Si un motivo es `could not connect`, `request timed out` o `HTTP`, corregir
   el problema de red (ver
   [OSV.dev o NVD no está accesible](#osvdev-o-nvd-no-est%C3%A1-accesible)).
3. Ejecutar de nuevo `bomscan db update`.
4. Comprobar que `bomscan db info` muestra `(complete)` después de
   `Last attempt`.

> **AVISO:** La base de datos sin conexión cubre menos que un análisis en línea.
> Los componentes que no están en la base de datos no dan hallazgos. Un
> resultado limpio sin conexión no es un análisis completo.

### El directorio personal es desconocido

**Síntoma:** `Error: Could not determine home directory (HOME not set)`. El
código de salida es 1.

**Causa:** La variable de entorno `HOME` no está definida. Ocurre en algunas
imágenes de contenedor, servicios de systemd y tareas de cron.

**Remedio:** Definir `HOME` con un directorio en el que el usuario pueda
escribir:

```bash
export HOME=/var/lib/bomscan
bomscan db info
```

### El directorio de la base de datos no se puede crear

**Síntoma:** `Error: Failed to create DB directory: <path>: Permission denied` o
`Error: Database error: Failed to open DB: <detail>`.

**Causa:** El usuario no puede escribir en `$HOME`, o `~/.bomscan/vuln.db`
pertenece a otro usuario.

**Remedio:**

1. Comprobar el propietario y los permisos:

   ```bash
   ls -ld "$HOME" "$HOME/.bomscan" "$HOME/.bomscan/vuln.db"
   ```

2. Asignar el directorio y el archivo al usuario que ejecuta bomscan, o definir
   `HOME` con un directorio que pertenezca a ese usuario.

### La exportación falla

**Síntoma:** Uno de estos mensajes:

```text
Error: Local vulnerability database not found at <path>.
Run 'bomscan db update' first to download vulnerability data.
Error: Failed to copy database from <source> to <target>
```

**Causa:** No hay base de datos local, o no se puede escribir en la ruta de
destino.

**Remedio:**

1. Ejecutar `bomscan db update`.

2. Comprobar que el directorio de destino existe y que el usuario puede escribir
   en él.

3. Ejecutar de nuevo la exportación:

   ```bash
   bomscan db export bomscan-vuln.db
   ```

### La importación rechaza el archivo

**Síntoma:** Uno de estos mensajes. El código de salida es 1.

- `Error: Import file not found: <path>`
- `Error: Database error: File is not a valid SQLite database: <detail>`
- `Error: Database error: Failed to query database schema: <detail>`
- `Error: Invalid bomscan database: missing 'vulnerabilities' table.`
- `Error: Invalid bomscan database: missing 'metadata' table.`
- `Error: Database error: Invalid bomscan database: 'vulnerabilities'`
  `table has unexpected schema: <detail>`

**Causa:** El archivo no es una base de datos creada por `bomscan db export`, o
el archivo se dañó durante la transferencia.

**Remedio:**

1. Comprobar que el archivo se creó con `bomscan db export`.

2. Comparar una suma de comprobación del archivo en el host de origen y en el de
   destino:

   ```bash
   sha256sum bomscan-vuln.db
   ```

3. Si las sumas de comprobación no coinciden, transferir de nuevo el archivo.

4. Importar el archivo:

   ```bash
   bomscan db import bomscan-vuln.db
   ```

> **AVISO:** La importación sustituye `~/.bomscan/vuln.db`. Exportar antes la
> base de datos actual si hay que conservarla.

## Fallos de la subida (`--sync`)

`bomscan scan --sync` envía el informe a `POST /api/v1/scans` en el servidor
indicado por `--server` o `BOMSCAN_SERVER_URL`. Todos los errores de esta
sección dan el código de salida 1.

> **AVISO:** Datos enviados a un host externo. Sin `--server` ni
> `BOMSCAN_SERVER_URL`, el informe va a `https://api.shieldbom.com`. Ese host no
> forma parte de este repositorio. Definir la URL del servidor cada vez que se
> use `--sync`.

### Falta la clave de API

**Síntoma:**

```text
Error: --sync requires an API key. Set --api-key or BOMSCAN_API_KEY environment variable.
Register at your bomscan server: POST /api/v1/auth/register
```

**Causa:** Se indicó `--sync` sin `--api-key` y sin `BOMSCAN_API_KEY`. bomscan
se detiene antes de leer el SBOM.

**Remedio:**

1. Obtener una clave de API del propio servidor (`POST /api/v1/auth/register`).

2. Definir la clave en el entorno:

   ```bash
   export BOMSCAN_API_KEY='<your-key>'
   ```

3. Ejecutar de nuevo el análisis.

### El servidor rechaza la clave de API

**Síntoma:** `Error: Authentication failed: invalid API key`.

**Causa:** El servidor respondió HTTP 401. La clave es desconocida para este
servidor, está revocada o tiene caracteres de más.

**Remedio:**

1. Comprobar que `--server` apunta al servidor que emitió la clave.
2. Comprobar que la clave empieza por `sk_live_` y no contiene espacios ni
   saltos de línea.
3. Si se perdió la clave, registrarse de nuevo. El servidor muestra una clave
   una sola vez.

### El servidor no está accesible

**Síntoma:** `Error: Failed to connect to bomscan server`, seguido de la causa.

**Causa:** La URL es incorrecta, el servidor está detenido o un cortafuegos
bloquea la conexión. La URL debe incluir el esquema, por ejemplo
`http://bomscan.example.internal:3000`.

**Remedio:**

1. Comprobar que el servidor está en marcha:

   ```bash
   curl -sS http://bomscan.example.internal:3000/health
   ```

   La respuesta correcta es `ok`.

2. Comprobar que la URL de `--server` tiene el esquema, el host y el puerto
   correctos.

3. Con `https://`, comprobar que el certificado del proxy inverso está firmado
   por una autoridad de certificación pública. bomscan solo confía en los
   certificados raíz de Mozilla integrados.

### El servidor rechaza el informe

**Síntoma:** `Error: Server returned <status>: <body>`.

**Causa:** El servidor respondió con un estado que no es 2xx ni 401.

**Remedio:** Buscar el estado en
[Referencia de estados HTTP](#referencia-de-estados-http). Una causa frecuente
es `413 Payload Too Large`: el servidor acepta un cuerpo de petición de 2 MiB
como máximo, y el informe de un SBOM grande puede ser mayor. En ese caso,
dividir el SBOM y subir cada informe.

### La respuesta no se puede leer

**Síntoma:** `Error: Failed to parse server response`.

**Causa:** El servidor respondió 2xx, pero el cuerpo no es el JSON esperado. La
URL puede apuntar a otro servicio, por ejemplo una página web de un proxy
inverso.

**Remedio:** Comprobar que `--server` apunta a `bomscan-server` y no a otro
servicio.

## Fallos del servidor

`bomscan-server` escucha en `0.0.0.0:3000` con HTTP sin cifrar. Abre el archivo
SQLite `bomscan-server.db` en su directorio de trabajo y lo crea si no existe.
La dirección, el puerto y el nombre del archivo están fijados en el código.
Definir `RUST_LOG=info` para ver el mensaje de inicio
`bomscan server listening on 0.0.0.0:3000`.

### El puerto 3000 está ocupado

**Síntoma:** El servidor se detiene de inmediato con
`Error: Address already in use` y un número de error del sistema operativo.

**Causa:** El puerto TCP 3000 ya está en uso por otro proceso (o por un segundo
`bomscan-server`).

**Remedio:**

1. Encontrar el proceso que usa el puerto:

   ```bash
   ss -ltnp 'sport = :3000'
   ```

2. Detener ese proceso o moverlo a otro puerto.

3. Iniciar de nuevo `bomscan-server`.

El puerto es fijo. Para publicar la API en otro puerto, colocar un proxy inverso
o una asignación de puertos del contenedor delante del servidor.

### El archivo de base de datos no se puede abrir

**Síntoma:** El servidor se detiene de inmediato con un mensaje `Error:` de
SQLite, por ejemplo `unable to open database file` o
`attempt to write a readonly database`.

**Causa:** El usuario del servicio no puede escribir en el directorio de trabajo
ni en `bomscan-server.db`. SQLite también crea archivos de diario junto al
archivo de base de datos, por lo que el directorio debe admitir escritura.

**Remedio:**

1. Encontrar el directorio de trabajo del servicio. En un servicio de systemd,
   leer `WorkingDirectory=`:

   ```bash
   systemctl show -p WorkingDirectory bomscan-server.service
   ```

2. Comprobar el propietario y los permisos:

   ```bash
   ls -ld /var/lib/bomscan /var/lib/bomscan/bomscan-server.db
   ```

3. Asignar el directorio y el archivo al usuario del servicio.

4. Si el host usa SELinux, buscar denegaciones AVC (ver
   [Control de acceso obligatorio y filtrado de llamadas al sistema](#control-de-acceso-obligatorio-y-filtrado-de-llamadas-al-sistema)).

5. Iniciar de nuevo el servidor.

En este ejemplo, `/var/lib/bomscan` es el directorio de trabajo y
`bomscan-server.service` es el nombre de la unidad. Usar los valores de la
propia instalación.

> **AVISO:** No iniciar el servidor por error desde otro directorio. El servidor
> crea entonces un `bomscan-server.db` nuevo y vacío, y las cuentas y los
> análisis parecen perdidos. Siguen en el archivo antiguo.

### Una petición bloquea todas las peticiones posteriores

**Síntoma:** Tras una petición fallida, el servidor cierra sin respuesta la
conexión de cada petición posterior a una ruta de base de datos. `/health` sigue
respondiendo `ok`.

**Causa:** El servidor usa una sola conexión SQLite detrás de un bloqueo. Si un
manejador de peticiones se detiene de forma inesperada mientras tiene el
bloqueo, el bloqueo queda inutilizable para todas las peticiones posteriores.

**Remedio:**

1. Buscar el primer error en el registro del servidor (ver
   [Leer el journal de systemd](#leer-el-journal-de-systemd)).
2. Reiniciar el servidor.
3. Informar del primer error junto con la petición que lo causó.

### Referencia de estados HTTP

| Estado | Cuerpo                                     | Causa                                            | Remedio                                                               |
| ------ | ------------------------------------------ | ------------------------------------------------ | --------------------------------------------------------------------- |
| 400    | `{"error":"invalid email"}`                | `email` está vacío o no contiene `@`             | Enviar una dirección válida.                                          |
| 400    | `{"error":"email already registered"}`     | La dirección ya tiene una cuenta                 | Usar la clave existente. El servidor muestra una clave una sola vez.  |
| 400    | texto plano                                | El cuerpo no es JSON válido                      | Comprobar que el cuerpo es JSON válido.                               |
| 401    | `{"error":"missing Authorization header"}` | Falta la cabecera `Authorization`                | Enviar `Authorization: Bearer <api_key>`.                             |
| 401    | `{"error":"invalid Authorization format"}` | La cabecera no empieza por `Bearer` y un espacio | Enviar `Authorization: Bearer <api_key>`.                             |
| 401    | `{"error":"invalid or revoked API key"}`   | La clave es desconocida o está revocada          | Usar una clave válida.                                                |
| 401    | error JSON                                 | Ruta desconocida, enviada sin clave válida       | Enviar una clave válida y después comprobar la ruta.                  |
| 404    | vacío                                      | Ruta desconocida, enviada con clave válida       | Comprobar que la ruta empieza por `/api/v1/` y está bien escrita.     |
| 404    | `{"error":"scan <id> not found"}`          | El análisis no existe o pertenece a otra cuenta  | Usar un ID de `GET /api/v1/scans` de la misma cuenta.                 |
| 405    | vacío, cabecera `Allow`                    | La ruta es conocida, pero el método no           | Usar un método de la cabecera `Allow`.                                |
| 413    | texto plano                                | El cuerpo supera los 2 MiB                       | Reducir el cuerpo. Con `--sync`, dividir el SBOM.                     |
| 415    | texto plano                                | `Content-Type` no es `application/json`          | Enviar `Content-Type: application/json`.                              |
| 422    | texto plano                                | JSON válido con un campo ausente o incorrecto    | Enviar los campos que exige el punto final (ver `REFERENCE.md`).      |
| 500    | `{"error":"<message>"}`                    | Un error de base de datos                        | Leer el registro del servidor. Comprobar el archivo de base de datos. |

La descripción completa de la API está en [REFERENCE.md](../REFERENCE.md).

## Fallos de la salida

### El informe termina con `Broken pipe`

**Síntoma:** `bomscan scan` se detiene con `Error: Broken pipe (os error 32)` y
el código de salida 1. El informe queda cortado.

**Causa:** El programa que lee la salida la cerró antes de que bomscan terminara
de escribir, por ejemplo `head`, un `less` cerrado antes de tiempo o un paso de
CI que dejó de leer. bomscan 0.3.8 y anteriores se detenían en este caso con un
pánico (`failed printing to stdout`) y el código de salida 101.

**Remedio:**

1. Escribir el informe en un archivo y leer el archivo:

   ```bash
   bomscan scan sbom.json --format json > report.json
   ```

2. Si una canalización debe usar el código de salida, no decidir en función de
   él cuando la salida de error estándar muestra `Broken pipe`: el resultado del
   análisis no está completo.

## Fallos de la configuración del proyecto

### `bomscan init` se niega a escribir un archivo

**Síntoma:** `Error: <path> already exists. Use --force to overwrite.` El código
de salida es 1.

**Causa:** `bomscan init` no sustituye un archivo existente, por ejemplo
`bomscan.toml` o el archivo de flujo de trabajo de CI.

**Remedio:**

1. Comparar el archivo existente con el archivo que crea `init`.

2. Conservar el archivo existente o ejecutar de nuevo el comando con `--force`:

   ```bash
   bomscan init --force
   ```

> **AVISO:** `--force` sustituye los archivos existentes. Los cambios propios en
> esos archivos se pierden. Confirmar los archivos en el control de versiones
> antes de usar `--force`.

## Diagnóstico de Linux a nivel de host

Para la solución de problemas a nivel de host (CPU, memoria, disco, red,
systemd, kernel), ver [Trouble Shooting Linux](Trouble_Shooting_Linux.md).

## Leer el journal de systemd

Para consultar los registros de servicios, del kernel y del arranque — filtros
de prioridad, coincidencias de campos, retención — ver
[Operations & Security Guide journalctl](Operations_&_Security_Guide_journalctl.md).

## Problemas de acceso SSH

Para problemas de conexión, autenticación, autorización, reenvío y
endurecimiento — incluidas las vías de recuperación tras un bloqueo — ver
[Operations & Security Guide ssh](Operations_&_Security_Guide_ssh.md).

## Control de acceso obligatorio y filtrado de llamadas al sistema

Para el MAC basado en etiquetas — contextos, booleanos, etiquetas de puerto,
denegaciones AVC — ver
[Operations & Security Guide SELinux](Operations_&_Security_Guide_SELinux.md).
Para el filtrado de llamadas al sistema — listas de permitidos, la regla ENOSYS,
perfiles de contenedor y de systemd — ver
[Operations & Security Guide seccomp](Operations_&_Security_Guide_seccomp.md).

## Rotación de registros

Para la política de rotación, los archivos de estado y el bloqueo, ver
[Operations & Security Guide logrotate](Operations_&_Security_Guide_logrotate.md).

## Referencias

Especificaciones y servicios:

- [Especificación SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Descripción general de la especificación CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentación de la API de OSV.dev](https://google.github.io/osv.dev/api/)
- [API de vulnerabilidades de NVD 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Solicitud de clave de API de NVD](https://nvd.nist.gov/developers/request-an-api-key)
- [Catálogo de CISA de vulnerabilidades explotadas conocidas (KEV)](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: especificación de nombres CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Especificación Package URL (PURL)](https://github.com/package-url/purl-spec)
- [Hoja de referencia de OWASP para prevenir entidades externas XML](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Bibliotecas y herramientas:

- [tracing-subscriber `EnvFilter` (sintaxis de `RUST_LOG`)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [axum `DefaultBodyLimit` (límite de 2 MiB del cuerpo de la petición)](https://docs.rs/axum/latest/axum/extract/struct.DefaultBodyLimit.html)
- [Códigos de resultado y de error de SQLite](https://www.sqlite.org/rescode.html)
- [Manual de curl](https://curl.se/docs/manpage.html)
- [Página de manual ss(8)](https://man7.org/linux/man-pages/man8/ss.8.html)
- [Manual de systemctl](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html)
- [GNU coreutils: utilidades SHA-2 (`sha256sum`)](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GNU coreutils: invocación de `ls`](https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html)
- [Manual de GNU grep](https://www.gnu.org/software/grep/manual/grep.html)
- [Página de manual file(1)](https://man7.org/linux/man-pages/man1/file.1.html)

Documentos relacionados en este repositorio:

- [Referencia de bomscan: comandos, opciones y API HTTP](../REFERENCE.md)
- [Guía del usuario](User_Guide.md)
- [Guía del administrador](Administrator_Guide.md)
- [arc42, sección 11: riesgos y deuda técnica](arc42/en/11-risks-and-technical-debt.md)
- [Trouble Shooting Linux](Trouble_Shooting_Linux.md)
