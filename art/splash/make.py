"""Draws the sad bun of the splash screen large and with smooth edges. It is traced by hand over
`sad_bun.gif` beside this file, which Qinbeans made for their website: one unit here is one pixel
there.

    python art/splash/make.py [OUT]     needs cairosvg: uv run --with cairosvg"""

import sys
from pathlib import Path

import cairosvg

HERE = Path(__file__).parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE.parents[1] / "packs/core/splash"
# As high as they are on the screen, so that none is ever stretched. The game takes the one that
# suits the window; the same are in src/splash/mod.rs.
SIZES = (320, 480, 640, 960)
BLUE, RED = "#73ceff", "#ff0000"

BODY = [(41, 12), (47.3, 15), (53, 19.5), (57.4, 25.3), (59.7, 31.5), (59.6, 37), (57.8, 41.8),
        (54.6, 45), (46, 46.9), (34.3, 47.7), (23, 46.9), (13.6, 45), (10, 41), (8.3, 36),
        (8.6, 30.8), (10.8, 25), (15.2, 19.5), (22, 15), (28.2, 12)]
CROWN = [(30, 6.9), (31.9, 10.2), (34.5, 6.9), (36.2, 10.2), (38.6, 7.5)]
# From where to where, and the point that they bend towards.
FOLDS = [((29.5, 15.4), (27.6, 19.8), (22.7, 21.5)), ((34.4, 16), (34.9, 22), (29.2, 25)),
         ((37.6, 15.1), (41, 17), (41.5, 23.2)), ((43.2, 15.4), (47, 16.4), (48.4, 20.4))]
# The middle of each eye, and that of what falls from it.
EYES = [(23, 22.2), (43, 43.8)]


def curve(points):
    """Smoothly through all of them."""
    path = f"M{points[0][0]} {points[0][1]}"
    for i in range(len(points) - 1):
        a, b, c, d = (points[min(max(j, 0), len(points) - 1)] for j in range(i - 1, i + 3))
        one = [b[k] + (c[k] - a[k]) / 6 for k in (0, 1)]
        two = [c[k] - (d[k] - b[k]) / 6 for k in (0, 1)]
        path += "C" + " ".join(f"{x:.2f}" for x in (*one, *two, *c))
    return path


def tear(x):
    """A pool under the eye, and what runs down from it."""
    return (f"M{x - 4.6} 35.6 L{x + 4.6} 35.6 Q{x + 4.6} 39.6 {x + 1.1} 40 L{x + 1.1} 46.3 "
            f"L{x - 1.1} 46.3 L{x - 1.1} 40 Q{x - 4.6} 39.6 {x - 4.6} 35.6Z")


def bun(blinks):
    line = 'fill="none" stroke="#000" stroke-linecap="round" stroke-linejoin="round"'
    crown = "".join(f"L{x} {y}" for x, y in CROWN)
    parts = [f'<path d="{curve(BODY)}{crown}Z" fill="#fff" stroke="#000" stroke-width="1.4" stroke-linejoin="round"/>']
    for (ax, ay), (bx, by), (cx, cy) in FOLDS:
        parts.append(f'<path d="M{ax} {ay}Q{bx} {by} {cx} {cy}" {line} stroke-width="1.1"/>')
    for x, falls in EYES:
        parts.append(f'<path d="{tear(falls)}" fill="{BLUE}"/>')
        if blinks:
            lid = [(x - 4.5, 35.4), (x, 36.5), (x + 4.5, 35.4)]
            parts.append(f'<path d="{curve(lid)}" {line} stroke-width="1.1"/>')
        else:
            # Round, but for where it swims in tears.
            parts.append(f'<path d="M{x - 3.6} 36.9A5.5 5.5 0 1 1 {x + 3.6} 36.9Q{x} 37.7 {x - 3.6} 36.9Z"/>')
            parts.append(f'<path d="M{x} 32.5h3M{x + 1.5} 31v3" stroke="#fff" stroke-width="1" stroke-linecap="round"/>')
    parts.append(f'<path d="{curve([(28.9, 43.2), (33, 41.7), (37.1, 43.2)])}" fill="none" stroke="{RED}" '
                 'stroke-width="1.7" stroke-linecap="round"/>')
    # Cut close, so that it is in the middle of its picture.
    return f'<svg x="{56 * blinks}" width="56" height="56" viewBox="6 -0.6 56 56">{"".join(parts)}</svg>'


OUT.mkdir(parents=True, exist_ok=True)
both = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 112 56">{bun(False)}{bun(True)}</svg>').encode()
for size in SIZES:
    # With its eyes open, and closed beside that.
    to = str(OUT / f"sad_bun_{size}.png")
    cairosvg.svg2png(both, write_to=to, output_width=2 * size, output_height=size)
