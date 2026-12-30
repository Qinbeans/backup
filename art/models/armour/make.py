"""make.py PACK [NAME...]: plates, what carries them, a chest rig and bags, as they lie on their tiles.

x is towards whoever looks at the tiles, y across and z up. Plates are the same shape at every
level and tell them apart by colour and by the bars at the top."""
import json
import struct
import sys
from pathlib import Path

import numpy as np

rng = np.random.default_rng(11)
PALETTE = []


def ink(r, g, b):
    if (r, g, b) not in PALETTE:
        PALETTE.append((r, g, b))
    return PALETTE.index((r, g, b)) + 1


def cloth(r, g, b):
    """One colour, a little uneven."""
    return [ink(r, g, b), ink(r - 7, g - 7, b - 6), ink(r + 7, g + 7, b + 6)]


def pick(shades):
    return shades[rng.integers(len(shades))]


DARK, BUCKLE, STEEL = ink(26, 28, 28), ink(44, 46, 46), cloth(150, 152, 150)
BAR = ink(222, 212, 176)


def plate(color, bars, deep):
    """Cut away at the shoulders and bent round the body."""
    cells = np.zeros((deep + 3, 26, 32), int)
    edge = ink(*(max(c - 26, 0) for c in color))
    shades = cloth(*color)
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - 13)
        wide = 12.8 - max(0, z - 22) * 0.62 - max(0, 2 - z) * 0.8
        back = 3 - int((side / 13) ** 2 * 3 + 0.5)
        if side > wide or not back <= x < back + deep:
            continue
        rim = side > wide - 1.2 or z in (0, 31)
        cells[x, y, z] = edge if rim else pick(shades)
        if x == back + deep - 1 and 19 <= z < 23 and abs(y - 12.5) < bars * 1.5 and (y - 13 + bars * 3 // 2) % 3 < 2:
            cells[x, y, z] = BAR
    return cells


def carrier(color, wide, webbing, pouches, sides):
    """A panel with straps over the shoulders, and what hangs before it."""
    cells = np.zeros((10, 36, 44), int)
    shades, web = cloth(*color), cloth(*(max(c - 20, 8) for c in color))
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - 18)
        half = wide - max(0, z - 26) * 0.5
        if 2 <= x < 6 and 4 <= z < 34 and side < half:
            cells[x, y, z] = DARK if side > half - 1 else pick(shades)
            if x == 5 and webbing and z in range(18, 32, 4) and side < half - 2:
                cells[x, y, z] = pick(web)
        elif sides and 1 <= x < 5 and 6 <= z < 18 and side < wide + 5:
            cells[x, y, z] = pick(web) if z in (9, 14) else pick(shades)
        elif 2 <= x < 5 and 32 <= z < 44 and abs(side - 7.5 + (z - 32) * 0.12) < 2.4:
            cells[x, y, z] = BUCKLE if z in (36, 37) else pick(web)
        elif 6 <= x < 9 and pouches and 4 <= z < 17:
            across = (y - (18 - pouches * 4)) / 8
            if 0 <= across < pouches and 0.08 < across % 1 < 0.92 and side < wide + 1:
                cells[x, y, z] = DARK if z == 12 else pick(web if z > 12 else shades)
    return cells


def chest_rig(color):
    """Only pouches on two crossed straps."""
    cells = np.zeros((8, 40, 34), int)
    shades, web = cloth(*color), cloth(*(c - 22 for c in color))
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - 20)
        if 1 <= x < 3 and 2 <= z < 17 and side < 19:
            cells[x, y, z] = pick(web)
        elif 3 <= x < 7 and 2 <= z < 17 and side < 18 and y % 9 not in (0, 1):
            cells[x, y, z] = DARK if z == 11 else pick(web if z > 11 else shades)
            if x == 6 and z == 9 and y % 9 in (4, 5):
                cells[x, y, z] = BUCKLE
        elif 1 <= x < 3 and 17 <= z < 34 and abs(side - 13 + (z - 17) * 0.45) < 1.8:
            cells[x, y, z] = BUCKLE if z in (24, 25) else pick(web)
    return cells


def small_vest(color):
    """An old fisherman's vest, cut short, with a pocket on each side."""
    cells = np.zeros((6, 26, 28), int)
    shades, seam = cloth(*color), cloth(*(c - 26 for c in color))
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - 13)
        # Cut out for the neck and the arms.
        body = side < 12 and not (z >= 16 and side > 9) and not (z >= 18 and side < (z - 16) * 0.42)
        if 1 <= x < 3 and body:
            cells[x, y, z] = DARK if side < 1 else pick(seam if z in (0, 27) or side > 11 else shades)
        elif 3 <= x < 5 and 3 <= z < 12 and 2.5 < side < 10:
            cells[x, y, z] = BUCKLE if z == 9 and int(side) == 6 and x == 4 else pick(seam if z > 9 else shades)
    return cells


def expedition_pack(color, lids, roll):
    """Larger than any bag() makes: a lid of another colour, two pockets one over the other, one on each side, straps, and
    a roll."""
    wide, high = 44, 60
    cells = np.zeros((24, wide + 18, high + 10), int)
    shades, seam = cloth(*color), ink(*(max(c - 40, 6) for c in color))
    middle = (wide + 18) / 2
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - middle)
        body = (side / (wide / 2)) ** 5 + (abs(z + 0.5 - high / 2) / (high / 2)) ** 6 <= 1
        if body and 1 <= x < 17:
            top = z > 46
            strap = x == 16 and abs(side - 13) < 1.6 or z in (15, 16, 34, 35) and side > 16
            cells[x, y, z] = seam if z in (46, 47) or top and side > wide / 2 - 2 else pick(cloth(*lids)) if top else DARK if strap else pick(shades)
            if x == 16 and z in (43, 44) and abs(side - 13) < 1.6:
                cells[x, y, z] = BUCKLE
        elif 17 <= x < 22 and 2 <= z < 38 and side < 16 and not (x == 21 and (side > 14.5 or z in (2, 37))):
            cells[x, y, z] = seam if z in (20, 21, 37) or side > 14.5 or side < 1 and z > 21 else pick(shades)
        elif 4 <= x < 14 and 3 <= z < 40 and side < wide / 2 + 8 and not (side > wide / 2 + 6.5 and (x in (4, 13) or z in (3, 39))):
            cells[x, y, z] = seam if z in (37, 38) or side > wide / 2 + 6.5 and x in (5, 12) else DARK if z == 32 else pick(shades)
        elif high <= z < high + 9 and side < wide / 2 + 5 and np.hypot(x - 8.5, z + 0.5 - high - 4) < 4.7:
            cells[x, y, z] = DARK if abs(side - 13) < 1.6 else pick(cloth(*roll))
    return cells


def bag(color, size, pocket, roll=None, sides=False, sling=False, lid=False):
    """Round at the corners, with a pocket before it."""
    wide, high = size
    cells = np.zeros((14, wide + 12, high + 10), int)
    shades, seam = cloth(*color), ink(*(max(c - 32, 6) for c in color))
    middle = (wide + 12) / 2
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - middle)
        body = (side / (wide / 2)) ** 5 + (abs(z + 0.5 - high / 2) / (high / 2)) ** 5 <= 1
        if body and 1 <= x < 10:
            top = lid and z > high * 0.76
            cells[x, y, z] = seam if z == int(high * 0.76) or (lid and side > wide / 2 - 1.5) else pick(shades)
            if x == 9 and not top and abs(side - wide * 0.3) < 1.1:
                cells[x, y, z] = DARK
        elif 10 <= x < 13 and 2 <= z < pocket and side < wide * 0.36:
            cells[x, y, z] = seam if z in (pocket - 1, pocket - 4) or side > wide * 0.36 - 1 else pick(shades)
        elif sides and 3 <= x < 8 and 3 <= z < high * 0.5 and side < wide / 2 + 4:
            cells[x, y, z] = seam if z > high * 0.5 - 2 else pick(shades)
        elif roll and 3 <= x < 9 and high <= z < high + 7 and side < wide / 2 + 1:
            if np.hypot(x - 5.5, z + 0.5 - high - 3) < 3.6:
                cells[x, y, z] = DARK if abs(side - wide * 0.3) < 1.1 else pick(cloth(*roll))
        elif sling and 2 <= x < 5 and abs((y + 0.5 - middle) - (z - high / 2) * 0.55) < 1.7 and z > high * 0.6:
            cells[x, y, z] = DARK
        elif not roll and not sling and 3 <= x < 6 and high <= z < high + 3 and side < 4 and (side > 2.4 or z == high + 2):
            cells[x, y, z] = DARK
    return cells


def box(color, size, deep, lock, bands=False):
    """A secured container: its lid is above the seam, with a lock in the middle, and hinges or bands of steel."""
    wide, high = size
    cells = np.zeros((deep + 1, wide, high), int)
    shades, seam = cloth(*color), ink(*(max(c - 40, 6) for c in color))
    lid = high * 2 // 3
    for x, y, z in np.ndindex(*cells.shape):
        side, corner = abs(y + 0.5 - wide / 2), min(y, wide - 1 - y) + min(z, high - 1 - z) + min(x, deep - 1 - x)
        band = bands and (abs(side - wide / 3) < 1.6 or z in (1, high - 2))
        front = x == deep
        if not front and corner >= 1:
            cells[x, y, z] = seam if z == lid else pick(STEEL) if band else pick(shades)
        elif front and side < lock and abs(z - lid) < lock + 1:
            cells[x, y, z] = DARK if side < 1 and lid - 2 < z <= lid else pick(STEEL)
        elif front and band and bands and side < wide / 2 - 1:
            cells[x, y, z] = pick(STEEL)
    return cells


THINGS = {
    "tin": box((150, 52, 44), (12, 20), 6, 1),
    "lockbox": box((70, 92, 120), (26, 24), 12, 3),
    "strongbox": box((92, 98, 92), (38, 26), 18, 4, bands=True),
    "level_ii_insert": plate((92, 104, 128), 1, 2),
    "level_iiia_insert": plate((66, 74, 96), 2, 3),
    "level_iii_plate": plate((104, 100, 82), 3, 4),
    "level_iii_plus_plate": plate((92, 72, 54), 4, 4),
    "level_iv_plate": plate((56, 58, 54), 5, 5),
    "slick_carrier": carrier((64, 68, 70), 11, False, 0, False),
    "assault_carrier": carrier((92, 96, 66), 14, True, 4, True),
    "chest_rig": chest_rig((118, 102, 68)),
    "sling_bag": bag((74, 80, 88), (22, 24), 12, sling=True),
    "day_pack": bag((120, 62, 40), (24, 34), 17),
    "hiking_pack": bag((52, 92, 96), (26, 42), 19, roll=(140, 128, 84), sides=True),
    "rucksack": bag((84, 92, 60), (34, 42), 20, roll=(66, 70, 52), sides=True, lid=True),
    "small_vest": small_vest((104, 98, 78)),
    "expedition_pack": expedition_pack((112, 86, 40), (66, 62, 48), (74, 80, 68)),
}


def save(folder, name, cells):
    chunk = lambda name, body: name + struct.pack("<II", len(body), 0) + body
    at = np.argwhere(cells)
    cells = cells[tuple(slice(low, high + 1) for low, high in zip(at.min(0), at.max(0)))]
    at = np.argwhere(cells)
    body = chunk(b"SIZE", struct.pack("<III", *cells.shape))
    body += chunk(b"XYZI", struct.pack("<I", len(at)) + b"".join(bytes([*map(int, a), int(cells[tuple(a)])]) for a in at))
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in PALETTE).ljust(1024, b"\0"))
    folder.mkdir(parents=True, exist_ok=True)
    whole = b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body
    (folder / f"{name}.vox").write_bytes(whole)
    (folder / f"{name}.points.json").write_text(json.dumps({"size": list(cells.shape), "points": {}}) + "\n")


if __name__ == "__main__":
    for name, cells in THINGS.items():
        if sys.argv[2:] and name not in sys.argv[2:]:
            continue
        save(Path(sys.argv[1]) / "items" / name, name, cells)
