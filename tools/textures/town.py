#!/usr/bin/env python3
"""Draws the textures of towns into packs/core/textures, like generate.py does for rooms: walls, and the signs over
doors. A sign is 128 texels wide and 32 high, and there are four of the same above each other, as textures are square.

    python3 tools/textures/town.py
"""

import random

from generate import OUT, noise, png, ramp

BRICK = [(52, 28, 23), (78, 41, 32), (100, 54, 41), (120, 68, 51), (140, 86, 66)]
MORTAR = [(66, 60, 54), (88, 82, 73)]
LIME = [(74, 72, 64), (112, 108, 96), (142, 137, 121), (162, 157, 140), (178, 173, 157)]

# Letters of 5 by 7, as numbers with a bit for each texel from the left.
LETTERS = {
    "A": (14, 17, 17, 31, 17, 17, 17),
    "C": (14, 17, 16, 16, 16, 17, 14),
    "D": (30, 17, 17, 17, 17, 17, 30),
    "E": (31, 16, 16, 30, 16, 16, 31),
    "G": (14, 17, 16, 23, 17, 17, 14),
    "I": (14, 4, 4, 4, 4, 4, 14),
    "K": (17, 18, 20, 24, 20, 18, 17),
    "L": (16, 16, 16, 16, 16, 16, 31),
    "O": (14, 17, 17, 17, 17, 17, 14),
    "P": (30, 17, 17, 30, 16, 16, 16),
    "R": (30, 17, 17, 30, 20, 18, 17),
    "S": (15, 16, 16, 14, 1, 1, 30),
    "W": (17, 17, 17, 21, 21, 27, 17),
    "Y": (17, 17, 10, 4, 4, 4, 4),
    " ": (0, 0, 0, 0, 0, 0, 0),
}


def brick(rng, size):
    """Bricks of 16 by 8 texels, each row shifted by half of one."""
    tones = [[rng.random() * 0.45 for _ in range(size // 16)] for _ in range(size // 8)]
    big, small = noise(rng, size, 32), noise(rng, size, 4)

    def pixel(x, y):
        row = y // 8
        along = (x + row % 2 * 8) % size
        if y % 8 == 0 or along % 16 == 0:
            return ramp(MORTAR, 0.7 * small(x, y) + 0.4 * rng.random())
        light = 0.1 if y % 8 == 1 else 0
        return ramp(BRICK, 0.12 + tones[row][along // 16] + 0.25 * small(x, y) + 0.2 * big(x, y) + light)

    return pixel


def plaster(rng, size):
    """Once white, with stains."""
    big, small, fine = noise(rng, size, 32), noise(rng, size, 8), noise(rng, size, 2)

    def pixel(x, y):
        v = 0.42 + 0.3 * big(x, y) + 0.2 * small(x, y) + 0.12 * fine(x, y)
        if big(x, y) * 0.6 + small(x, y) * 0.4 < 0.13:
            return ramp(LIME, 0.1 + 0.3 * fine(x, y))
        return ramp(LIME, v)

    return pixel


def sign(lines, back, front, rng, size):
    """Lines of words, each with how large its letters are and how far down it begins."""
    texels = set()
    for words, scale, down in lines:
        left = (size - len(words) * 6 * scale + scale) // 2
        for number, letter in enumerate(words):
            for row, bits in enumerate(LETTERS[letter]):
                for column in range(5):
                    if bits >> (4 - column) & 1:
                        for i in range(scale * scale):
                            x = left + (number * 6 + column) * scale + i % scale
                            texels.add((x, down + row * scale + i // scale))
    big, small = noise(rng, size, 16), noise(rng, size, 4)

    def pixel(x, y):
        row = y % 32
        v = 0.4 + 0.35 * big(x, row) + 0.25 * small(x, row)
        if small(x, row) > 0.86 or (small(x, row) > 0.7 and big(x, row) > 0.7):
            return (74, 46, 32)  # Rust.
        if (x, row) in texels or row in (1, 30) or x in (1, size - 2):
            return ramp(front, v)
        return ramp(back, v)

    return pixel


def police_sign(rng, size):
    back = [(14, 22, 44), (20, 32, 62), (28, 42, 78)]
    front = [(120, 126, 130), (170, 176, 176), (204, 208, 204)]
    return sign([("POLICE", 3, 6)], back, front, rng, size)


def grocery_sign(rng, size):
    back = [(24, 48, 30), (34, 66, 41), (44, 82, 51)]
    front = [(150, 140, 100), (196, 184, 136), (222, 212, 168)]
    return sign([("PARROW ROAD", 1, 4), ("GROCERY", 2, 14)], back, front, rng, size)


def main():
    pictures = [(brick, 64), (plaster, 64), (police_sign, 128), (grocery_sign, 128)]
    for draw, size in pictures:
        png(OUT / f"{draw.__name__}.png", size, draw(random.Random(draw.__name__), size))
    print(f"wrote {len(pictures)} textures to {OUT}")


if __name__ == "__main__":
    main()
