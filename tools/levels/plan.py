#!/usr/bin/env python3
"""Draws the plans of the floors of a level from above, one below the other.

    cargo run -p backup-sim --example blocks -- 1 | python3 tools/levels/plan.py plan.png
    cargo run -p backup-sim --example blocks -- 1 dam | python3 tools/levels/plan.py plan.png dam
    cargo run -p backup-sim --example blocks -- 1 moor | python3 tools/levels/plan.py plan.png moor
    cargo run -p backup-sim --example blocks -- 1 carpathia | python3 tools/levels/plan.py plan.png carpathia

Needs PIL. Light is floor, dark is what one cannot walk through. Red: where enemies come from. Green
dots: corners that one reaches on foot. The moor and the mountain are drawn as one picture each from above, reddish where
nobody gets to, with yellow dots for what can be searched.
"""

import sys

from PIL import Image, ImageDraw

SCALE = 9
METRE = 2 * SCALE
# The heights in blocks of the feet and of the head on each floor.
FLOORS = {
    "factory": {"the ground": (3, 7), "4 m up": (11, 15)},
    "dam": {
        "the road": (48, 52), "the upper galleries": (38, 42), "the lower gallery": (28, 32),
        "the catwalks": (17, 21), "the hall": (7, 11),
    },
}
COLOURS = {
    "Concrete": (92, 95, 90), "Floor": (196, 194, 182), "Rust": (160, 84, 40), "Crate": (150, 112, 60),
    "SodiumLamp": (255, 176, 60), "GreenLamp": (120, 230, 150), "DyingLamp": (190, 120, 50), "DeadLamp": (70, 70, 70),
    "Grating": (150, 164, 170), "Rail": (60, 100, 130), "Machine": (62, 118, 88), "Pipe": (128, 52, 40),
    "Tile": (170, 200, 180), "Hazard": (214, 176, 40), "WetFloor": (104, 140, 150),
    "Asphalt": (120, 120, 124), "RoadLine": (225, 215, 150), "Sand": (206, 188, 140), "Gravel": (150, 145, 135),
    "Earth": (120, 95, 70), "Grass": (100, 130, 80), "Rock": (110, 108, 104), "Water": (80, 130, 160),
    "Lake": (40, 70, 110), "Planks": (150, 110, 70), "Pine": (40, 90, 50), "Bark": (90, 60, 40),
    "Brick": (150, 84, 66), "Plaster": (196, 190, 172), "PoliceSign": (60, 90, 170), "GrocerySign": (60, 150, 80),
    "Roof": (120, 80, 64),
}


def main(out, level="factory"):
    blocks, arrivals, reached, cars, containers, start, size = {}, [], [], [], [], None, None
    lists = {"arrival": arrivals, "reached": reached, "car": cars, "container": containers}
    for line in sys.stdin:
        name, *numbers = line.split()
        if name == "size":
            size = tuple(map(int, numbers))
        elif name == "start":
            start = tuple(map(float, numbers))
        elif name in lists:
            lists[name].append(tuple(map(float, numbers)))
        elif name != "Brink":
            blocks[tuple(map(int, numbers))] = name
    if level not in FLOORS:
        return land(out, blocks, arrivals, reached, cars, containers, start, size)
    wide, _, long = size
    floors = FLOORS[level]
    picture = Image.new("RGB", (wide * SCALE + 40, (long * SCALE + 50) * len(floors)), (24, 26, 25))
    draw = ImageDraw.Draw(picture)
    for i, (title, (feet, head)) in enumerate(floors.items()):
        left, top = 20, 40 + i * (long * SCALE + 50)
        # What belongs to this floor, from the steps below it to those above.
        def is_here(y):
            return feet - 5 <= y * 2 < feet + 4

        draw.text((left, top - 26), f"{title}, a square is 5 m", fill=(230, 230, 220))
        for x in range(wide):
            for z in range(long):
                draw.rectangle([left + x * SCALE, top + z * SCALE, left + (x + 1) * SCALE - 1, top + (z + 1) * SCALE - 1], fill=shade(blocks, x, z, feet, head))
        for x in range(0, wide, 10):
            draw.line([left + x * SCALE, top, left + x * SCALE, top + long * SCALE], fill=(120, 124, 120))
        for z in range(0, long, 10):
            draw.line([left, top + z * SCALE, left + wide * SCALE, top + z * SCALE], fill=(120, 124, 120))
        for y, *corners in filter(lambda car: is_here(car[0]), cars):
            corners = [(left + x * METRE, top + z * METRE) for x, z in zip(corners[::2], corners[1::2])]
            draw.polygon(corners, fill=(120, 60, 50), outline=(255, 220, 200))
        for x, y, z in filter(lambda at: is_here(at[1]), reached):
            x, z = left + x * METRE, top + z * METRE
            draw.rectangle([x - 1, z - 1, x + 1, z + 1], fill=(40, 170, 60))
        for x, y, z in filter(lambda at: is_here(at[1]), arrivals):
            dot(draw, left + x * METRE, top + z * METRE, (220, 40, 40))
        if is_here(start[1]):
            dot(draw, left + start[0] * METRE, top + start[2] * METRE, (40, 120, 240))
    picture.save(out)


def land(out, blocks, arrivals, reached, cars, containers, start, size):
    """All of a level outdoors from above, lit from the north-west: brighter is higher."""
    wide, high, long = size
    scale = 3
    top = {}
    for (x, y, z), block in blocks.items():
        if block != "Brink" and y > top.get((x, z), (-1,))[0]:
            top[x, z] = (y, block)
    picture = Image.new("RGB", (wide * scale, long * scale))
    draw = ImageDraw.Draw(picture)
    walked = {(int(x * 2), int(z * 2)) for x, _, z in reached}
    for (x, z), (y, block) in top.items():
        slope = y - top.get((x - 1, z - 1), (y, None))[0]
        light = 0.45 + y * 1.83 / high + max(-0.35, min(0.35, slope * 0.13))
        colour = [int(min(255, c * light)) for c in shown(block)]
        if (x, z) not in walked:
            colour = [int(colour[0] * 0.8 + 40), int(colour[1] * 0.75), int(colour[2] * 0.75)]
        draw.rectangle([x * scale, z * scale, (x + 1) * scale - 1, (z + 1) * scale - 1], fill=tuple(colour))
    metre = 2 * scale
    for y, *corners in cars:
        draw.polygon([(x * metre, z * metre) for x, z in zip(corners[::2], corners[1::2])], fill=(200, 200, 255))
    for x, _, z in arrivals:
        dot(draw, x * metre, z * metre, (220, 40, 40))
    for x, _, z in containers:
        dot(draw, x * metre, z * metre, (240, 200, 40))
    dot(draw, start[0] * metre, start[2] * metre, (40, 120, 240))
    for n in range(0, wide // 2, 20):
        draw.text((n * metre, 2), str(n), fill=(255, 255, 255))
    for n in range(0, long // 2, 20):
        draw.text((2, n * metre), str(n), fill=(255, 255, 255))
    picture.save(out)


def shade(blocks, x, z, feet, head):
    """What is in the way there, or else what one stands on, darker the further down it is."""
    for y in range(head - 1, feet - 1, -1):
        if (x, y, z) in blocks:
            colour = shown(blocks[x, y, z])
            return tuple(int(c * (0.55 + 0.1 * (y - feet))) for c in colour)
    for y in range(feet - 1, -1, -1):
        if (x, y, z) in blocks:
            return tuple(int(c * max(0.35, 1 - 0.14 * (feet - 1 - y))) for c in shown(blocks[x, y, z]))
    return (0, 0, 0)


def shown(block):
    return COLOURS.get(block, (90, 100, 80))


def dot(draw, x, y, colour):
    draw.ellipse([x - 6, y - 6, x + 6, y + 6], fill=colour, outline=(255, 255, 255))


main(*sys.argv[1:])
