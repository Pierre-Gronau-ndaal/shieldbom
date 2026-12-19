# Visión general

## Qué hace este proyecto

bomscan es un escáner de vulnerabilidades de SBOM para la línea de comandos,
pensado para software embebido e IoT. Lee un archivo SPDX 2.3 o CycloneDX 1.4 a
1.7, consulta cada componente en OSV.dev y en la NVD, marca los hallazgos que
figuran en el catálogo CISA Known Exploited Vulnerabilities, comprueba las
licencias y genera un informe en tabla, JSON, SARIF, HTML o EU CRA. El código de
salida está pensado para los pipelines de CI. bomscan es un fork de ShieldBOM
(véanse las descripciones de los paquetes en `crates/*/Cargo.toml`).

La regla central del diseño: un resultado que no pudo comprobarse por completo
nunca se muestra como limpio (véase
[scan-completeness](concepts/scan-completeness.md)).

## La arquitectura de un vistazo

Un análisis, por orden (`commands::scan` en `crates/bomscan-cli/src/main.rs`):

1. [parser](entities/parser.md) convierte el archivo en una lista de valores
   `Component` ([data-model](entities/data-model.md)).
2. [vuln-router](entities/vuln-router.md) envía cada componente al
   [osv-client](entities/osv-client.md), al [nvd-client](entities/nvd-client.md)
   o a ambos, combina los hallazgos y añade el estado KEV. Con `--offline`
   responde en su lugar la [local-database](entities/local-database.md) (véase
   [offline-mode](concepts/offline-mode.md)).
3. La comprobación de licencias se ejecuta sobre los mismos componentes.
4. [report](entities/report.md) genera el `AnalysisReport`; el código de salida
   procede de `AnalysisReport::exit_code`.

Piezas transversales:

- [http-tls](entities/http-tls.md): todos los clientes salientes usan rustls con
  *ring* y las raíces de Mozilla incluidas.
- [capfs](entities/capfs.md): toda escritura de archivos pasa por una capacidad
  de directorio de `cap_std`.
- [version](entities/version.md): análisis de versiones y comprobación de rangos
  para la correspondencia.
- [self-update](entities/self-update.md): `--check-update` y `--self-update`
  contra el servidor de versiones de GitLab.
- [server](entities/server.md): una API opcional que almacena los resultados de
  análisis subidos (`scan --sync`).

Los tres crates: `bomscan-core` (biblioteca), `bomscan-cli` (paquete `bomscan`,
binario y biblioteca `bomscan_cli`) y `bomscan-server` (no publicado). Véase
[codemap](codemap.md).

## Por dónde empezar

- Para usar bomscan: [LEEME.md](../../../LEEME.md),
  [INICIO-RAPIDO.md](../../../INICIO-RAPIDO.md) y la
  [Guía del usuario](../../User_Guide.es.md).
- Para ejecutarlo en producción o en un entorno aislado: la
  [Guía del administrador](../../Administrator_Guide.es.md).
- Para modificar el código: la
  [Guía del desarrollador](../../Developer_Guide.es.md),
  [CONTRIBUTING.md](../../../CONTRIBUTING.md), y después [codemap](codemap.md) y
  [testing-strategy](concepts/testing-strategy.md).
- Para las decisiones de arquitectura:
  [arc42](../../arc42/en/01-introduction-and-goals.md) y el
  [modelo de amenazas](../../threat-model/stride.md).
- Para opciones y formatos: [REFERENCE.md](../../../REFERENCE.md); para
  problemas: la
  [Guía de resolución de problemas](../../Troubleshooting_Guide.es.md).
