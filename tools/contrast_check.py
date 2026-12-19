"""WCAG contrast of every v3 text colour pair. Writes docs/capturas/contraste-v3.md; exits 1 below 4.5:1.
Run: python3 tools/contrast_check.py"""
import sys

def lum(h):
    c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    c = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]

def cr(a, b):
    a, b = lum(a), lum(b)
    return (max(a, b) + 0.05) / (min(a, b) + 0.05)

def mix(fg, a, bg):
    f = [int(fg[i:i + 2], 16) for i in (1, 3, 5)]
    g = [int(bg[i:i + 2], 16) for i in (1, 3, 5)]
    return '#' + ''.join(f'{round(a * x + (1 - a) * y):02X}' for x, y in zip(f, g))

SURF = {'s0 #000000': '#000000', 's1 #0D0D0F': '#0D0D0F', 's2 #161519': '#161519', 's3 #1F1E23': '#1F1E23', 's4 #333138': '#333138'}
TEXT = [('texto #F9FEFC', '#F9FEFC'), ('texto-2 #B4B5B8', '#B4B5B8'), ('texto-3 #9C9DA0 (etiquetas)', '#9C9DA0'),
        ('verde #22BF90', '#22BF90'), ('ámbar #F0B429', '#F0B429'), ('rojo texto #FF7A7E', '#FF7A7E'),
        ('azul texto #74AAFF', '#74AAFF'), ('error #FF6B70', '#FF6B70')]
PAIRS = [
    ('#000 sobre verde #22BF90 (botón primario)', '#000000', '#22BF90'),
    ('#000 sobre teal #009280 (opción elegida)', '#000000', '#009280'),
    ('#000 sobre ámbar #F0B429 (punto de pendientes)', '#000000', '#F0B429'),
    ('#000 sobre rojo #E5484D (cuadro ARRIBA rojo)', '#000000', '#E5484D'),
    ('#000 sobre azul #3E8BFF (cuadro ARRIBA azul)', '#000000', '#3E8BFF'),
    ('#FFD9DA sobre #2A1214 (botón Falló)', '#FFD9DA', '#2A1214'),
    ('#D6FFF1 sobre #0A2E23 (botón POLLEN)', '#D6FFF1', '#0A2E23'),
    ('#CFFFF8 sobre #002924 (botón NECTAR)', '#CFFFF8', '#002924'),
    ('verde sobre verde 12 % en s0 (chip ok)', '#22BF90', mix('#22BF90', 0.12, '#000000')),
    ('ámbar sobre ámbar 12 % en s2 (chip «Falta»)', '#F0B429', mix('#F0B429', 0.12, '#161519')),
    ('rojo texto sobre rojo 14 % en s1 (marcador rojo)', '#FF7A7E', mix('#E5484D', 0.14, '#0D0D0F')),
    ('azul texto sobre azul 14 % en s1 (marcador azul)', '#74AAFF', mix('#3E8BFF', 0.14, '#0D0D0F')),
    ('#FFD66B sobre s2 (tier S, TOP)', '#FFD66B', '#161519'),
    ('#C9A7FF sobre s2 (tier A)', '#C9A7FF', '#161519'),
]

out = ['# Contraste del texto · v3 (WCAG 2.x, calculado)', '',
       'Generado por `tools/contrast_check.py` con la luminancia relativa de WCAG. Meta: ≥ 4.5:1 en todo texto.', '',
       '| Texto \\ fondo | ' + ' | '.join(SURF) + ' |', '|---|' + '---|' * len(SURF)]
worst = 99.0
for name, t in TEXT:
    r = [cr(t, b) for b in SURF.values()]
    worst = min(worst, *r)
    out.append(f'| {name} | ' + ' | '.join(f'{x:.1f}' for x in r) + ' |')
out += ['', '**Rellenos con texto encima**', '', '| Par | Contraste |', '|---|---|']
for name, a, b in PAIRS:
    r = cr(a, b)
    worst = min(worst, r)
    out.append(f'| {name} | {r:.1f} |')
out += ['', f'**Mínimo de todas las parejas: {worst:.2f}:1** ' + ('(pasa ≥ 4.5)' if worst >= 4.5 else '(NO PASA)'), '',
        'El gris HAR `#757679` ya no se usa en texto (4.6:1 solo sobre negro). El texto deshabilitado (`opacity .38`) no es contenido; WCAG lo exenta.']
open('docs/capturas/contraste-v3.md', 'w').write('\n'.join(out) + '\n')
print('\n'.join(out[-3:]))
sys.exit(0 if worst >= 4.5 else 1)
