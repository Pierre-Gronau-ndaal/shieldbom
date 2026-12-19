# Guía de administración de bomscan

[English](Administrator_Guide.md), [Deutsch](Administrator_Guide.de.md),
[Français](Administrator_Guide.fr.md), Español,
[Italiano](Administrator_Guide.it.md)

Esta guía describe la compilación, la instalación, la configuración y la
operación de bomscan 0.3.9. Cubre el comando `bomscan` y la API HTTP
`bomscan-server`. También cubre la copia de seguridad, la recuperación y la
gestión de las claves de API.

Todas las opciones, valores predeterminados y campos de la API están en la
[referencia](../REFERENCE.md). El análisis de un SBOM se describe en la
[guía del usuario](User_Guide.md). Las causas de los fallos se describen en la
[guía de solución de problemas](Troubleshooting_Guide.md).

## Mensajes de seguridad

Leer estos mensajes antes de instalar `bomscan-server`. Los mensajes se aplican
a toda esta guía.

**AVISO:** Tráfico de red sin cifrar. `bomscan-server` usa HTTP simple en
`0.0.0.0:3000`. Las claves de API y los informes de análisis se pueden leer en
la red. Poner el servidor detrás de un proxy inverso que termine TLS. Bloquear
el puerto 3000 para todos los demás hosts.

**AVISO:** Registro abierto. Cualquier cliente que llegue al servidor puede
crear una cuenta y una clave de API. El servidor no tiene límite de peticiones
ni verificación del correo electrónico. Permitir la conexión solo a clientes de
confianza.

**AVISO:** No hay API para revocar claves. El servidor no tiene ningún endpoint
que revoque o renueve una clave de API. Para revocar una clave, modificar la
base de datos a mano. Ver [Revocar una clave de API](#revocar-una-clave-de-api).

## Componentes

| Componente       | Tipo            | Datos                                                       |
| ---------------- | --------------- | ----------------------------------------------------------- |
| `bomscan`        | Comando         | Datos locales de vulnerabilidades en `~/.bomscan/`          |
| `bomscan-server` | API HTTP        | Archivo SQLite `bomscan-server.db`                          |
| `bomscan-core`   | Biblioteca Rust | Ninguno. Los dos programas anteriores usan esta biblioteca. |

El comando `bomscan` no necesita el servidor. El servidor solo es necesario para
`bomscan scan --sync`, que envía los informes de análisis a un servidor.

## Plataformas compatibles

La versión de GitLab contiene binarios precompilados de `bomscan` para estos
destinos:

| Sistema | Arquitectura | Tripleta de destino          |
| ------- | ------------ | ---------------------------- |
| Linux   | x86_64       | `x86_64-unknown-linux-musl`  |
| Linux   | arm64        | `aarch64-unknown-linux-musl` |
| macOS   | x86_64       | `x86_64-apple-darwin`        |
| macOS   | arm64        | `aarch64-apple-darwin`       |
| Windows | x86_64       | `x86_64-pc-windows-gnu`      |
| Windows | arm64        | `aarch64-pc-windows-gnullvm` |

El workflow `release.yml` de la réplica de GitHub genera archivos para
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`
y `x86_64-pc-windows-msvc`.

La CI ejecuta las pruebas solo en `ubuntu-latest`. Los demás destinos se
compilan desde el código fuente donde haya Rust y un compilador de C. Estos
destinos no se prueban.

Los comandos `db` y los análisis sin conexión encuentran los datos locales a
través de la variable de entorno `HOME`. Sin `HOME`, estos comandos fallan. En
Windows, definir `HOME` antes de usarlos.

## Despliegue

### Requisitos previos

- Git.
- Una cadena de herramientas de Rust con Cargo. La CI usa la cadena estable
  actual. El workspace no declara ninguna versión mínima de Rust.
- Un compilador de C. El SQLite incluido y el proveedor TLS `ring` contienen
  código C.
- En Linux, `readelf` de GNU binutils, para la comprobación de bastionado.

### Compilar el comando desde el código fuente

1. Obtener el código fuente:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Compilar el comando `bomscan`:

   ```bash
   cargo build --release --locked -p bomscan
   ```

3. Comprobar que el binario arranca:

   ```bash
   ./target/release/bomscan --version
   ```

4. Comprobar que la salida es `bomscan 0.3.9`.

5. Opcional: instalar el binario en `$HOME/.cargo/bin`:

   ```bash
   cargo install --locked --path crates/bomscan-cli
   ```

### Compilar el servidor desde el código fuente

La versión de GitLab y crates.io no contienen el servidor. Compilar el servidor
desde el código fuente.

1. En el directorio del código fuente, compilar el servidor:

   ```bash
   cargo build --release --locked -p bomscan-server
   ```

2. Copiar `target/release/bomscan-server` al host del servidor.

### Instalar un binario publicado

El repositorio principal es
[vPierre/ndaal_public_bomscan en GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
El repositorio de GitHub es una réplica. Las versiones de GitLab son las
versiones canónicas. Usar uno de estos procedimientos.

Para instalar desde crates.io, ejecutar este comando. Cargo compila el binario
desde el código fuente, por lo que se necesitan los requisitos previos
anteriores:

```bash
cargo install bomscan --locked
```

Para instalar el binario precompilado con
[cargo-binstall](https://github.com/cargo-bins/cargo-binstall), ejecutar este
comando. `cargo binstall` no comprueba los archivos de suma de comprobación:

```bash
cargo binstall bomscan
```

Para descargar y verificar el binario precompilado:

1. Fijar la versión y la tripleta de destino del host:

   ```bash
   version=0.3.9
   target=x86_64-unknown-linux-musl
   base="https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases/v${version}/downloads"
   ```

2. Descargar el binario y la lista de sumas de comprobación:

   ```bash
   curl -fLO "${base}/bomscan-${version}-${target}"
   curl -fLO "${base}/bomscan-${version}-SHA256SUMS.txt"
   ```

3. Verificar el binario. En macOS, usar `shasum -a 256 -c -` en lugar de
   `sha256sum -c -`:

   ```bash
   grep " bomscan-${version}-${target}\$" "bomscan-${version}-SHA256SUMS.txt" | sha256sum -c -
   ```

4. Comprobar que la salida termina en `OK`. Si no es así, no usar el binario.

5. Instalar el binario:

   ```bash
   install -m 0755 "bomscan-${version}-${target}" "$HOME/.cargo/bin/bomscan"
   ```

En Windows, el binario tiene el sufijo `.exe`. Cada binario tiene además los
archivos de suma de comprobación `.sha-256`, `.sha-512`, `.sha3-512`,
`.blake3-512` y `.shake256-512`. Las herramientas de publicación se describen en
[release/README.md](../release/README.md).

El workflow `.github/workflows/release.yml` de la réplica de GitHub genera
archivos tar y zip al enviar una etiqueta `v*`. No publica sumas de comprobación
ni firmas. Usar en su lugar la versión de GitLab.

### Bastionado de los binarios

La compilación de publicación tiene estos ajustes:

| Ajuste                     | Origen                        | Resultado                                             |
| -------------------------- | ----------------------------- | ----------------------------------------------------- |
| mimalloc, modo `secure`    | `Cargo.toml`, ambos `main.rs` | Páginas de guarda y listas libres cifradas            |
| `panic = "abort"`          | `[profile.release]`           | Un pánico detiene el proceso                          |
| `overflow-checks = true`   | `[profile.release]`           | Un desbordamiento de entero provoca un pánico         |
| `relro-level=full`         | `.cargo/config.toml`          | Full RELRO en todos los destinos Linux                |
| `-z noexecstack`           | `.cargo/config.toml`          | Pila no ejecutable (NX) en todos los destinos Linux   |
| `-static-pie`              | `.cargo/config.toml`          | PIE en los destinos musl                              |
| `-fstack-protector-strong` | `.cargo/config.toml`, `[env]` | Canarios de pila en el código C en los destinos Linux |

Las opciones solo se aplican cuando Cargo compila para una tripleta de destino
Linux. Comprobar el bastionado de cada binario Linux antes de desplegarlo:

1. Ejecutar la comprobación sobre los binarios:

   ```bash
   bash scripts/verify_elf_hardening.sh --no-emoji \
     target/release/bomscan target/release/bomscan-server
   ```

2. Comprobar que el código de salida es 0. El código 1 significa que falta PIE,
   Full RELRO o NX. El código 2 significa que falta `readelf`.

3. Si el código de salida no es 0, no desplegar el binario.

Las opciones del script se describen en
[verify_elf_hardening.README.md](../scripts/verify_elf_hardening.README.md).

## Referencia de configuración

Esta sección da un resumen. Las listas completas están en la
[referencia](../REFERENCE.md).

### Variables de entorno

| Variable              | Usada por                   | Función                                                |
| --------------------- | --------------------------- | ------------------------------------------------------ |
| `BOMSCAN_API_KEY`     | `scan --sync`               | Valor predeterminado de `--api-key`                    |
| `BOMSCAN_SERVER_URL`  | `scan --sync`               | Valor predeterminado de `--server`                     |
| `BOMSCAN_NVD_API_KEY` | `scan`                      | Clave de API de NVD. Reduce la pausa entre peticiones. |
| `HOME`                | `scan --offline`, `db`      | Directorio padre de `.bomscan/vuln.db`                 |
| `RUST_LOG`            | `bomscan`, `bomscan-server` | Filtro de registro, por ejemplo `info` o `debug`       |

### Ajustes del servidor

`bomscan-server` no tiene opciones de línea de comandos y no lee ningún archivo
de configuración. El archivo `crates/bomscan-server/src/main.rs` fija estos
valores:

| Ajuste               | Valor                                                  |
| -------------------- | ------------------------------------------------------ |
| Dirección de escucha | `0.0.0.0:3000`, HTTP simple                            |
| Base de datos        | `bomscan-server.db` en el directorio de trabajo actual |
| Cuerpo de petición   | Como máximo 2 MiB. Un cuerpo mayor da HTTP 413.        |
| Registro             | `RUST_LOG`, salida en stdout                           |

Para cambiar la dirección o el puerto, hay que modificar el código fuente.

### Archivos de configuración

`bomscan init` escribe `bomscan.toml`. En la versión 0.3.9, `bomscan` no lee
este archivo. Todos los ajustes vienen de las opciones y de las variables de
entorno.

### Servidor predeterminado del comando

El valor predeterminado de `--server` es `https://api.shieldbom.com`. Este host
no forma parte de este repositorio.

> **AVISO:** Datos enviados a un host externo. Sin `--server` ni
> `BOMSCAN_SERVER_URL`, `scan --sync` envía el informe completo a
> `https://api.shieldbom.com`. En cada host que use `--sync`, definir
> `BOMSCAN_SERVER_URL` con la URL del servidor propio.

## Operar el servidor

### Requisitos previos del servidor

- El binario `bomscan-server`. Ver
  [Compilar el servidor desde el código fuente](#compilar-el-servidor-desde-el-c%C3%B3digo-fuente).
- Un directorio para la base de datos. El usuario del servicio debe tener
  permiso de escritura en él.
- Un proxy inverso que termine TLS, por ejemplo nginx.
- Un cortafuegos que bloquee el puerto TCP 3000 para todos los hosts salvo el
  proxy.

### Arrancar el servidor

El servidor crea `bomscan-server.db` en el directorio de trabajo actual. Por
tanto, el directorio de trabajo determina la ubicación de la base de datos.

1. Ir al directorio de datos:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Arrancar el servidor con el nivel de registro `info`:

   ```bash
   RUST_LOG=info /usr/local/bin/bomscan-server
   ```

3. Comprobar que el registro muestra `bomscan server listening on 0.0.0.0:3000`.

4. En un segundo terminal, consultar el endpoint de salud:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

5. Comprobar que la salida es `ok`.

El servidor no tiene un apagado ordenado. Para detener el servidor, enviar
`SIGINT` o `SIGTERM`.

### Operar el servidor como servicio systemd

Esta unidad es un ejemplo. El proyecto no la prueba. `StateDirectory` crea
`/var/lib/bomscan-server`, y `WorkingDirectory` coloca allí la base de datos.

```ini
[Unit]
Description=bomscan server
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/bomscan-server
Environment=RUST_LOG=info
DynamicUser=yes
StateDirectory=bomscan-server
WorkingDirectory=/var/lib/bomscan-server
UMask=0077
Restart=on-failure
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes

[Install]
WantedBy=multi-user.target
```

`Restart=on-failure` es importante. La compilación de publicación detiene el
proceso ante un pánico (`panic = "abort"`). Sin una regla de reinicio, el
servidor permanece detenido.

### Poner el servidor detrás de un proxy inverso TLS

El servidor escucha en todas las interfaces. Solo un cambio en el código fuente
puede modificarlo. Por tanto, el cortafuegos y el proxy deben proteger el
servidor.

Este ejemplo de nginx muestra una configuración de proxy para los pasos
siguientes. Adaptar el nombre de host, las rutas de los certificados y la red
permitida.

```nginx
server {
    listen 443 ssl;
    server_name bomscan.example.com;
    ssl_certificate     /etc/ssl/bomscan/fullchain.pem;
    ssl_certificate_key /etc/ssl/bomscan/privkey.pem;
    client_max_body_size 2m;

    location = /api/v1/auth/register {
        allow 192.0.2.0/24;
        deny  all;
        proxy_pass http://127.0.0.1:3000;
    }

    location / {
        proxy_pass http://127.0.0.1:3000;
    }
}
```

1. Configurar el cortafuegos para bloquear el puerto TCP 3000 para todos los
   hosts salvo el proxy.

2. Configurar el proxy para terminar TLS y reenviar las peticiones al puerto
   3000\.

3. En el proxy, fijar el tamaño máximo del cuerpo de petición en 2 MiB o menos.
   El servidor rechaza cuerpos mayores.

4. Opcional: en el proxy, limitar el acceso a `POST /api/v1/auth/register`. Por
   ejemplo, permitir solo la red de los administradores.

5. Desde un cliente, consultar el endpoint de salud a través del proxy:

   ```bash
   curl https://bomscan.example.com/health
   ```

6. Comprobar que la salida es `ok`.

7. Desde un host que no sea el proxy, comprobar que una conexión al puerto 3000
   falla.

## Operación diaria

### Controlar la autoactualización

Desde la versión 0.3.7, `bomscan` puede sustituirse por una release más nueva
del servidor de releases de GitLab. Solo lo hace cuando un usuario ejecuta
`bomscan --self-update`. Nunca se actualiza en segundo plano.

Para prohibir la autoactualización en un host, definir esta variable para todos
los usuarios, por ejemplo en `/etc/environment`:

```bash
BOMSCAN_NO_SELF_UPDATE=1
```

Entonces `bomscan --self-update` se niega con el código de salida 3.
`bomscan --check-update` sigue disponible; no cambia nada. Usar este ajuste
cuando un gestor de paquetes o una herramienta de gestión de configuración
administra el binario.

Para comprobar desde un script si hay una release nueva, usar el código de
salida:

```bash
bomscan --check-update
case $? in
  0) echo "actualizado, o el servidor de actualizaciones no es accesible" ;;
  10) echo "hay una release más nueva" ;;
esac
```

> **PRECAUCIÓN:** La actualización se verifica con el archivo de sumas SHA-256
> de la misma release. Esto prueba la integridad, no la autenticidad. La release
> no está firmada. Si se necesita autenticidad, instalar desde el código fuente
> o desde un paquete revisado.

### Leer los registros

Los dos programas escriben sus registros en stdout mediante `tracing`.
`RUST_LOG` define el filtro. Sin `RUST_LOG`, solo se escriben los errores.

| `RUST_LOG`  | Resultado                                                 |
| ----------- | --------------------------------------------------------- |
| sin definir | Solo errores. El servidor no escribe mensaje de arranque. |
| `info`      | Además, el mensaje de arranque del servidor               |
| `debug`     | Más detalles, también de las bibliotecas                  |

El servidor no escribe una línea de registro por petición. Para registrar las
peticiones, usar el registro de accesos del proxy inverso.

Si el servidor se ejecuta como servicio systemd, leer el registro con este
comando:

```bash
journalctl -u bomscan-server.service
```

### Supervisar el servidor

1. Enviar una petición al endpoint de salud:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

2. Comprobar que la salida es `ok` y que el estado HTTP es 200.

3. Si la petición falla, leer el registro y volver a arrancar el servidor.

El servidor usa una sola conexión SQLite para todas las peticiones. El servidor
procesa las peticiones una tras otra. Una petición lenta retrasa todas las
demás.

### Actualizar los datos de vulnerabilidades sin conexión

Los análisis sin conexión usan el archivo local `~/.bomscan/vuln.db`. Un
análisis sin conexión da un aviso cuando los datos tienen 7 días o más. Se
detiene con el código de salida 2 cuando los datos tienen 30 días o más, salvo
con `--allow-stale`.

Realizar estos pasos en un host con conexión de red a `api.osv.dev`:

1. Descargar los datos de vulnerabilidades:

   ```bash
   bomscan db update
   ```

2. Mostrar el estado de los datos locales:

   ```bash
   bomscan db info
   ```

3. Comprobar que la línea `Last updated:` muestra la fecha actual y que la línea
   `Last attempt:` termina con `(complete)`.

`db update` solo cambia `Last updated:` cuando todos los paquetes iniciales se
obtuvieron por completo. Si no, lista los paquetes fallidos en stderr y termina
con el código de salida 2, de modo que una tarea programada lo detecta. Como
calendario, ejecutar `db update` al menos una vez por semana.

### Trasladar los datos de vulnerabilidades a un host aislado

1. En el host conectado, exportar los datos:

   ```bash
   bomscan db export vuln-db.sqlite
   ```

2. Copiar `vuln-db.sqlite` al host aislado.

3. En el host aislado, importar el archivo:

   > **AVISO:** Sustitución de datos. La importación sustituye
   > `~/.bomscan/vuln.db`. Exportar antes los datos actuales si hay que
   > conservarlos.

   ```bash
   bomscan db import vuln-db.sqlite
   ```

4. Comprobar que la salida muestra `Database imported successfully.`

## Copia de seguridad y recuperación

### Datos que hay que copiar

| Datos                             | Ubicación                                         | Contenido                                                  |
| --------------------------------- | ------------------------------------------------- | ---------------------------------------------------------- |
| Base de datos del servidor        | `bomscan-server.db` en el directorio del servidor | Cuentas, hashes de las claves de API, informes de análisis |
| Datos locales de vulnerabilidades | `~/.bomscan/vuln.db` de cada usuario              | Datos de `db update` o `db import`                         |

La base de datos del servidor es la única copia de las cuentas y de los informes
de análisis. Los datos locales de vulnerabilidades se pueden descargar de nuevo
con `db update`.

### Copiar la base de datos del servidor

El comando `sqlite3` hace una copia coherente mientras el servidor está en
marcha.

1. Ir al directorio de datos:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Hacer una copia de la base de datos:

   ```bash
   sqlite3 bomscan-server.db ".backup 'bomscan-server.backup.db'"
   ```

3. Examinar la copia:

   ```bash
   sqlite3 bomscan-server.backup.db "PRAGMA integrity_check;"
   ```

4. Comprobar que la salida es `ok`.

5. Mover la copia al almacenamiento de copias de seguridad.

> **AVISO:** Datos sensibles en la copia de seguridad. La copia contiene las
> direcciones de correo electrónico, los hashes de las claves de API y todos los
> informes de análisis. Proteger la copia con el mismo control de acceso que el
> servidor. Cifrar el almacenamiento de copias de seguridad.

No copiar el archivo de la base de datos con `cp` mientras el servidor está en
marcha. La copia puede ser incoherente.

### Restaurar la base de datos del servidor

> **AVISO:** Pérdida de datos. La restauración sustituye todas las cuentas,
> claves de API y análisis por el contenido de la copia. Los datos escritos
> después de la copia se pierden. Hacer una copia de la base de datos actual
> antes de empezar.

1. Detener el servidor:

   ```bash
   systemctl stop bomscan-server.service
   ```

2. Hacer una copia de la base de datos actual:

   ```bash
   cp /var/lib/bomscan-server/bomscan-server.db /root/bomscan-server.old.db
   ```

3. Copiar la copia de seguridad al directorio de datos:

   ```bash
   cp bomscan-server.backup.db /var/lib/bomscan-server/bomscan-server.db
   ```

4. Arrancar el servidor:

   ```bash
   systemctl start bomscan-server.service
   ```

5. Comprobar que `GET /health` devuelve `ok`.

6. Comprobar que una clave de API conocida puede listar sus análisis con
   `GET /api/v1/scans`.

El servidor no tiene migración de esquema. Restaurar solo una copia de la misma
versión de bomscan.

### Copiar los datos locales de vulnerabilidades

1. Exportar los datos:

   ```bash
   bomscan db export vuln-db-backup.sqlite
   ```

2. Para restaurar los datos, importar el archivo:

   ```bash
   bomscan db import vuln-db-backup.sqlite
   ```

Sin copia de seguridad, ejecutar `bomscan db update` para descargar de nuevo los
datos.

## Gestión de secretos

### Claves de API del servidor

El endpoint `POST /api/v1/auth/register` crea una cuenta y una clave de API. El
endpoint no necesita autenticación.

- La clave tiene la forma `sk_live_` seguida de 40 caracteres hexadecimales. La
  clave procede de un generador de números aleatorios criptográficamente seguro.
- El servidor muestra la clave una sola vez, en la respuesta al registro.
- El servidor guarda solo el hash SHA-256 de la clave y sus 15 primeros
  caracteres (`key_prefix`). El servidor no puede mostrar una clave de nuevo.
- Cada dirección de correo electrónico solo puede registrarse una vez. La API no
  puede dar una segunda clave a una cuenta.

Si un usuario pierde la clave, nadie puede recuperarla. La API no tiene ninguna
función para emitir una clave de sustitución.

### Revocar una clave de API

La tabla `api_keys` tiene la columna `revoked_at`. El servidor rechaza una clave
cuando esta columna tiene un valor. Ningún endpoint ni ningún comando escribe
esta columna. Por tanto, hay que escribir la columna con `sqlite3`.

> **AVISO:** Pérdida de acceso. Nadie puede volver a usar una clave revocada, y
> la API no puede emitir una clave nueva para la misma cuenta. Hacer una copia
> de la base de datos antes de empezar. Ver
> [Copiar la base de datos del servidor](#copiar-la-base-de-datos-del-servidor).

1. Ir al directorio de datos:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Buscar la clave de la cuenta:

   ```bash
   sqlite3 bomscan-server.db \
     "SELECT k.id, k.key_prefix, k.revoked_at FROM api_keys k
      JOIN accounts a ON a.id = k.account_id
      WHERE a.email = 'user@example.com';"
   ```

3. Escribir la hora de revocación para el ID de clave del paso 2:

   ```bash
   sqlite3 bomscan-server.db \
     "UPDATE api_keys SET revoked_at = datetime('now')
      WHERE id = 'key_00000000-0000-0000-0000-000000000000';"
   ```

4. Enviar una petición con la clave revocada a `GET /api/v1/scans`.

5. Comprobar que el servidor devuelve HTTP 401 con `invalid or revoked API key`.

El cambio surte efecto en la siguiente petición. No hace falta reiniciar el
servidor.

### Claves del comando

| Secreto                   | Variable              | Función                                    |
| ------------------------- | --------------------- | ------------------------------------------ |
| Clave de API del servidor | `BOMSCAN_API_KEY`     | Autenticación para `scan --sync`           |
| Clave de API de NVD       | `BOMSCAN_NVD_API_KEY` | Consultas a NVD más rápidas durante `scan` |

Aplicar estas reglas a las dos claves:

- Definir las claves como variables de entorno o como secretos del sistema de
  CI. No escribir las claves en `bomscan.toml`, en scripts ni en el repositorio.
- No usar `--api-key` en un host compartido. Otros usuarios pueden leer la línea
  de comandos en la lista de procesos.
- El comando envía la clave de API del servidor en la cabecera `Authorization`.
  Usar una URL `https://` en `--server` o `BOMSCAN_SERVER_URL`.
- El comando envía la clave de API de NVD solo a `services.nvd.nist.gov`. Un
  valor vacío o no válido da un aviso, y el comando no lo envía.

## Limitaciones conocidas

| Limitación                                                      | Consecuencia para la operación                              |
| --------------------------------------------------------------- | ----------------------------------------------------------- |
| Dirección, puerto y ruta de la base fijados en el código fuente | Usar un cortafuegos, un proxy y el directorio de trabajo    |
| Solo HTTP simple                                                | Usar un proxy inverso TLS                                   |
| Registro abierto, sin límite de peticiones                      | Limitar el acceso en el proxy o en el cortafuegos           |
| No hay API para revocar o renovar claves                        | Revocar las claves a mano con `sqlite3`                     |
| No hay migración de esquema                                     | Restaurar copias solo en la misma versión                   |
| Una sola conexión a la base para todas las peticiones           | El servidor procesa las peticiones una tras otra            |
| Un pánico detiene el proceso del servidor                       | Usar un gestor de servicios que reinicie el servidor        |
| No hay archivo de publicación para el servidor                  | Compilar el servidor desde el código fuente                 |
| `scan --db` no se lee                                           | Los análisis sin conexión usan siempre `~/.bomscan/vuln.db` |

La lista completa de riesgos está en
[Riesgos y deuda técnica](arc42/en/11-risks-and-technical-debt.md).

## Referencias

Documentos de este repositorio:

- [Referencia](../REFERENCE.md): todos los comandos, opciones, variables de
  entorno y campos de la API.
- [Guía del usuario](User_Guide.md): análisis, informes y uso en CI.
- [Guía de solución de problemas](Troubleshooting_Guide.md): causas y
  correcciones de los fallos.
- [Vista de despliegue](arc42/en/07-deployment-view.md): compilación,
  publicación y operación en la documentación de arquitectura.
- [Conceptos transversales](arc42/en/08-cross-cutting-concepts.md): seguridad,
  registro y gestión de errores.
- [SECURITY.md](../SECURITY.md): cómo notificar una vulnerabilidad.
- [release/README.md](../release/README.md): las herramientas de publicación y
  los archivos de suma de comprobación.

Fuentes externas:

- [El libro de Cargo: `cargo build` y `cargo install`](https://doc.rust-lang.org/cargo/)
- [cargo-binstall: instalar binarios de Rust precompilados](https://github.com/cargo-bins/cargo-binstall)
- [GNU coreutils: `sha256sum`](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GitLab: versiones (releases)](https://docs.gitlab.com/user/project/releases/)
- [Opciones de generación de código de rustc: `relro-level` y `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [mimalloc: el asignador y su modo seguro](https://github.com/microsoft/mimalloc)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [axum: el framework HTTP del servidor](https://docs.rs/axum/latest/axum/)
- [tracing-subscriber: la sintaxis `EnvFilter` de `RUST_LOG`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [SQLite: el comando `sqlite3` y `.backup`](https://sqlite.org/cli.html)
- [SQLite: `PRAGMA integrity_check`](https://sqlite.org/pragma.html#pragma_integrity_check)
- [systemd: `systemd.service`](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html)
- [systemd: `systemd.exec`](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html)
- [systemd: `journalctl`](https://www.freedesktop.org/software/systemd/man/latest/journalctl.html)
- [nginx: el módulo proxy](https://nginx.org/en/docs/http/ngx_http_proxy_module.html)
- [nginx: `client_max_body_size`](https://nginx.org/en/docs/http/ngx_http_core_module.html#client_max_body_size)
- [nginx: `allow` y `deny`](https://nginx.org/en/docs/http/ngx_http_access_module.html)
- [curl: el manual](https://curl.se/docs/manpage.html)
- [OSV.dev: la API](https://google.github.io/osv.dev/api/)
- [NVD: la API de CVE 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NIST FIPS 180-4: la función hash SHA-256](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)
- [ASD-STE100: Simplified Technical English](https://www.asd-ste100.org/)
