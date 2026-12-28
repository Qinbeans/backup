#!/usr/bin/env python3
"""Draws the textures of the levels into packs/core/textures.

Small, few colours, 32 texels to a metre, and seamless. Needs only Python itself; the
same script always draws the same pictures.

    python3 tools/textures/generate.py
"""

import random
import struct
import zlib
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "packs" / "core" / "textures"


def noise(rng, size, cell):
    """Smooth noise from 0 to 1 that repeats at the edges."""
    n = size // cell
    grid = [[rng.random() for _ in range(n)] for _ in range(n)]

    def at(x, y):
        gx, gy = x / cell, y / cell
        x0, y0 = int(gx), int(gy)
        fx, fy = gx - x0, gy - y0
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        a, b = grid[y0 % n][x0 % n], grid[y0 % n][(x0 + 1) % n]
        c, d = grid[(y0 + 1) % n][x0 % n], grid[(y0 + 1) % n][(x0 + 1) % n]
        return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy

    return at


def ramp(colours, value):
    """One of a few colours, dark to light: a palette, as the PS1 had."""
    return colours[max(0, min(len(colours) - 1, int(value * len(colours))))]


CONCRETE = [(52, 55, 52), (70, 73, 68), (86, 89, 82), (101, 103, 95), (116, 117, 107)]
SLAB = [(40, 42, 41), (54, 56, 53), (66, 67, 62), (78, 78, 71), (90, 89, 80)]
STEEL = [(38, 44, 42), (50, 60, 56), (61, 74, 67), (72, 87, 77)]
RUST = [(58, 30, 20), (88, 44, 24), (118, 60, 28), (142, 80, 38)]
WOOD = [(58, 42, 28), (80, 58, 36), (100, 74, 46), (120, 92, 58)]
ENAMEL = [(30, 46, 38), (44, 68, 55), (58, 88, 70), (72, 104, 83), (92, 124, 100)]
PAINT = [(44, 22, 18), (66, 32, 25), (86, 42, 31), (102, 56, 40), (120, 76, 54)]
TILES = [(38, 50, 44), (84, 106, 92), (100, 124, 106), (116, 140, 120), (134, 156, 134)]
WET = [(14, 18, 18), (22, 28, 27), (32, 39, 37), (44, 52, 49), (92, 106, 98)]
BLACK = [(16, 16, 15), (26, 25, 22), (36, 34, 29)]
YELLOW = [(96, 74, 20), (140, 108, 26), (172, 134, 34), (190, 152, 46)]
BARS = [(26, 28, 28), (48, 52, 50), (70, 74, 70), (104, 90, 66)]
NOTHING = (0, 0, 0, 0)
GUN = [(58, 60, 64), (74, 76, 80), (90, 92, 96), (108, 110, 112)]


def concrete(rng, size):
    big, small = noise(rng, size, 16), noise(rng, size, 4)

    def pixel(x, y):
        v = 0.25 + 0.4 * big(x, y) + 0.25 * small(x, y) + 0.12 * rng.random()
        if y % 32 == 0:  # where the boards of the formwork met
            v -= 0.25
        if y % 32 == 16 and x % 32 == 8:  # tie holes
            v = 0
        return ramp(CONCRETE, v)

    return pixel


def floor(rng, size):
    big, small = noise(rng, size, 16), noise(rng, size, 4)

    def pixel(x, y):
        v = 0.15 + 0.45 * big(x, y) + 0.3 * small(x, y) + 0.12 * rng.random()
        if x % 32 == 0 or y % 32 == 0:
            v = 0
        elif x % 32 == 1 or y % 32 == 1:
            v += 0.2
        return ramp(SLAB, v)

    return pixel


def rust(rng, size):
    big, small = noise(rng, size, 16), noise(rng, size, 4)

    def pixel(x, y):
        px, py = x % 32, y % 32
        edge = px in (0, 31) or py in (0, 31)
        bolt = px in (3, 4, 27, 28) and py in (3, 4, 27, 28)
        # Rust gathers at the bottom of a panel and runs down from its edges.
        wear = big(x, y) * 0.7 + small(x, y) * 0.4 + py / 32 * 0.35
        v = 0.3 + 0.4 * small(x, y) + 0.2 * rng.random()
        if edge:
            v -= 0.35
        if bolt:
            v += 0.3
        return ramp(RUST if wear > 0.72 else STEEL, v)

    return pixel


def crate(rng, size):
    boards = [rng.random() * 0.25 for _ in range(4)]
    grain = [[rng.random() for _ in range(size)] for _ in range(size)]

    def pixel(x, y):
        frame = x < 4 or y < 4 or x >= size - 4 or y >= size - 4
        if frame:
            v = 0.62 + 0.25 * grain[y][x // 3]
            if x in (0, size - 1) or y in (0, size - 1):
                v = 0.05
            elif x in (3, size - 4) or y in (3, size - 4):
                v -= 0.3
            if x in (2, size - 3) and y in (2, size - 3):
                v = 0
        else:
            board = (x - 4) // 6
            v = 0.3 + boards[board] + 0.3 * grain[y // 5][x]
            if (x - 4) % 6 == 0:
                v = 0
        return ramp(WOOD, v)

    return pixel


def lamp(rng, size):
    def pixel(x, y):
        if x in (0, size - 1) or y in (0, size - 1):
            return (48, 48, 44)
        return (170, 170, 160) if y % 4 == 0 else (255, 255, 244)

    return pixel


def dead_lamp(rng, size):
    def pixel(x, y):
        if x in (0, size - 1) or y in (0, size - 1):
            return (40, 40, 37)
        return (58, 60, 55) if y % 4 == 0 else (78, 80, 74) if x < 11 else (52, 50, 44)

    return pixel


def machine(rng, size):
    """Enamelled panels, chipped where hands and boots were, with slots to breathe."""
    big, small = noise(rng, size, 16), noise(rng, size, 4)

    def pixel(x, y):
        px, py = x % 32, y % 32
        v = 0.45 + 0.3 * big(x, y) + 0.12 * rng.random()
        if px in (0, 31) or py in (0, 31):
            return ramp(ENAMEL, 0.05)
        if px in (1, 30) or py == 1:
            v += 0.2
        if px in (3, 28) and py in (3, 28):
            return ramp(STEEL, 0.9)
        if x >= 32 and y < 32 and 7 < px < 25 and 7 < py < 25:
            return BLACK[0] if py % 4 < 2 else ramp(ENAMEL, v - 0.15)
        if small(x, y) * 0.6 + big(y, x) * 0.5 + py / 32 * 0.2 > 0.86:
            return ramp(RUST, 0.2 + 0.6 * small(x, y))
        return ramp(ENAMEL, v)

    return pixel


def pipe(rng, size):
    """Old red paint, with a flange every metre."""
    big, small = noise(rng, size, 16), noise(rng, size, 4)

    def pixel(x, y):
        v = 0.3 + 0.35 * big(x, y) + 0.2 * small(x, y) + 0.12 * rng.random()
        if x % 32 in (0, 5) or y % 32 in (0, 5):
            return ramp(PAINT, 0.05)
        if x % 32 < 5 or y % 32 < 5:
            bolt = x % 4 == 2 and y % 4 == 2
            return ramp(STEEL, 0.95 if bolt else 0.2 + 0.5 * small(x, y))
        if big(y, x) * 0.7 + small(x, y) * 0.4 > 0.8:
            return ramp(RUST, 0.3 + 0.5 * small(x, y))
        return ramp(PAINT, v)

    return pixel


def tile(rng, size):
    """8 to a metre, and some of them gone."""
    big = noise(rng, size, 16)
    each = [[rng.random() for _ in range(size // 4)] for _ in range(size // 4)]

    def pixel(x, y):
        own = each[y // 4][x // 4]
        if own > 0.96:
            return ramp(CONCRETE, 0.15 + 0.3 * rng.random())
        if x % 4 == 0 or y % 4 == 0:
            return ramp(TILES, 0.0 if big(x, y) > 0.3 else 0.25)
        return ramp(TILES, 0.28 + 0.3 * own + 0.35 * (1 - big(x, y)) + 0.08 * rng.random())

    return pixel


def hazard(rng, size):
    big, small = noise(rng, size, 8), noise(rng, size, 4)

    def pixel(x, y):
        worn = 0.6 * big(x, y) + 0.5 * small(x, y) + 0.1 * rng.random()
        if worn > 0.8:
            return ramp(STEEL, small(x, y))
        colours = YELLOW if (x + y) % 16 < 8 else BLACK
        return ramp(colours, 0.9 - 0.7 * worn)

    return pixel


def wet_floor(rng, size):
    big, small = noise(rng, size, 16), noise(rng, size, 4)
    dry = floor(rng, size)

    def pixel(x, y):
        deep = big(x, y) * 0.75 + small(x, y) * 0.25
        if deep < 0.27:
            return tuple(int(c * 0.6) for c in dry(x, y))
        # What light there is lies on it in streaks.
        if (x + 3 * y) % 29 < 2 and small(y, x) > 0.62:
            return WET[4]
        return ramp(WET[:4], deep * 0.9 + 0.1 * rng.random())

    return pixel


def grating(rng, size):
    """Bars to walk on, 8 to a metre along and 4 across, with nothing between them."""
    wear = noise(rng, size, 8)

    def pixel(x, y):
        if y % 4 == 0:
            return ramp(BARS, 0.35 + 0.6 * wear(x, y)) + (255,)
        if x % 8 == 0:
            return ramp(BARS, 0.1 + 0.3 * wear(x, y)) + (255,)
        return NOTHING

    return pixel


def rail(rng, size):
    """A rail at the top and one halfway, a post each metre, and a board at the feet."""
    wear = noise(rng, size, 8)

    def pixel(x, y):
        if y < 3 or 14 <= y < 16 or y >= 28 or x < 2:
            v = 0.3 + 0.6 * wear(x, y)
            return ramp(BARS, v + (0.25 if y == 0 else 0)) + (255,)
        return NOTHING

    return pixel


def gunmetal(rng, size):
    small = noise(rng, size, 4)
    return lambda x, y: ramp(GUN, 0.25 + 0.4 * small(x, y) + 0.3 * rng.random())


def png(path, size, pixel):
    """Of three numbers for each texel, or of four where there can be nothing."""
    rows = [[pixel(x, y) for x in range(size)] for y in range(size)]
    kind = 6 if len(rows[0][0]) == 4 else 2
    rows = b"".join(b"\0" + b"".join(map(bytes, row)) for row in rows)

    def chunk(name, data):
        body = name + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    header = struct.pack(">IIBBBBB", size, size, 8, kind, 0, 0, 0)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(rows, 9))
        + chunk(b"IEND", b"")
    )


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    pictures = [
        (concrete, 64),
        (floor, 64),
        (rust, 64),
        (crate, 32),
        (lamp, 16),
        (gunmetal, 32),
        (dead_lamp, 16),
        (machine, 64),
        (pipe, 64),
        (tile, 64),
        (hazard, 32),
        (wet_floor, 64),
        (grating, 32),
        (rail, 32),
    ]
    for draw, size in pictures:
        png(OUT / f"{draw.__name__}.png", size, draw(random.Random(draw.__name__), size))
    print(f"wrote {len(pictures)} textures to {OUT}")


if __name__ == "__main__":
    main()
