#!/usr/bin/env python3
"""Draws the plan of a level from above: the ground on the left, the upper floor on the right.

    cargo run -p backup-sim --example blocks -- 1 | python3 tools/levels/plan.py plan.png

Needs PIL. Light is floor, dark is what one cannot walk through. Red: where enemies come from.
"""

import sys

from PIL import Image, ImageDraw

SCALE = 9
METRE = 2 * SCALE
FLOORS = {"the ground": (3, 7), "4 m up": (11, 15)}
COLOURS = {
    "Concrete": (92, 95, 90), "Floor": (196, 194, 182), "Rust": (160, 84, 40), "Crate": (150, 112, 60),
    "SodiumLamp": (255, 176, 60), "GreenLamp": (120, 230, 150), "DyingLamp": (190, 120, 50), "DeadLamp": (70, 70, 70),
    "Grating": (150, 164, 170), "Rail": (60, 100, 130), "Machine": (62, 118, 88), "Pipe": (128, 52, 40),
    "Tile": (170, 200, 180), "Hazard": (214, 176, 40), "WetFloor": (104, 140, 150),
}


def main(out):
    blocks, arrivals, start, size = {}, [], None, None
    for line in sys.stdin:
        name, *numbers = line.split()
        if name == "size":
            size = tuple(map(int, numbers))
        elif name == "start":
            start = tuple(map(float, numbers))
        elif name == "arrival":
            arrivals.append(tuple(map(float, numbers)))
        else:
            blocks[tuple(map(int, numbers))] = name
    wide, _, long = size
    picture = Image.new("RGB", (wide * SCALE * 2 + 60, long * SCALE + 60), (24, 26, 25))
    draw = ImageDraw.Draw(picture)
    for i, (title, (feet, head)) in enumerate(FLOORS.items()):
        left, top = 20 + i * (wide * SCALE + 20), 40
        draw.text((left, 14), f"{title}, a square is 5 m", fill=(230, 230, 220))
        for x in range(wide):
            for z in range(long):
                draw.rectangle([left + x * SCALE, top + z * SCALE, left + (x + 1) * SCALE - 1, top + (z + 1) * SCALE - 1], fill=shade(blocks, x, z, feet, head))
        for x in range(0, wide, 10):
            draw.line([left + x * SCALE, top, left + x * SCALE, top + long * SCALE], fill=(120, 124, 120))
        for z in range(0, long, 10):
            draw.line([left, top + z * SCALE, left + wide * SCALE, top + z * SCALE], fill=(120, 124, 120))
        for x, y, z in arrivals:
            if (y > 4) == (i == 1):
                dot(draw, left + x * METRE, top + z * METRE, (220, 40, 40))
        if i == 0:
            dot(draw, left + start[0] * METRE, top + start[2] * METRE, (40, 120, 240))
    picture.save(out)


def shade(blocks, x, z, feet, head):
    """What is in the way there, or else what one stands on, darker the further down it is."""
    for y in range(head - 1, feet - 1, -1):
        if (x, y, z) in blocks:
            colour = COLOURS[blocks[x, y, z]]
            return tuple(int(c * (0.55 + 0.1 * (y - feet))) for c in colour)
    for y in range(feet - 1, -1, -1):
        if (x, y, z) in blocks:
            return tuple(int(c * max(0.35, 1 - 0.14 * (feet - 1 - y))) for c in COLOURS[blocks[x, y, z]])
    return (0, 0, 0)


def dot(draw, x, y, colour):
    draw.ellipse([x - 6, y - 6, x + 6, y + 6], fill=colour, outline=(255, 255, 255))


main(sys.argv[1])
