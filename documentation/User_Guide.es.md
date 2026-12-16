# Guía del usuario de ShieldBOM

[English](User_Guide.md) | [Deutsch](User_Guide.de.md) |
[Français](User_Guide.fr.md) | Español | [Italiano](User_Guide.it.md)

Esta guía muestra cómo analizar una SBOM con el comando `shieldbom` y cómo leer
los resultados. También muestra cómo detener un pipeline de CI con el código de
salida y cómo enviar análisis a un `shieldbom-server`. La guía se aplica a
ShieldBOM 0.3.5.

Cada opción, valor predeterminado y campo de la API figura en la
[referencia](../REFERENCE.md). Para instalar y operar el servidor, consultar la
[guía del administrador](Administrator_Guide.es.md). Para encontrar la causa de
un fallo, consultar la
[guía de solución de problemas](Troubleshooting_Guide.es.md).

## Qué comprueba ShieldBOM

ShieldBOM lee una lista de materiales de software (SBOM) y realiza dos
comprobaciones en cada componente:

- **Vulnerabilidades.** ShieldBOM compara el nombre, la versión, la URL de
  paquete (PURL) y el CPE del componente con datos públicos de vulnerabilidades.
- **Licencias.** ShieldBOM detecta licencias copyleft, licencias ausentes e
  identificadores de licencia que no conoce.

ShieldBOM no modifica el archivo SBOM. Los resultados van a la salida estándar.
Los mensajes de progreso, las advertencias y las notas van a la salida de error
estándar.

### Formatos SBOM admitidos

| Formato   | Versiones        | Extensiones de archivo detectadas |
| --------- | ---------------- | --------------------------------- |
| SPDX      | 2.3 (JSON)       | `.spdx.json`                      |
| SPDX      | 2.3 (tag-value)  | `.spdx`, `.spdx.tv`               |
| CycloneDX | 1.4 a 1.7 (JSON) | `.cdx.json`, `.bom.json`          |
| CycloneDX | 1.4 a 1.7 (XML)  | `.cdx.xml`, `.bom.xml`            |

Si el nombre del archivo tiene otra extensión, ShieldBOM examina el contenido.
Un archivo JSON con `spdxVersion` es SPDX. Un archivo JSON con `bomFormat` es
CycloneDX. Un archivo que empieza por `SPDXVersion:` es SPDX tag-value. Un
archivo XML que contiene `cyclonedx` es CycloneDX XML.

ShieldBOM acepta archivos de hasta 50 MiB y de hasta 100 000 componentes. Los
campos de CycloneDX que lee ShieldBOM figuran en el [README](../README.md).

### Fuentes de vulnerabilidades

| Fuente   | Cuándo la usa ShieldBOM                                                        |
| -------- | ------------------------------------------------------------------------------ |
| OSV.dev  | Para cada componente con un tipo de PURL que OSV.dev cubre                     |
| NVD      | Para los componentes sin tal PURL, y para todos con `--nvd`                    |
| CISA KEV | Para cada análisis en línea, para marcar vulnerabilidades explotadas conocidas |

Un análisis en línea necesita una conexión de red con estos servicios. Un
análisis sin conexión usa solo una copia local de los datos de vulnerabilidades.
El análisis sin conexión no usa el catálogo CISA KEV.

## Requisitos previos

- Un comando `shieldbom` instalado. El [README](../README.md) describe el
  procedimiento de instalación.
- Un archivo SBOM en uno de los formatos admitidos.
- Para un análisis en línea: una conexión de red con OSV.dev, la NVD y el
  catálogo CISA KEV.

## Comprobar la versión instalada

1. Mostrar la versión:

   ```bash
   shieldbom version
   ```

   La salida es similar a:

   ```text
   shieldbom 0.3.5
   ```

## Validar un archivo SBOM

Validar un archivo antes de analizarlo. La validación lee el archivo y cuenta
los componentes. No busca vulnerabilidades.

1. Validar el archivo de ejemplo SPDX:

   ```bash
   shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   La salida es:

   ```text
   Valid SPDX 2.3 (JSON) with 9 components
   ```

2. Si la salida empieza por `Validation failed:`, el formato no es compatible o
   el archivo no es correcto. Corregir el archivo SBOM. Después, repetir el paso
   1\.

El código de salida es 0 para un archivo válido y 2 para un archivo no válido.

## Analizar los archivos SBOM de ejemplo

El directorio `examples/` contiene un producto de firmware en dos formatos. El
[README de los ejemplos](../examples/README.md) describe los componentes.

1. Analizar el ejemplo SPDX:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

2. Analizar el ejemplo CycloneDX:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json
   ```

3. Leer la tabla de la salida. La sección «Leer los resultados del análisis» de
   esta guía explica la tabla.

Los ejemplos contienen un componente BusyBox con la licencia `GPL-2.0-only`. Por
ello, cada análisis de los ejemplos muestra un problema de licencia. Un análisis
completo de los ejemplos da el código de salida 1.

## Analizar un archivo SBOM propio

1. Analizar el archivo:

   ```bash
   shieldbom scan your-product.spdx.json
   ```

2. Leer las líneas de la salida de error estándar. La primera línea indica el
   número de componentes y el formato detectado:

   ```text
   Parsed 9 components from "your-product.spdx.json" (SPDX 2.3 (JSON))
   ```

3. Leer los resultados en la salida estándar.

4. Comprobar el código de salida:

   ```bash
   echo $?
   ```

Para consultar la NVD para todos los componentes, añadir `--nvd`. La NVD limita
la tasa de solicitudes. Por ello, un análisis con `--nvd` es más lento. Para
obtener un límite más alto, definir una clave de API de la NVD en la variable de
entorno `SHIELDBOM_NVD_API_KEY` antes del análisis.

## Seleccionar un formato de salida

Usar `--format` (forma corta `-f`) para seleccionar el formato de los
resultados. El formato predeterminado es `table`.

| Formato | Contenido                                    | Uso                                |
| ------- | -------------------------------------------- | ---------------------------------- |
| `table` | Tabla de texto para un terminal              | Revisión manual                    |
| `json`  | El informe de análisis completo en JSON      | Scripts, envío al servidor         |
| `sarif` | SARIF 2.1.0                                  | Herramientas de análisis de código |
| `html`  | Informe HTML                                 | Revisión en un navegador web       |
| `cra`   | Informe HTML para la EU Cyber Resilience Act | Documentación técnica              |

Todos los formatos escriben en la salida estándar. Para conservar un informe,
redirigir la salida estándar a un archivo.

1. Escribir un informe JSON:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Escribir un informe HTML:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format html > report.html
   ```

3. Abrir `report.html` en un navegador web.

### Crear un informe CRA

El formato `cra` necesita la identificación del producto y del fabricante.

1. Escribir el informe CRA con los datos del producto:

   ```bash
   shieldbom scan sbom.spdx.json --format cra --product-name "Smart Gateway" --product-version "2.4.1" --manufacturer "Example Manufacturer" --support-period "5 years from 2026-01-01" --update-mechanism "Signed OTA over HTTPS" > cra-report.html
   ```

2. Leer la salida de error estándar. Si falta un valor, ShieldBOM muestra esta
   advertencia:

   ```text
   Warning: incomplete product identification (--product-name, --product-version, --manufacturer missing). The CRA report will contain placeholders and is marked as not suitable for compliance use.
   ```

3. Si aparece la advertencia, añadir las opciones que faltan. Después, repetir
   el paso 1.

> **AVISO:** El informe CRA no certifica la conformidad con la EU Cyber
> Resilience Act. Las decisiones de cumplimiento son responsabilidad del
> usuario.

### Escribir una insignia de estado

1. Añadir `--badge` y una ruta para el archivo SVG:

   ```bash
   shieldbom scan sbom.cdx.json --badge shieldbom-badge.svg
   ```

2. Copiar el fragmento de README que ShieldBOM escribe en la salida de error
   estándar.

## Leer los resultados del análisis

El formato `table` tiene estas partes:

- Una cabecera con el archivo, el formato detectado y el número de componentes.
- Una línea de resumen con el número de hallazgos críticos, altos, medios y
  bajos.
- La sección `Vulnerabilities`. Cada línea muestra la gravedad, el identificador
  de la vulnerabilidad, el componente y la versión. Las líneas siguientes
  muestran una descripción breve y, si existen, los datos de la tabla siguiente.
- La sección `License Issues`. Cada línea muestra el tipo de problema, el
  componente, la versión y una descripción.
- La línea `No issues found.` si el análisis está completo y no tiene hallazgos.

ShieldBOM escribe un descargo de responsabilidad en la salida de error estándar
después de la tabla.

| Línea bajo un hallazgo | Significado                                                                            |
| ---------------------- | -------------------------------------------------------------------------------------- |
| `Fix: upgrade to`      | La primera versión que corrige la vulnerabilidad                                       |
| `CISA KEV`             | La vulnerabilidad está en el catálogo de CISA de vulnerabilidades explotadas conocidas |
| `Unconfirmed:`         | Los datos de la NVD no confirman que esta versión esté afectada                        |

Ejemplo de problema de licencia de los archivos de ejemplo:

```text
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected - may conflict with proprietary distribution
```

### Niveles de gravedad

ShieldBOM usa estos niveles de gravedad: `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`,
`NONE` y `UNKNOWN`. Un hallazgo tiene el nivel `UNKNOWN` si la fuente no indica
gravedad. La línea de resumen no cuenta los hallazgos `UNKNOWN`.

### Advertencias y notas en la salida de error estándar

Leer la salida de error estándar después de cada análisis. Estos mensajes
indican que un resultado no está completo:

| El mensaje empieza por         | Significado                                                            |
| ------------------------------ | ---------------------------------------------------------------------- |
| `Warning: SCAN INCOMPLETE`     | Una o más consultas fallaron. El código de salida es 2.                |
| `Note: ... Debian/Ubuntu`      | Algunos paquetes de Debian o Ubuntu no tienen datos de paquete fuente. |
| `Note: offline scan.`          | Solo se usaron los datos locales. No se comprobó CISA KEV.             |
| `Warning: No components found` | La SBOM no tiene componentes. El código de salida es 2.                |

Un resultado sin hallazgos no demuestra que un componente no tenga
vulnerabilidades.

## Problemas de licencia

ShieldBOM informa de tres tipos de problemas de licencia:

| Tipo en JSON       | Tipo en la tabla  | Causa                                             |
| ------------------ | ----------------- | ------------------------------------------------- |
| `CopyleftDetected` | `Copyleft`        | Una licencia copyleft, por ejemplo `GPL-2.0-only` |
| `MissingLicense`   | `Missing License` | El componente no tiene licencia                   |
| `UnknownLicense`   | `Unknown License` | ShieldBOM no conoce el identificador de licencia  |

ShieldBOM ignora los identificadores `LicenseRef-`, `NOASSERTION` y `NONE`. Una
licencia copyleft no es un error. Puede entrar en conflicto con la distribución
de software propietario. Examinar cada hallazgo copyleft con el equipo jurídico.

Cada problema de licencia fija el código de salida en 1. La opción `--severity`
no cambia este comportamiento.

## Analizar sin conexión de red

Un análisis sin conexión usa una base de datos local de vulnerabilidades en
`~/.shieldbom/vuln.db`. El comando `db update` llena esta base de datos desde
OSV.dev para una lista fija de paquetes. Por ello, un análisis sin conexión
encuentra menos vulnerabilidades que un análisis en línea.

### Preparar la base de datos local

Realizar estos pasos en un ordenador con conexión de red.

1. Descargar los datos de vulnerabilidades:

   ```bash
   shieldbom db update
   ```

2. Mostrar el estado de la base de datos:

   ```bash
   shieldbom db info
   ```

3. Comprobar que la línea `Last updated:` muestra la fecha actual.

### Trasladar la base de datos a un ordenador sin conexión de red

1. En el ordenador conectado, exportar la base de datos:

   ```bash
   shieldbom db export vuln-db.sqlite
   ```

2. Copiar `vuln-db.sqlite` al ordenador sin conexión de red.

3. En ese ordenador, importar el archivo:

   > **AVISO:** La importación sustituye la base de datos local en
   > `~/.shieldbom/vuln.db`. Si es necesario conservar la base de datos actual,
   > exportarla primero.

   ```bash
   shieldbom db import vuln-db.sqlite
   ```

4. Comprobar que la salida muestra `Database imported successfully.`

### Ejecutar un análisis sin conexión

1. Analizar el archivo en modo sin conexión:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --offline
   ```

2. Leer las advertencias sobre la antigüedad de la base de datos:

   | Antigüedad de la base de datos | Resultado                                                   |
   | ------------------------------ | ----------------------------------------------------------- |
   | Menos de 7 días                | Ningún mensaje                                              |
   | De 7 a 29 días                 | Una advertencia. El análisis continúa.                      |
   | 30 días o más                  | Un error. El análisis se detiene con el código de salida 2. |

3. Si la base de datos tiene 30 días o más, actualizarla. Si no es posible
   actualizarla, añadir `--allow-stale` al comando.

Si la base de datos local no existe, el análisis sin conexión se detiene con
este mensaje:

```text
Error: Database error: Local vulnerability database not found at /home/user/.shieldbom/vuln.db. Run 'shieldbom db update' first.
```

## Usar el código de salida en un pipeline de CI

El comando `scan` devuelve uno de estos códigos de salida:

| Código de salida | Significado                                                                      |
| ---------------- | -------------------------------------------------------------------------------- |
| 0                | El análisis está completo. Ningún hallazgo alcanza o supera el umbral.           |
| 1                | Una vulnerabilidad alcanza o supera el umbral, o existe un problema de licencia. |
| 2                | La entrada no es válida, o el análisis no está completo.                         |

El código de salida 2 tiene prioridad sobre el código de salida 1. Un análisis
incompleto da el código de salida 2, aunque haya encontrado vulnerabilidades.

Algunos otros errores también dan el código de salida 1. Por ejemplo, una base
de datos local ausente en modo sin conexión y un envío fallido con `--sync`. La
causa figura en la salida de error estándar.

### Definir el umbral de gravedad

La opción `--severity` define el umbral para el código de salida. Los valores
son `critical`, `high`, `medium`, `low` y `none`. El valor predeterminado es
`medium`.

El umbral no filtra el informe. El informe siempre muestra todos los hallazgos.
Un hallazgo con el nivel `UNKNOWN` siempre alcanza o supera el umbral.

1. Detener el pipeline solo con hallazgos altos y críticos:

   ```bash
   shieldbom scan sbom.cdx.json --severity high
   ```

### Añadir ShieldBOM a un pipeline de CI

El comando `init` escribe una configuración de CI y un archivo `shieldbom.toml`
en el directorio actual.

1. Ir al directorio raíz del proyecto.

2. Crear el workflow de GitHub Actions:

   ```bash
   shieldbom init --ci github
   ```

   El comando escribe `.github/workflows/shieldbom.yml` y `shieldbom.toml`.

3. Para GitLab CI, usar `--ci gitlab` en su lugar. El comando escribe
   `gitlab-shieldbom.yml`. Copiar el job de este archivo en `.gitlab-ci.yml`.

4. Abrir el archivo del workflow. Cambiar `sbom.cdx.json` por la ruta de la SBOM
   del proyecto.

5. Confirmar (commit) los archivos y enviarlos (push).

Si un archivo existe, `init` se detiene con un error. Para sustituir el archivo,
añadir `--force`.

> **AVISO:** En ShieldBOM 0.3.5, el comando `scan` no lee `shieldbom.toml`.
> Indicar las opciones en la línea de comandos.

## Usar la API del servidor

Un `shieldbom-server` guarda los resultados de los análisis de cada cuenta. El
servidor escucha en el puerto 3000 y usa HTTP sin cifrar. En los ejemplos, la
URL del servidor es `http://localhost:3000`. Usar la URL que indique el
administrador.

Todos los cuerpos de solicitud y respuesta son JSON. Una respuesta de error
tiene un campo, `error`, por ejemplo `{"error":"invalid email"}`.

### Obtener una clave de API

1. Registrar una cuenta con la dirección de correo electrónico propia:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/auth/register -H 'Content-Type: application/json' -d '{"email":"user@example.com"}'
   ```

2. Leer la respuesta. La respuesta es similar a:

   ```json
   {"account_id":"acc_a05d7e0f-a029-40c0-b416-f177fb735a83","email":"user@example.com","api_key":"sk_live_...","key_prefix":"sk_live_98273a9","plan":"free"}
   ```

3. Guardar el valor de `api_key` en un almacén de secretos.

   > **AVISO:** El servidor muestra la clave de API una sola vez. El servidor
   > guarda solo un hash de la clave. Una clave perdida no se puede recuperar.

4. Definir la clave en el entorno de la shell:

   ```bash
   export SHIELDBOM_API_KEY='sk_live_...'
   ```

Cada dirección de correo electrónico se puede registrar una sola vez. Un segundo
registro devuelve HTTP 400 con `email already registered`.

### Enviar un análisis con el comando shieldbom

1. Definir la URL del servidor:

   ```bash
   export SHIELDBOM_SERVER_URL=http://localhost:3000
   ```

2. Analizar el archivo y enviar el resultado:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --sync
   ```

3. Comprobar que la salida de error estándar muestra una línea similar a:

   ```text
   Scan uploaded successfully (id: a7df5326-a05e-4ef7-9e93-b4be9263497e, components: 9, vulns: 24)
   ```

> **AVISO:** Sin `SHIELDBOM_SERVER_URL` ni `--server`, `--sync` envía el
> resultado a `https://api.shieldbom.com`.

### Enviar un análisis con curl

1. Escribir el resultado del análisis en JSON:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Enviar el archivo al servidor:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/scans -H "Authorization: Bearer $SHIELDBOM_API_KEY" -H 'Content-Type: application/json' --data-binary @report.json
   ```

3. Leer la respuesta. El campo `id` identifica el análisis en el servidor.

### Listar los análisis propios

El servidor muestra solo los análisis de la cuenta. El análisis más reciente
aparece primero.

1. Obtener la primera página de análisis:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans'
   ```

2. Obtener la página siguiente. Fijar `offset` en el número de análisis ya
   obtenidos:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans?limit=20&offset=20'
   ```

3. Repetir el paso 2 con un `offset` mayor hasta que la respuesta sea `[]`.

| Parámetro | Predeterminado | Valores permitidos                                                      |
| --------- | -------------- | ----------------------------------------------------------------------- |
| `limit`   | 20             | De 1 a 100. Un valor menor pasa a ser 1. Un valor mayor pasa a ser 100. |
| `offset`  | 0              | 0 o más. Un valor negativo pasa a ser 0.                                |

Cada elemento de la lista contiene los recuentos del análisis:
`total_components`, `total_vulns`, `critical_count`, `high_count`,
`medium_count`, `low_count` y `license_issues`.

### Obtener un análisis

1. Obtener el análisis con su identificador:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" http://localhost:3000/api/v1/scans/a7df5326-a05e-4ef7-9e93-b4be9263497e
   ```

2. Leer el campo `report`. Este campo contiene el informe de análisis completo.

Si el análisis no existe en la cuenta, el servidor devuelve HTTP 404.

### Errores de la API

| Estado HTTP | Valor de `error`               | Causa                                                |
| ----------- | ------------------------------ | ---------------------------------------------------- |
| 400         | `invalid email`                | La dirección de correo está vacía o no contiene `@`  |
| 400         | `email already registered`     | Ya existe una cuenta para esta dirección de correo   |
| 401         | `missing Authorization header` | La solicitud no tiene la cabecera `Authorization`    |
| 401         | `invalid Authorization format` | La cabecera no empieza por `Bearer`                  |
| 401         | `invalid or revoked API key`   | El servidor no conoce la clave de API                |
| 404         | `scan <id> not found`          | El identificador del análisis no existe en la cuenta |

Si el cuerpo de `POST /api/v1/scans` no es un informe JSON de ShieldBOM, el
servidor devuelve HTTP 422 con un mensaje de texto sin formato.

## Documentos relacionados

- [Referencia](../REFERENCE.md): todos los comandos, opciones, variables de
  entorno y campos de la API.
- [README](../README.md): instalación y descripción general del producto.
- [README de los ejemplos](../examples/README.md): los archivos SBOM de ejemplo.
- [Guía del administrador](Administrator_Guide.es.md): instalar y operar
  `shieldbom-server`.
- [Guía de solución de problemas](Troubleshooting_Guide.es.md): causas y
  correcciones de los fallos.

## Referencias

Especificaciones y servicios:

- [Especificación SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Descripción general de la especificación CycloneDX](https://cyclonedx.org/specification/overview/)
- [Esquema OSV](https://ossf.github.io/osv-schema/)
- [Documentación de la API de OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Catálogo CISA Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: especificación de nombres CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Especificación Package URL (PURL)](https://github.com/package-url/purl-spec)
- [Especificación OASIS SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [Reglamento (UE) 2024/2847, la Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Herramientas:

- [Manual de curl](https://curl.se/docs/manpage.html)

Documentos relacionados en este repositorio:

- [Referencia de ShieldBOM: comandos, opciones y API HTTP](../REFERENCE.md)
- [Guía del administrador](Administrator_Guide.es.md)
- [Guía de solución de problemas](Troubleshooting_Guide.es.md)
- [Guía del desarrollador](Developer_Guide.es.md)
- [Documentación de arquitectura arc42](arc42/en/)
