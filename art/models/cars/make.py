"""make.py PACK: the cars that were left on roads, each kind in three colours, as cars/<kind>.vox.

Voxels are 8 cm, x to the right, y ahead, z up from the ground. Each is as large as the boxes that stop
shots and bodies, which are in crates/backup-sim/src/level/car. A test compares them. Panes are all
of the one colour GLASS, as the game lights them once a car has been searched.
"""
import itertools
import random
import struct
import sys
from pathlib import Path

VOXEL = 0.08
GLASS = (30, 40, 46)
TYRE, HUB, GAP = (24, 24, 25), (92, 86, 78), (14, 14, 15)
PLASTIC, PLATE = (44, 45, 46), (150, 148, 134)
LAMP, TAIL, SIGNAL = (164, 160, 138), (112, 24, 20), (158, 88, 30)
RUST = [(104, 56, 32), (84, 44, 27), (122, 70, 40)]
DIRT = (74, 66, 54)
FRAME = (52, 44, 40)


def noise(rng, size, cell):
    """Smooth from 0 to 1, over places in three dimensions."""
    corners = itertools.product(*(range(n // cell + 2) for n in size))
    grid = {corner: rng.random() for corner in corners}

    def at(*place):
        low = [n // cell for n in place]
        part = [n / cell - l for n, l in zip(place, low)]
        total = 0
        for corner in itertools.product((0, 1), repeat=3):
            share = 1
            for c, p in zip(corner, part):
                share *= p if c else 1 - p
            total += share * grid[tuple(l + c for l, c in zip(low, corner))]
        return total

    return at


def times(color, by):
    return tuple(int(max(0, min(255, c * by))) for c in color)


class Kind:
    """`rows` has for each height the first and the last voxel from the front, and how far its sides are
    in. `wheels` are their middles from the front, their radius and how wide they are."""

    def __init__(self, name, size, rows, wheels, details, paints):
        self.name, self.rows, self.wheels, self.details, self.paints = name, rows, wheels, details, paints
        self.size = [round(n / VOXEL) for n in size]

    def wheel(self, b, z, wide=0):
        """How far a place is from the middle of the nearest wheel, in radii."""
        return min((((b + 0.5 - at) ** 2 + (z + 0.5 - r) ** 2) ** 0.5 / r) for at, r, _ in self.wheels)

    def cells(self, paint, rng):
        wide, long, high = self.size
        spots, small = noise(rng, self.size, 6), noise(rng, self.size, 2)
        out = {}
        for x in range(wide):
            side = min(x, wide - 1 - x)
            for b in range(long):
                for z in range(high):
                    color = self.color(side, b, z, paint)
                    if color is None:
                        continue
                    if color in (paint[0], paint[1]):
                        color = self.worn(color, side, b, z, spots(x, b, z), small(x, b, z), rng)
                    out[x, long - 1 - b, z] = color
        return out

    def color(self, side, b, z, paint):
        for at, r, thick in self.wheels:
            away = self.wheel(b, z)
            if z < r * 0.8 and side < thick and away <= 1:
                return HUB if away < 0.5 else TYRE
        row = self.rows.get(z)
        if row is None:
            return None
        front, back, inset = row
        if not (front <= b < back and side >= inset):
            return None
        is_side = side == inset
        if is_side and z < 16:
            away = self.wheel(b, z)
            if away < 1.28:
                return HUB if away < 0.45 else TYRE if away < 1 else GAP
        return self.details(side - inset, b, z, b - front, back - 1 - b, paint)

    def worn(self, color, side, b, z, spot, small, rng):
        low = max(0, 1 - z / 9)
        near = max(0, 1.7 - self.wheel(b, z))
        rust = spot * 0.7 + small * 0.3 + low * 0.16 + near * 0.2
        if rust > 0.69:
            return rng.choice(RUST) if small > 0.3 else times(color, 0.6)
        faded = 0.88 + 0.2 * spot + 0.05 * rng.random()
        if rng.random() < low * 0.5:
            return DIRT
        return times(color, faded)


def saloon(side, b, z, ahead, behind, paint):
    body, second = paint
    if z < 12:
        if z == 3 or (min(ahead, behind) < 2 and 4 <= z < 7):
            return PLATE if min(ahead, behind) == 0 and side >= 8 and z in (5,) else PLASTIC
        if ahead == 0 and z in (8, 9, 10):
            return (LAMP if side < 5 else GAP if z % 2 == 0 else PLASTIC) if side > 0 else SIGNAL
        if behind == 0 and z in (8, 9, 10):
            return TAIL if side < 5 else body
        if side == 0 and 5 <= z:
            if b in (19, 31, 42):
                return GAP
            if z == 10 and (27 <= b < 30 or 38 <= b < 41):
                return PLASTIC
        if z == 11 and side > 1 and b in (15, 46):
            return GAP
        return second if z == 7 and side == 0 else body
    if z >= 17:
        return body
    if side == 0:
        return body if b == 31 or min(ahead, behind) < 1 or z == 16 else GLASS
    return GLASS if min(ahead, behind) < 1 and side > 0 else body


def hatchback(side, b, z, ahead, behind, paint):
    body, second = paint
    if z < 12:
        if z == 3 or (min(ahead, behind) < 2 and 4 <= z < 7):
            return PLATE if min(ahead, behind) == 0 and side >= 8 and z == 5 else PLASTIC
        if ahead == 0 and z in (8, 9, 10):
            return LAMP if 0 < side < 4 else PLASTIC if side >= 4 and z == 9 else body
        if behind == 0 and z in (7, 8, 9, 10):
            return TAIL if side < 3 else GAP if z == 7 else body
        if side == 0 and 5 <= z:
            if b in (16, 32):
                return GAP
            if z == 10 and 28 <= b < 31:
                return PLASTIC
        if z == 11 and side > 1 and b == 13:
            return GAP
        return body
    if z >= 18:
        return second
    if side == 0:
        return body if b in (32, 33) or min(ahead, behind) < 1 or z == 17 else GLASS
    return GLASS if min(ahead, behind) < 1 and side > 0 and z < 17 else body


def van(side, b, z, ahead, behind, paint):
    body, second = paint
    if z == 4 or (min(ahead, behind) < 2 and z < 8):
        return PLATE if min(ahead, behind) == 0 and side >= 9 and z == 6 else PLASTIC
    if z < 14 and ahead == 0:
        return LAMP if 0 < side < 5 and 9 <= z < 13 else GAP if side >= 5 and z in (9, 11) else body
    if z < 20 and behind == 0 and side < 2 and 12 <= z:
        return TAIL if z > 14 else SIGNAL
    # Two doors at the back, with a pane in each, and one that slides.
    if behind == 0 and z >= 8:
        if side == 11:
            return GAP
        return GLASS if 3 <= side < 10 and 21 <= z < 27 else body
    if z >= 14 and ahead == 0 and z < 27 and side > 0:
        return GLASS
    if side == 0 and z >= 6 and z < 28:
        if b in (14, 27, 42):
            return GAP
        if 19 <= z < 26 and 15 <= b < 26 and b >= 16 + (z < 21):
            return GLASS
        if z == 16 and (24 <= b < 26 or 28 <= b < 30):
            return PLASTIC
        if 11 <= z < 14:
            return second
    return body


def lorry(side, b, z, ahead, behind, paint):
    body, second = paint
    if b < 24:
        if z < 9 and (ahead < 2 or z < 6):
            return PLATE if ahead == 0 and side >= 12 and z == 6 else PLASTIC
        if ahead == 0 and z < 18:
            if 9 <= z < 13 and 0 < side < 5:
                return LAMP
            return GAP if side >= 5 and z % 2 and z > 9 else body
        if ahead == 0 and 19 <= z < 29 and side > 0:
            return GLASS if side != 14 else body
        if side == 0:
            if b in (5, 19) and z < 31:
                return GAP
            if 20 <= z < 28 and 7 <= b < 18:
                return GLASS
            if z == 17 and 15 <= b < 18:
                return PLASTIC
        return body
    # The box: boards with posts, and doors at its end.
    if behind == 0 and side == 14:
        return GAP
    if behind == 0 and z == 13 and side < 3:
        return TAIL
    if z in (13, 41) or (side == 0 and (b - 27) % 12 == 0) or (behind == 0 and side == 0):
        return times(second, 0.7)
    return second


def slope(rows, heights, front, back, step, inset):
    """A cabin whose panes lean: `step` voxels further in with each row."""
    for i, z in enumerate(heights):
        rows[z] = (front + int(i * step[0]), back - int(i * step[1]), inset(i))
    return rows


def kinds():
    body = lambda low, high, long: {z: (0, long, 0) for z in range(low, high)}
    yield Kind(
        "saloon", (1.76, 4.4, 1.44),
        slope(body(3, 12, 55), range(12, 18), 16, 47, (1, 0.9), lambda i: 1 + (i > 2)),
        [(10.5, 4, 3), (44.5, 4, 3)], saloon,
        [((124, 50, 42), (88, 40, 36)), ((88, 104, 98), (62, 74, 70)), ((166, 154, 124), (120, 96, 66))],
    )
    yield Kind(
        "hatchback", (1.68, 3.84, 1.52),
        slope(body(3, 12, 48), range(12, 19), 15, 47, (0.9, 0.4), lambda i: 1 + (i > 2)),
        [(9, 4, 3), (39, 4, 3)], hatchback,
        [((58, 82, 114), (52, 74, 104)), ((158, 118, 42), (142, 106, 40)), ((150, 152, 146), (40, 42, 44))],
    )
    rows = body(4, 14, 64)
    slope(rows, range(14, 30), 10, 64, (0.45, 0), lambda i: 0)
    rows[29] = (rows[29][0], 64, 0)
    yield Kind(
        "van", (1.92, 5.12, 2.4), rows, [(11, 4.6, 3), (52, 4.6, 3)], van,
        [((164, 162, 150), (120, 56, 40)), ((56, 82, 68), (50, 72, 60)), ((148, 88, 42), (172, 160, 130))],
    )
    yield Lorry()


class Lorry(Kind):
    def __init__(self):
        paints = [((62, 84, 104), (142, 140, 130)), ((128, 52, 40), (112, 106, 84)), ((82, 96, 62), (150, 128, 88))]
        super().__init__("lorry", (2.4, 8.0, 3.36), {}, [(14, 6, 4), (82, 6, 5)], lorry, paints)

    def color(self, side, b, z, paint):
        away = self.wheel(b, z)
        if b < 24:
            if z < 5 and away <= 1 and side < 4:
                return HUB if away < 0.45 else TYRE
            if 5 <= z < 33 and b >= (z >= 18) * 2:
                if side == 0 and away < 1.2:
                    return HUB if away < 0.45 else TYRE if away < 1 else GAP
                return self.details(side, b, z, b - (z >= 18) * 2, 99, paint)
            return None
        if z < 8 and b > 60 and away <= 1 and 1 <= side < 6:
            return HUB if away < 0.45 and side < 3 else TYRE
        if 13 <= z and b >= 27:
            return self.details(side, b, z, b - 27, 99 - b, paint)
        if 8 <= z < 13 and side >= 9:
            return FRAME
        return None

    def cells(self, paint, rng):
        cells = super().cells(paint, rng)
        # The tank, on one side only.
        for x in range(21, 28):
            for b in range(35, 52):
                for z in range(6, 13):
                    cells[x, 99 - b, z] = HUB if b in (38, 48) else times(FRAME, 1.3 + 0.1 * (z == 12))
        return cells


def write(path, size, models):
    palette = sorted({color for cells in models for color in cells.values()})
    while len(palette) > 255:  # The two that are the most alike become one, but for the panes.
        palette = merge(palette)
    known = {color: i for i, color in enumerate(palette)}

    def number(color):
        if color not in known:
            known[color] = min(range(len(palette)), key=lambda i: sum((a - b) ** 2 for a, b in zip(palette[i], color)))
        return known[color] + 1

    chunk = lambda name, data: name + struct.pack("<II", len(data), 0) + data
    body = b""
    for cells in models:
        voxels = b"".join(bytes([*at, number(color)]) for at, color in sorted(cells.items()))
        body += chunk(b"SIZE", struct.pack("<III", *size)) + chunk(b"XYZI", struct.pack("<I", len(cells)) + voxels)
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in palette).ljust(1024, b"\0"))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)


def merge(palette):
    """Rounded more and more, until there are few enough."""
    for step in (4, 6, 8, 10, 12, 16):
        rounded = {GLASS} | {tuple(c // step * step + step // 2 for c in color) for color in palette if color != GLASS}
        if len(rounded) <= 255:
            return sorted(rounded)
    raise SystemExit("too many colours")


def main(pack):
    for number, kind in enumerate(kinds()):
        models = [kind.cells(paint, random.Random(100 * number + i)) for i, paint in enumerate(kind.paints)]
        write(Path(pack) / "cars" / f"{kind.name}.vox", kind.size, models)
        print(kind.name, kind.size, [len(cells) for cells in models])


if __name__ == "__main__":
    main(sys.argv[1])
