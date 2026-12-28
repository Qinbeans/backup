#!/usr/bin/env python3
"""Draws the textures of the Forest and of the Dam into packs/core/textures, like generate.py does for rooms.

    python3 tools/textures/outdoors.py
"""

import random

from generate import OUT, noise, png, ramp

EARTH = [(38, 28, 20), (52, 39, 27), (66, 50, 34), (80, 62, 42), (98, 76, 50)]
GRASS = [(30, 40, 22), (42, 55, 29), (55, 70, 36), (70, 86, 44), (90, 104, 56)]
GRAVEL = [(50, 48, 44), (66, 63, 58), (78, 75, 69), (90, 87, 80), (106, 103, 95)]
WATER = [(16, 28, 36), (22, 38, 47), (30, 50, 60), (44, 68, 78), (84, 110, 118)]
ROCK = [(48, 50, 52), (64, 66, 67), (80, 82, 82), (97, 98, 96), (114, 114, 110)]
MOSS = [(44, 54, 32), (58, 70, 40), (74, 86, 48)]
SHINGLES = [(30, 22, 20), (46, 34, 29), (60, 45, 38), (74, 57, 47), (90, 72, 59)]
BARK = [(26, 19, 15), (40, 30, 23), (56, 43, 33), (73, 57, 44), (92, 74, 58)]
CUT = [(96, 70, 42), (124, 94, 58), (150, 118, 76), (172, 140, 94)]
NEEDLES = [(12, 24, 18), (20, 36, 25), (30, 51, 34), (42, 67, 42), (58, 84, 52)]
BOARDS = [(44, 34, 26), (64, 50, 37), (82, 65, 47), (98, 79, 58), (114, 94, 70)]

SAND = [(84, 74, 58), (102, 91, 71), (118, 106, 84), (134, 121, 97), (152, 139, 113)]
TAR = [(26, 27, 29), (36, 37, 40), (47, 48, 51), (58, 59, 61), (74, 74, 75)]
PAINT = [(96, 88, 58), (126, 116, 78), (152, 142, 100)]


def earth(rng, size):
    """The forest floor: soil below old needles and twigs."""
    big, small = noise(rng, size, 16), noise(rng, size, 4)
    needles = {}
    for _ in range(150):
        x, y, light = rng.randrange(size), rng.randrange(size), rng.random()
        dx, dy = rng.choice([(1, 0), (0, 1), (1, 1), (1, -1)])
        for i in range(rng.randint(2, 4)):
            needles[(x + dx * i) % size, (y + dy * i) % size] = light

    def pixel(x, y):
        v = 0.12 + 0.4 * big(x, y) + 0.3 * small(x, y) + 0.1 * rng.random()
        if (x, y) in needles:
            v += 0.32 if needles[x, y] > 0.35 else -0.3
        return ramp(EARTH, v)

    return pixel


def grass(rng, size):
    big, small = noise(rng, size, 16), noise(rng, size, 4)
    blades = {}
    for _ in range(420):
        x, y, light = rng.randrange(size), rng.randrange(size), rng.random() * 0.5
        for i in range(rng.randint(2, 4)):
            blades[x, (y + i) % size] = light - i * 0.12

    def pixel(x, y):
        v = 0.08 + 0.35 * big(x, y) + 0.25 * small(x, y) + blades.get((x, y), 0)
        if big(x, y) < 0.16 and small(x, y) < 0.5:
            return ramp(EARTH, 0.3 + small(x, y))
        return ramp(GRASS, v)

    return pixel


def gravel(rng, size):
    big = noise(rng, size, 16)
    stones = [(rng.randrange(size), rng.randrange(size), rng.random()) for _ in range(330)]

    def pixel(x, y):
        def far(stone):
            dx, dy = abs(stone[0] - x), abs(stone[1] - y)
            return min(dx, size - dx) ** 2 + min(dy, size - dy) ** 2

        near = sorted((far(stone), stone[2]) for stone in stones)[:2]
        # Dark between two of them.
        gap = near[1][0] - near[0][0]
        v = 0.25 + 0.5 * near[0][1] + 0.2 * big(x, y)
        return ramp(GRAVEL, v if gap > 1 else 0.05)

    return pixel


def water(rng, size):
    big, small, tiny = noise(rng, size, 16), noise(rng, size, 8), noise(rng, size, 4)

    def pixel(x, y):
        # Bright lines where two waves meet.
        ridge = 1 - abs(small(x, y) - big(y, x)) * 9
        v = 0.15 + 0.35 * big(x, y) + 0.15 * tiny(x, y)
        return ramp(WATER, v + (0.45 * ridge if ridge > 0.2 else 0))

    return pixel


def sand(rng, size):
    """Low ripples, and a few small stones."""
    big, small = noise(rng, size, 16), noise(rng, size, 4)
    stones = {(rng.randrange(size), rng.randrange(size)) for _ in range(26)}

    def pixel(x, y):
        ripple = (y + int(5 * big(x, y))) % 8
        v = 0.3 + 0.25 * big(x, y) + 0.2 * small(x, y) + (0.16 if ripple < 2 else 0) + 0.08 * rng.random()
        if (x, y) in stones:
            v = 0.02
        return ramp(SAND, v)

    return pixel


def asphalt(rng, size):
    """Worn, with cracks and patches."""
    big, small, tiny = noise(rng, size, 32), noise(rng, size, 8), noise(rng, size, 4)

    def pixel(x, y):
        v = 0.2 + 0.3 * big(x, y) + 0.15 * small(x, y) + 0.3 * rng.random()
        if abs(small(x, y) - big(y, x)) < 0.02 and tiny(x, y) > 0.3:
            v = 0
        return ramp(TAR, v)

    return pixel


def road_line(rng, size):
    """The same with a dash. The block it is on is the first quarter of it."""
    tar, worn = asphalt(rng, size), noise(rng, size, 4)

    def pixel(x, y):
        below = tar(x, y)
        if 5 <= y < 10 and x < 40 and worn(x, y) < 0.72:
            return ramp(PAINT, 0.2 + 0.7 * worn(y, x))
        return below

    return pixel


def rock(rng, size):
    big, small, tiny = noise(rng, size, 32), noise(rng, size, 8), noise(rng, size, 4)
    moss = noise(rng, size, 16)

    def pixel(x, y):
        v = 0.1 + 0.35 * big(x, y) + 0.35 * small(x, y) + 0.2 * tiny(x, y)
        # Layers, and cracks across them.
        v -= 0.22 if (y + int(6 * small(x, y))) % 16 == 0 else 0
        v -= 0.3 if abs(big(y, x) - small(x, y)) < 0.025 else 0
        if moss(x, y) + 0.3 * tiny(x, y) > 0.88:
            return ramp(MOSS, v + 0.2)
        return ramp(ROCK, v + 0.08 * rng.random())

    return pixel


def roof(rng, size):
    shades = [[rng.random() for _ in range(8)] for _ in range(4)]
    small = noise(rng, size, 4)

    def pixel(x, y):
        row = y // 8
        along = (x + (4 if row % 2 else 0)) % size
        v = 0.25 + 0.45 * shades[row][along // 8] + 0.25 * small(x, y) + (y % 8) * 0.03
        if along % 8 == 0 or y % 8 == 7:
            v = 0
        return ramp(SHINGLES, v)

    return pixel


def bark(rng, size):
    big, small = noise(rng, size, 8), noise(rng, size, 4)
    ridges = [rng.random() for _ in range(size)]

    def pixel(x, y):
        bent = (x + int(2.6 * big(x, y))) % size
        v = 0.1 + 0.5 * ridges[bent // 2] + 0.35 * small(x, y)
        if bent % 6 == 0 and big(x, y) > 0.25:
            v = 0
        return ramp(BARK, v)

    return pixel


def stump(rng, size):
    middle = (size - 1) / 2

    def pixel(x, y):
        far = ((x - middle) ** 2 + (y - middle) ** 2) ** 0.5
        if far > size / 2 - 1:
            return ramp(BARK, 0.4)
        return ramp(CUT, 0.85 - 0.5 * (int(far * 1.1) % 2) - 0.12 * rng.random())

    return pixel


def needles(rng, size):
    """Twigs that hang down and out."""
    big = noise(rng, size, 8)
    twigs = {}
    for _ in range(95):
        x, y, light = rng.randrange(size), rng.randrange(size), rng.random()
        for i in range(rng.randint(3, 6)):
            for side in (-1, 1):
                twigs[(x + side * (i + 1) // 2) % size, (y + i) % size] = light - i * 0.09

    def pixel(x, y):
        return ramp(NEEDLES, 0.05 + 0.25 * big(x, y) + 0.75 * max(0, twigs.get((x, y), 0)))

    return pixel


def planks(rng, size):
    boards = [rng.random() * 0.3 for _ in range(size // 8)]
    ends = [rng.randrange(size) for _ in range(size // 8)]
    small = noise(rng, size, 4)
    grain = [[rng.random() for _ in range(size)] for _ in range(size)]

    def pixel(x, y):
        board = y // 8
        v = 0.25 + boards[board] + 0.25 * grain[y][x // 6] + 0.2 * small(x, y)
        if y % 8 == 0 or x == ends[board]:
            v = 0
        elif y % 8 == 4 and (x - ends[board]) % size in (2, size - 2):
            v = 0.05  # Nails.
        return ramp(BOARDS, v)

    return pixel


def main():
    pictures = [
        (earth, 64),
        (grass, 64),
        (gravel, 64),
        (water, 64),
        (rock, 64),
        (roof, 32),
        (bark, 32),
        (stump, 16),
        (needles, 32),
        (planks, 64),
        (sand, 64),
        (asphalt, 64),
        (road_line, 64),
    ]
    for draw, size in pictures:
        png(OUT / f"{draw.__name__}.png", size, draw(random.Random(draw.__name__), size))
    print(f"wrote {len(pictures)} textures to {OUT}")


if __name__ == "__main__":
    main()
