# Contraste del texto · v3 (WCAG 2.x, calculado)

Generado por `tools/contrast_check.py` con la luminancia relativa de WCAG. Meta: ≥ 4.5:1 en todo texto.

| Texto \ fondo | s0 #000000 | s1 #0D0D0F | s2 #161519 | s3 #1F1E23 | s4 #333138 |
|---|---|---|---|---|---|
| texto #F9FEFC | 20.6 | 19.1 | 17.8 | 16.3 | 12.6 |
| texto-2 #B4B5B8 | 10.2 | 9.5 | 8.9 | 8.1 | 6.3 |
| texto-3 #9C9DA0 (etiquetas) | 7.7 | 7.2 | 6.7 | 6.1 | 4.7 |
| verde #22BF90 | 8.9 | 8.3 | 7.7 | 7.0 | 5.5 |
| ámbar #F0B429 | 11.3 | 10.4 | 9.8 | 8.9 | 6.9 |
| rojo texto #FF7A7E | 8.3 | 7.7 | 7.2 | 6.6 | 5.1 |
| azul texto #74AAFF | 8.9 | 8.3 | 7.7 | 7.0 | 5.5 |
| error #FF6B70 | 7.6 | 7.0 | 6.6 | 6.0 | 4.6 |

**Rellenos con texto encima**

| Par | Contraste |
|---|---|
| #000 sobre verde #22BF90 (botón primario) | 8.9 |
| #000 sobre teal #009280 (opción elegida) | 5.4 |
| #000 sobre ámbar #F0B429 (punto de pendientes) | 11.3 |
| #000 sobre rojo #E5484D (cuadro ARRIBA rojo) | 5.4 |
| #000 sobre azul #3E8BFF (cuadro ARRIBA azul) | 6.3 |
| #FFD9DA sobre #2A1214 (botón Falló) | 13.5 |
| #D6FFF1 sobre #0A2E23 (botón POLLEN) | 13.6 |
| #CFFFF8 sobre #002924 (botón NECTAR) | 14.4 |
| verde sobre verde 12 % en s0 (chip ok) | 7.9 |
| ámbar sobre ámbar 12 % en s2 (chip «Falta») | 7.8 |
| rojo texto sobre rojo 14 % en s1 (marcador rojo) | 6.8 |
| azul texto sobre azul 14 % en s1 (marcador azul) | 7.0 |
| #FFD66B sobre s2 (tier S, TOP) | 13.1 |
| #C9A7FF sobre s2 (tier A) | 9.0 |

**Mínimo de todas las parejas: 4.64:1** (pasa ≥ 4.5)

El gris HAR `#757679` ya no se usa en texto (4.6:1 solo sobre negro). El texto deshabilitado (`opacity .38`) no es contenido; WCAG lo exenta.
