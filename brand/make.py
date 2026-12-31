#!/usr/bin/env python3
"""Draws the Selects mark: a contact sheet with one frame circled in grease pencil.
Writes SVG sources; brand/render.mjs turns them into icons."""
import math, pathlib
OUT = pathlib.Path(__file__).parent
MARK, GRAPHITE = "#F2512E", ("#3A3D44", "#212327")

def ring(cx, cy, rx, ry, w, n=2.7, start=-118, sweep=398, drift=.11, taper=.55):
    """A closed outline of a hand-drawn loop: squarish ellipse, drifting outwards, thicker mid-stroke."""
    outer, inner, steps = [], [], 160
    for i in range(steps + 1):
        t = i / steps
        a = math.radians(start + sweep * t)
        k = 1 + drift * (t - .5) + .012 * math.sin(a * 2 + .8)
        c, s = math.cos(a), math.sin(a)
        r = (abs(c) ** n + abs(s) ** n) ** (-1 / n)
        x, y = cx + rx * k * r * c, cy + ry * k * r * s
        half = w / 2 * (taper + (1 - taper) * math.sin(math.pi * min(1, max(0, t * 1.02))) ** .55)
        nx, ny = c / rx, s / ry
        m = math.hypot(nx, ny); nx, ny = nx / m, ny / m
        outer.append((x + nx * half, y + ny * half)); inner.append((x - nx * half, y - ny * half))
    def smooth(p): return " ".join(f"L{x:.1f} {y:.1f}" for x, y in p)
    r0 = w / 2 * taper
    return f"M{outer[0][0]:.1f} {outer[0][1]:.1f} {smooth(outer[1:])} A{r0:.1f} {r0:.1f} 0 0 1 {inner[-1][0]:.1f} {inner[-1][1]:.1f} {smooth(inner[-2::-1])} A{r0:.1f} {r0:.1f} 0 0 1 {outer[0][0]:.1f} {outer[0][1]:.1f}Z"

def squircle(x, y, s, n=5):
    p = []
    for i in range(200):
        a = 2 * math.pi * i / 200; c, d = math.cos(a), math.sin(a)
        p.append((x + s/2 + s/2 * math.copysign(abs(c) ** (2/n), c), y + s/2 + s/2 * math.copysign(abs(d) ** (2/n), d)))
    return "M" + "L".join(f"{a:.1f} {b:.1f}" for a, b in p) + "Z"

def frames(dim, lit, radius=26):
    # Three dim frames and the chosen one, sized like landscape screenshots.
    o = ""
    for x, y in [(196, 300), (196, 550), (500, 550)]:
        o += f'<rect x="{x}" y="{y}" width="250" height="180" rx="{radius}" fill="{dim}"/>'
    return o + f'<rect x="500" y="300" width="250" height="180" rx="{radius}" fill="{lit}"/>'

LOOP = ring(628, 384, 202, 172, 46, start=-128, sweep=424, drift=.2, taper=.5)
icon = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{GRAPHITE[0]}"/><stop offset="1" stop-color="{GRAPHITE[1]}"/></linearGradient>
<clipPath id="c"><path d="{squircle(100,100,824)}"/></clipPath>
<filter id="s" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="12" stdDeviation="14" flood-opacity=".32"/></filter></defs>
<path d="{squircle(100,100,824)}" fill="url(#g)" filter="url(#s)"/>
<g clip-path="url(#c)">{frames("#5D616B", "#FBFAF7")}<path d="{LOOP}" fill="{MARK}"/></g>
<path d="{squircle(102,102,820)}" fill="none" stroke="#fff" stroke-opacity=".1" stroke-width="4"/>
</svg>'''
(OUT / "icon.svg").write_text(icon)

# At 16 and 32 pixels the dim frames only add noise: one frame, one loop.
small = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
<path d="{squircle(40,40,944)}" fill="#2B2D33"/>
<rect x="312" y="352" width="400" height="320" rx="44" fill="#FBFAF7"/>
<path d="{ring(512,512,352,308,100, sweep=414, drift=.14)}" fill="{MARK}"/></svg>'''
(OUT / "icon-small.svg").write_text(small)

# Menu bar: one colour, drawn by the system.
tray = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
<rect x="318" y="372" width="388" height="280" rx="50" fill="#000"/>
<path d="{ring(512,512,436,374,92)}" fill="#000"/></svg>'''
(OUT / "tray.svg").write_text(tray)

mark = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><rect x="318" y="372" width="388" height="280" rx="44" fill="currentColor"/><path d="{ring(512,512,436,374,84)}" fill="{MARK}"/></svg>'''
(OUT / "mark.svg").write_text(mark)
print(ring(50, 50, 47, 45, 4.2, n=3.2, drift=.05))
