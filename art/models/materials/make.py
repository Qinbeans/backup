"""make.py PACK: what is used up at the workbench, as it lies on its tiles: scrap, wiring, nuts and bolts,
welding rods, a cordless drill, a piece of venison and a jar of pickles."""
import json
import struct
import sys
from pathlib import Path

import numpy as np

rng = np.random.default_rng(55)
PALETTE = []


def ink(r, g, b):
    PALETTE.append((r, g, b))
    return len(PALETTE)


def shades(r, g, b, by=12):
    return [ink(r, g, b), ink(*(max(c - by, 0) for c in (r, g, b))), ink(*(min(c + by, 255) for c in (r, g, b)))]


def pick(some):
    return some[rng.integers(len(some))]


RUST = shades(112, 62, 36)
DARK_RUST = shades(92, 54, 36)
STEEL = shades(104, 108, 112)
DULL = shades(74, 78, 82)
BLACK = shades(54, 56, 60, 6)
ZINC = shades(120, 120, 112)
BRASS = shades(132, 100, 44)
COPPER = shades(150, 80, 42)
RED = shades(136, 34, 28)
BLUE = shades(48, 78, 130)
YELLOW = shades(150, 124, 38)
PAPER = shades(134, 122, 94)
ORANGE = shades(150, 72, 26)
GLASS = ink(190, 60, 40)


def scrap():
    """An angle iron and a pipe, across a torn and folded sheet."""
    cells = np.zeros((14, 26, 24), int)
    for x, y, z in np.ndindex(*cells.shape):
        # The sheet: folded up at both ends, with a torn edge.
        fold = 3 + max(0, abs(y - 13) - 7) * 1.5 + np.sin(x * 0.9) * 0.8
        if 2 <= x < 12 and 1 <= y < 25 and fold - 1.6 <= z < fold + 0.6:
            cells[x, y, z] = pick(RUST)
        # The pipe leans on it.
        along = 5 + (y - 3) * 0.62
        if 3 <= y < 24 and 1.4 < np.hypot(x + 0.5 - 4, (z - along) * 0.85) < 3.2:
            cells[x, y, z] = pick(DARK_RUST if 9 < y < 13 else DULL)
        # And the angle iron the other way.
        down = 21 - (y - 2) * 0.68
        if 2 <= y < 25 and ((8 <= x < 13 and down - 1 <= z < down + 0.8) or (x in (8, 9) and down - 5 <= z < down)):
            is_hole = x in (10, 11) and y % 7 in (3, 4)
            cells[x, y, z] = 0 if is_hole else pick(STEEL if y % 11 > 2 else RUST)
    return cells


def wiring():
    """A long coil of three colours, taped together, with bare ends."""
    cells = np.zeros((9, 44, 18), int)
    for x, y, z in np.ndindex(*cells.shape):
        # How far from the line in the middle that it is wound around.
        out = np.hypot(max(0, abs(y + 0.5 - 20) - 11), z + 0.5 - 9)
        if 4.6 <= out < 8.6 and 1 <= x < 8:
            strand = (int(out - 4.6) + x) % 5
            cells[x, y, z] = pick([RED, BLUE, RED, YELLOW, BLACK][strand])
        # The tape, on both sides.
        if y in range(17, 23) and 4.2 <= out < 9 and x < 9:
            cells[x, y, z] = pick(BLACK)
    for number, (x, z, colour) in enumerate(((2, 13, RED), (4, 11, BLUE), (6, 14, YELLOW))):
        for y in range(26, 44 - number * 2):
            is_bare = y >= 38 - number * 2
            up = z + (1 if y > 33 else 0)
            cells[x : x + 2, y, up : up + 2] = pick(COPPER if is_bare else colour)
    return cells


def hexagon(y, z, wide):
    """Whether a point is in a hexagon that is `wide` from the middle to its flat sides."""
    return max(abs(z), abs(z) * 0.5 + abs(y) * 0.866) < wide


def nuts_and_bolts():
    """A bolt that stands on its head, one that lies, and a nut in front."""
    cells = np.zeros((14, 24, 24), int)
    for x, y, z in np.ndindex(*cells.shape):
        # Standing, with its head up.
        if 18 <= z < 23 and hexagon(x + 0.5 - 6, y + 0.5 - 7, 5):
            cells[x, y, z] = pick(ZINC)
        elif 3 <= z < 18 and np.hypot(x + 0.5 - 6, y + 0.5 - 7) < (3.2 if z % 2 else 2.5):
            cells[x, y, z] = pick(DULL if z % 2 else STEEL)
        # Lying under both.
        elif 1 <= y < 23 and z < 5 and np.hypot(x + 0.5 - 7, z + 0.5 - 2.5) < (2.5 if y % 2 else 2):
            cells[x, y, z] = pick(BRASS)
        # The nut, on its edge.
        elif 8 <= x < 13 and hexagon(z + 0.5 - 9.5, y + 0.5 - 17, 5.4) and np.hypot(y + 0.5 - 17, z + 0.5 - 9.5) > 2.6:
            cells[x, y, z] = pick(ZINC)
    return cells


def welding_rods():
    """A bundle in a paper sleeve, that has been torn open."""
    cells = np.zeros((11, 46, 14), int)
    middles = [(x, z) for z in (2, 5, 8, 11) for x in ((2, 5, 8) if z in (5, 8) else (4, 7))]
    longest = {middle: 46 - int(rng.integers(6)) for middle in middles}
    for (x, z), end in longest.items():
        for y in range(16, end):
            coat = STEEL if y >= end - 5 else (DULL if (x + z) % 2 else PAPER)
            cells[x : x + 2, y, z : z + 2] = pick(coat)
    for x, y, z in np.ndindex(*cells.shape):
        out = max(abs(x + 0.5 - 5.5) / 5.5, abs(z + 0.5 - 7) / 7, np.hypot(x + 0.5 - 5.5, (z + 0.5 - 7) * 0.8) / 6.6)
        torn = 27 + int(2 * np.sin(z * 1.7) + 2 * np.sin(x * 2.3))
        if out <= 1 and y < torn:
            band = 4 <= y < 8 or 18 <= y < 20
            cells[x, y, z] = pick(RED if band else PAPER)
    return cells


def cordless_drill():
    """Pointing to the right, with its battery on. No name on it."""
    cells = np.zeros((12, 42, 40), int)
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(x + 0.5 - 6)
        out = np.hypot(side, (z + 0.5 - 32) * 0.86)
        # The body, the gears and the chuck, and the bit in it.
        if 2 <= y < 21 and out < 5.8:
            cells[x, y, z] = pick(BLACK if y < 5 or (8 <= y < 14 and y % 2 and side > 4) else ORANGE)
        elif 21 <= y < 27 and out < 5:
            cells[x, y, z] = pick(BLACK)
        elif 27 <= y < 33 and out < 4 - (y - 27) * 0.35:
            cells[x, y, z] = pick(DULL if y % 2 else STEEL)
        elif 33 <= y < 42 and out < (1.6 if y % 3 else 1.1):
            cells[x, y, z] = pick(STEEL)
        # The handle leans back a little, with the trigger in front.
        elif 9 <= z < 28 and side < 3.6:
            back = 6 + (z - 9) * 0.12
            if back <= y < back + 9:
                cells[x, y, z] = pick(BLACK if back + 2 <= y else ORANGE)
            elif back + 9 <= y < back + 11 and 21 <= z < 27 and side < 1.6:
                cells[x, y, z] = pick(RED)
        # The battery.
        if 1 <= z < 9 and 2 <= y < 21 and side < 5.4:
            cells[x, y, z] = pick(DULL if z == 7 else BLACK)
            if side > 4.4 and 13 <= y < 18 and 3 <= z < 5:
                cells[x, y, z] = GLASS if y == 13 else pick(ORANGE)
    return cells


def venison():
    """A haunch, lying on its side: dark meat, some fat along it, and the bone at the thin end."""
    # Their own colours, after all others are written: the other files stay as they are.
    meat, fat_on, bone = shades(118, 34, 30), shades(204, 176, 140), shades(214, 204, 178, 8)
    cells = np.zeros((14, 46, 26), int)
    for x, y, z in np.ndindex(*cells.shape):
        along = (y + 0.5) / 46
        thick = 11.5 * np.sin(np.pi * np.clip(along * 1.05 + 0.12, 0, 1)) ** 0.7 if along < 0.62 else 11.0 * max(0.0, 1 - (along - 0.62) / 0.3) ** 0.8 + 2.0
        middle = 12.5 + 5 * along
        off = np.hypot((x + 0.5 - 7) * 1.75, z + 0.5 - middle)
        if y < 38 and off < thick:
            fat = z + 0.5 > middle + thick * 0.62 or (y * 5 + z * 3) % 23 == 0
            cells[x, y, z] = pick(fat_on if fat else meat)
        elif y >= 34 and off < (2.6 if y < 42 else 3.6):
            cells[x, y, z] = pick(bone)
    return cells


def pickles():
    """A large jar with a lid of tin. In front, against the glass, is a pickle that somebody has given arms
    and legs: four toothpicks. It has no face."""
    brine, dill, skin = shades(136, 150, 88, 5), shades(72, 98, 40, 8), shades(66, 104, 30, 8)
    wart, wood, tip = ink(104, 142, 52), shades(226, 200, 146, 8), ink(196, 160, 104)
    glass, shine, lid, rim = ink(150, 176, 160), ink(206, 222, 212), shades(150, 46, 34, 8), shades(120, 112, 92, 8)
    cells = np.zeros((36, 36, 44), int)
    across, deep = np.arange(36) + 0.5 - 18, np.arange(36) + 0.5 - 18
    for x, y, z in np.ndindex(*cells.shape):
        out = np.hypot(deep[x], across[y])
        wide = 17.4 if 2 <= z < 33 else 16.6 if z < 2 else 17.4 - (z - 32) * 0.9
        if z < 37 and out < wide:
            edge = out > wide - 1.2
            lies = (y + z // 9 * 4) % 11                              # the others, behind the brine
            cells[x, y, z] = glass if z in (0, 36) else pick(brine)
            if edge and 3 <= z < 31 and 2 < lies < 9 and z % 15 > 1:
                cells[x, y, z] = pick(dill)
            if edge and across[y] in (-13.5, -12.5) and 6 <= z < 30:
                cells[x, y, z] = shine
        elif 37 <= z < 43 and out < 15.4:
            cells[x, y, z] = pick(rim) if z == 37 else pick(lid) if z < 42 or out < 14 else 0

    def stick(start, end):
        """A toothpick, from the pickle to its pointed end, on the glass."""
        (ay, az), (by, bz) = start, end
        for part in np.linspace(0, 1, 60):
            y, z = ay + (by - ay) * part, az + (bz - az) * part
            for dy, dz in ((0, 0), (1, 0), (0, 1), (1, 1)) if part < 0.85 else ((0, 0),):
                at = int(y) + dy, int(z) + dz
                front = int(18 + np.sqrt(max(0, 17.4 ** 2 - (at[0] - 17.5) ** 2)))
                cells[max(front - 3, 0):min(front, 35) + 1, at[0], at[1]] = tip if part > 0.85 else pick(wood)

    # Clear brine around it, so that one sees it at once.
    for y, z in np.ndindex(36, 44):
        if 3 <= z < 32 and abs(across[y]) < 13:
            column = np.flatnonzero(cells[:, y, z])
            cells[column[-1] - 1:column[-1] + 1, y, z] = brine[2]
    stick((21, 21), (28, 27))
    stick((14, 21), (7, 27))
    stick((20, 11), (24, 3))
    stick((15, 11), (11, 3))
    for y, z in np.ndindex(36, 44):
        bend = np.sin((z - 8) / 22 * np.pi) * 0.9
        if ((across[y] - bend) / 5.0) ** 2 + ((z + 0.5 - 19.5) / 11) ** 2 < 1:
            front = int(18 + np.sqrt(17.4 ** 2 - across[y] ** 2))
            cells[front - 4:min(front + 1, 36), y, z] = wart if (y * 5 + z * 7) % 17 == 0 else pick(skin)
    return cells


def save(folder, name, cells):
    chunk = lambda name, body: name + struct.pack("<II", len(body), 0) + body
    at = np.argwhere(cells)
    body = chunk(b"SIZE", struct.pack("<III", *cells.shape))
    body += chunk(b"XYZI", struct.pack("<I", len(at)) + b"".join(bytes([*map(int, a), int(cells[tuple(a)])]) for a in at))
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in PALETTE).ljust(1024, b"\0"))
    folder.mkdir(parents=True, exist_ok=True)
    whole = b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body
    (folder / f"{name}.vox").write_bytes(whole)
    (folder / f"{name}.points.json").write_text(json.dumps({"size": list(cells.shape), "points": {}}) + "\n")


if __name__ == "__main__":
    items = Path(sys.argv[1]) / "items"
    for make in (scrap, wiring, nuts_and_bolts, welding_rods, cordless_drill, venison, pickles):
        save(items / make.__name__, make.__name__, make())
