#!/usr/bin/env python3
"""Draws the quarry on one sheet: from above, its mines below that, and two cuts through the pit.

    cargo run -p backup-sim --example blocks -- 1 quarry | python3 tools/levels/quarry.py plan.png

Needs numpy and PIL. Red: where enemies come from. Yellow: what can be searched. Blue: where one starts.
"""

import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from colours import COLOURS

SCALE = 2
DARK = (24, 26, 25)
WHITE = (235, 232, 222)
# Along which rows the cuts go, in metres.
ALONG_X, ALONG_Z = 156, 160


def read():
    tops, hollows, dots = {}, [], {"arrival": [], "container": [], "start": []}
    size = None
    for line in sys.stdin:
        name, *numbers = line.split()
        if name == "size":
            size = tuple(map(int, numbers))
        elif name == "hollow":
            hollows.append(tuple(map(int, numbers)))
        elif name in dots:
            dots[name].append(tuple(map(float, numbers)))
        elif name[0].isupper():
            x, y, z = map(int, numbers)
            tops[x, z] = (y + 1, name)
    return size, tops, hollows, dots


def main(out):
    (wide, high, long), tops, hollows, dots = read()
    up = np.zeros((long, wide), int)
    colours = np.zeros((long, wide, 3))
    for (x, z), (y, name) in tops.items():
        up[z, x] = y
        colours[z, x] = COLOURS.get(name, (90, 100, 80))
    fonts = ["/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf", "DejaVuSans.ttf"]
    font = None
    for path in fonts:
        try:
            font = font or ImageFont.truetype(path, 17)
        except OSError:
            pass
    font = font or ImageFont.load_default()
    slope = up - np.roll(np.roll(up, 1, 0), 1, 1)
    light = 0.4 + 0.75 * up / up.max() + np.clip(slope * 0.09, -0.35, 0.35)
    land = np.clip(colours * light[..., None], 0, 255)
    below = land * 0.3 + 20
    levels = {}
    for x, floor, z, top in hollows:
        levels.setdefault((x, z), []).append((floor, top))
    for (x, z), all_here in levels.items():
        floor = min(floor for floor, _ in all_here)
        part = min(1, max(0, (floor - 8) / 80))
        below[z, x] = (70 + 185 * part, 130 + 70 * part, 235 - 170 * part)
    edge, gap, cuts = 30, 30, 250
    sheet = Image.new("RGB", (wide * SCALE * 2 + edge * 2 + gap, long * SCALE + edge * 2 + cuts * 2 + 60), DARK)
    draw = ImageDraw.Draw(sheet)
    text = lambda at, says, fill=WHITE: draw.text(at, says, fill=fill, font=font)
    metre = 2 * SCALE
    for i, (picture, title) in enumerate([
        (land, f"From above: {wide // 2} x {long // 2} m from edge to edge, {wide // 2 - 15} x {long // 2 - 15} m inside the fence"),
        (below, "The mines below it: blue is low, yellow is high"),
    ]):
        left, top = edge + i * (wide * SCALE + gap), edge
        picture = Image.fromarray(picture.astype("uint8")).resize((wide * SCALE, long * SCALE), 0)
        sheet.paste(picture, (left, top))
        text((left, 5), title)
        for n in range(0, wide // 2, 50):
            draw.line([left + n * metre, top, left + n * metre, top + 8], fill=WHITE)
            draw.line([left, top + n * metre, left + 8, top + n * metre], fill=WHITE)
            text((left + n * metre + 3, top + 6), str(n))
        draw.line([left, top + ALONG_X * metre, left + 20, top + ALONG_X * metre], fill=(255, 120, 90), width=3)
        draw.line([left + ALONG_Z * metre, top + long * SCALE - 20, left + ALONG_Z * metre, top + long * SCALE], fill=(255, 120, 90), width=3)
        for name, colour, large in [("arrival", (220, 40, 40), 3), ("container", (240, 200, 40), 4), ("start", (40, 120, 240), 7)]:
            for x, y, z in dots[name]:
                is_below = y * 2 < up[min(int(z * 2), long - 1), min(int(x * 2), wide - 1)] - 4
                if is_below == bool(i) or name == "start":
                    x, z = left + x * metre, top + z * metre
                    draw.ellipse([x - large, z - large, x + large, z + large], fill=colour, outline=WHITE)
    # The cuts, twice as large as the plans.
    big = 2 * SCALE
    top = edge + long * SCALE + 40
    for i, (title, row, holes) in enumerate([
        (f"Cut from west to east at z = {ALONG_X} m", up[ALONG_X * 2], {x: h for (x, z), h in levels.items() if z == ALONG_X * 2}),
        (f"Cut from north to south at x = {ALONG_Z} m", up[:, ALONG_Z * 2], {z: h for (x, z), h in levels.items() if x == ALONG_Z * 2}),
    ]):
        foot = top + i * (cuts + 20) + cuts - 20
        for n, y in enumerate(row):
            x = edge + n * big
            draw.rectangle([x, foot - y * big // 2, x + big - 1, foot], fill=(150, 143, 130))
            for floor, ceiling in holes.get(n, []):
                draw.rectangle([x, foot - ceiling * big // 2, x + big - 1, foot - floor * big // 2], fill=(40, 60, 90))
        text((edge, foot + 2), title + f": {(row.max() - row.min()) // 2} m from the highest to the lowest here, twice as large as above")
        for y in range(0, high // 2, 10):
            draw.line([edge - 8, foot - y * big, edge, foot - y * big], fill=WHITE)
            text((2, foot - y * big - 9), str(y))
    sheet.save(out)
    print(sheet.size, "deep", (up[40:-40, 40:-40].max() - up[40:-40, 40:-40].min()) / 2)


main(*sys.argv[1:])
