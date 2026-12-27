#!/usr/bin/env python3
"""Draws the placeholder textures of the test room into packs/core/textures.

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


def gunmetal(rng, size):
    small = noise(rng, size, 4)
    return lambda x, y: ramp(GUN, 0.25 + 0.4 * small(x, y) + 0.3 * rng.random())


def png(path, size, pixel):
    rows = b"".join(
        b"\0" + b"".join(bytes(pixel(x, y)) for x in range(size)) for y in range(size)
    )

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    header = struct.pack(">IIBBBBB", size, size, 8, 2, 0, 0, 0)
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
    ]
    for draw, size in pictures:
        png(OUT / f"{draw.__name__}.png", size, draw(random.Random(draw.__name__), size))
    print(f"wrote {len(pictures)} textures to {OUT}")


if __name__ == "__main__":
    main()
