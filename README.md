# scouting-2027

App de scouting y estrategia de **HighAltitude (FTC 26333)** para la temporada BIOBUZZ 2026-27.
Primer uso: Regional Toluca (MXTOQ), 18 y 19 de diciembre de 2026.

App web instalable (PWA) para iPad en horizontal. Funciona sin red después de la primera visita.
No tiene backend: los datos viven en cada iPad y pasan de uno a otro por QR o por archivo.

**App:** https://highaltitude9280.github.io/scouting-2027/

## Qué hace

| Pestaña | Para qué |
|---|---|
| Match | Captura de un robot en un match: casilla de inicio, LEAVE, tiros (POLLEN / NECTAR / falló), TIPs, FLOWER, PARK, estado, faltas, piloto. Dice qué falta y guarda a cada toque |
| Pit | Una ficha por equipo, con fotos |
| Pasar datos | Exportar archivo (.json) o CSV, mostrar QR, escanear QR, importar archivo o el CSV de la hoja de papel |
| Análisis | Los equipos del evento con su OPR de FTCScout y lo que scouteamos; tarjeta del siguiente match de 26333 |
| Ajustes | Scout, equipo, evento; actualizar desde FTCScout |

Los puntos por robot salen del manual TU13, tabla 10-2. Una pelota en la CELL cuenta 20/8 = 2.5 por robot.

## Cómo se usa en el evento

1. Abre la liga en Safari, con red, y agrégala a la pantalla de inicio. Desde ahí abre sin red.
2. En **Ajustes** pon tu nombre y el evento (`MXTOQ`). Toca *Actualizar desde FTCScout* cuando haya red.
3. Captura en **Match**. Al terminar, en **Pasar datos** exporta el archivo o muestra el QR al iPad del analista.
4. El analista importa. Importar dos veces el mismo registro no lo duplica: gana la versión más nueva.

Si la app falla, la hoja de papel de respaldo usa los mismos campos y su CSV entra en **Pasar datos**.

## Desarrollo

Requiere Node 22.

```bash
npm ci
npm run dev           # servidor local
npm test              # pruebas unitarias (Vitest)
npm run e2e           # pruebas en el navegador (Playwright, iPad horizontal)
npm run progress      # corre progress.json: qué historias pasan de verdad
```

`OFFLINE_ONLY=1 npm run e2e` salta la prueba que llama a FTCScout en vivo.

Cada push a `main` corre las pruebas y publica en GitHub Pages (`.github/workflows/pages.yml`).
En el repo, Pages tiene que estar en *Settings → Pages → Source: GitHub Actions*.

### Datos

- `src/domain/esquema.json`: los campos de captura. Es copia del esquema único de la plantilla de papel; si cambia, cambian los dos.
- `public/snapshot/MXTOQ.json`: copia de FTCScout del 16-dic para abrir sin red la primera vez.
- FTCScout se lee directo desde el navegador (API REST v1, con CORS).

### Avisos conocidos

`npm audit` reporta 4 avisos moderados de `glob` / `minimatch` que llegan por `workbox-build`.
Solo se usan al compilar, no van en la app publicada.

## Licencia

Código de HighAltitude 9280 / 26333.
