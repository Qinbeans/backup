#!/usr/bin/env python3
"""Draws the ground where it is hot and hardly ever rains, for the Quarry: the same pictures as those of
outdoors.py and town.py in the colours of dust, limestone and dead grass.

    python3 tools/textures/dry.py
"""

import random

import outdoors
import town
from generate import OUT, png

# What each is drawn like, and which colours take the place of which.
DRY = {
    "dry_earth": (outdoors.earth, {"EARTH": [(92, 56, 36), (116, 72, 46), (138, 88, 57), (158, 105, 69), (178, 125, 84)]}),
    "dry_grass": (outdoors.grass, {
        "EARTH": [(112, 74, 48), (132, 90, 58), (150, 105, 68), (166, 120, 80), (182, 137, 94)],
        "GRASS": [(110, 88, 48), (134, 110, 60), (156, 131, 74), (178, 152, 90), (202, 178, 112)],
    }),
    "dry_gravel": (outdoors.gravel, {"GRAVEL": [(118, 94, 68), (146, 119, 88), (166, 138, 104), (184, 157, 121), (204, 180, 144)]}),
    "dry_rock": (outdoors.rock, {
        "ROCK": [(120, 90, 62), (150, 117, 82), (176, 142, 102), (197, 164, 122), (216, 187, 146)],
        "MOSS": [(140, 88, 56), (164, 108, 70), (184, 128, 86)],
    }),
    "dry_sand": (outdoors.sand, {"SAND": [(148, 116, 80), (168, 135, 95), (186, 153, 111), (202, 171, 128), (220, 192, 150)]}),
    "dry_plaster": (town.plaster, {"LIME": [(128, 98, 68), (158, 126, 90), (184, 152, 112), (204, 173, 132), (222, 194, 154)]}),
    "dry_needles": (outdoors.needles, {"NEEDLES": [(104, 92, 48), (132, 118, 62), (158, 142, 80), (182, 164, 100), (206, 188, 124)]}),
}


def main():
    for name, (draw, colours) in DRY.items():
        ramps = draw.__globals__
        before = {ramp: ramps[ramp] for ramp in colours}
        ramps.update(colours)
        size = 32 if name == "dry_needles" else 64
        png(OUT / f"{name}.png", size, draw(random.Random(name), size))
        ramps.update(before)
    print(f"wrote {len(DRY)} textures to {OUT}")


if __name__ == "__main__":
    main()
