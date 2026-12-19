---
title: Cliente de NVD
type: entity
paths:
  - crates/bomscan-core/src/vuln/nvd.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, nvd, cpe, rate-limit]
---

Consulta la API CVE 2.0 de NVD
(`https://services.nvd.nist.gov/rest/json/cves/2.0`) para los componentes que
OSV no puede responder, y para todos los componentes con `--nvd`.

## Dónde

`crates/bomscan-core/src/vuln/nvd.rs`.

## Qué hace

- `query_batch(components)` lee la clave de API de `BOMSCAN_NVD_API_KEY` y la
  envía como cabecera `apiKey`. Una clave vacía o no válida produce una
  advertencia y la petición se envía sin clave.
- Límite de frecuencia: 6500 ms entre peticiones sin clave, 650 ms con clave
  (`DELAY_WITHOUT_KEY`, `DELAY_WITH_KEY`).
- Tiempos de espera: 10 segundos para conectar, 60 segundos por petición.
- La consulta usa `cpeName` cuando el componente tiene un CPE y, si no,
  `keywordSearch` con el nombre del componente. Ambos van como parámetros de
  consulta, de modo que nombres como `libstdc++` se codifican con porcentajes.
- Un componente sin versión es una laguna y no se consulta.
- Hasta `MAX_PAGES` (5) páginas de resultados por componente; más es una laguna
  por truncamiento. Una respuesta 200 sin `totalResults` es un error, no «0
  resultados».
- Hasta `MAX_ATTEMPTS` (3) por página para errores reintentables: HTTP 429, HTTP
  5xx y errores de transporte distintos de los de decodificación. Los textos de
  laguna de HTTP 429 y 403 nombran `BOMSCAN_NVD_API_KEY`.
- Los CVE con `vulnStatus` "Rejected" se descartan (`is_rejected`).
- `affects_component` comprueba las configuraciones CPE contra la versión del
  componente con [version](version.md) y devuelve `Confirmed`, `Unconfirmed` o
  `NotAffected`. Los hallazgos `Unconfirmed` se conservan con
  `unconfirmed = true`: sin datos de configuración (habitual en "Awaiting
  Analysis") o con un límite de versión que no puede analizarse.
- Los textos de laguna omiten la URL de la petición (`describe_error`), para que
  las cadenas del SBOM no se repitan en los informes.

## Cómo ampliarlo

- `query_batch_at(url, headers, delay, components)` es el punto de inserción
  para pruebas: las pruebas pasan un servidor local y un retardo cero.
- La coincidencia de productos (`cpe_matches_component`, `best_product_match`)
  usa `fuzzy_vendor_match` y `NVD_NAME_SUFFIXES` de
  `crates/bomscan-core/src/version.rs`.

## Relacionado

- [vuln-router](vuln-router.md)
- [version](version.md)
- [scan-completeness](../concepts/scan-completeness.md)
