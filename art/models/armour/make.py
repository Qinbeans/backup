"""make.py PACK [NAME...]: plates, what carries them, what armours the limbs, a chest rig and bags, as they lie on their
tiles.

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


def ring(x, side, wide, deep):
    """How far out something is that goes around a body: 1 is on its outside."""
    return (abs(x + 0.5 - DEEP / 2) / (deep / 2)) ** 2.6 + (side / wide) ** 2.6


# How deep there is room for a body in what is worn around it.
DEEP = 24


def carrier(color, wide, webbing, pouches, sides):
    """One panel in front and one behind, bent around whoever wears it, straps over the shoulders, a band around the
    sides, and what hangs before it. It looks to x."""
    cells = np.zeros((DEEP + 4, 40, 44), int)
    shades, web = cloth(*color), cloth(*(max(c - 20, 8) for c in color))
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - 20)
        half = wide - max(0, z - 26) * 0.5
        is_front = x >= DEEP / 2
        out = ring(x, side, wide + 5, DEEP - 2) <= 1
        thick = out and ring(x, side, wide + 2, DEEP - 8) > 1
        across = (y - (20 - pouches * 4)) / 8
        if thick and 4 <= z < 34 and side < half:
            cells[x, y, z] = DARK if side > half - 1 else pick(shades)
            rows = webbing and z in range(18, 32, 4) and side < half - 2 and ring(x, side, wide + 4, DEEP - 4) > 1
            if rows:
                cells[x, y, z] = pick(web)
        elif thick and (6 <= z < 18 if sides else 9 <= z < 13) and ring(x, side, wide + 3.4, DEEP - 5) > 1:
            cells[x, y, z] = pick(web) if not sides or z in (9, 14) else pick(shades)
        elif abs(side - 7.5) < 2.4 and 32 <= z < 44:
            # Up from the panel, over the shoulder, and down behind.
            over = (abs(x + 0.5 - DEEP / 2) / (DEEP / 2 - 2)) ** 2.4 + (max(0, z - 30) / 13.5) ** 2.4
            if over <= 1 < over * 1.75:
                cells[x, y, z] = BUCKLE if is_front and z in (35, 36) else pick(web)
        elif is_front and pouches and not out and 4 <= z < 17 and ring(x - 3, side, wide + 5, DEEP - 2) <= 1:
            if 0 <= across < pouches and 0.08 < across % 1 < 0.92 and side < wide + 1:
                cells[x, y, z] = DARK if z == 12 else pick(web if z > 12 else shades)
    return cells


def chest_rig(color):
    """Only pouches, on straps that cross behind."""
    cells = np.zeros((DEEP + 4, 40, 36), int)
    shades, web = cloth(*color), cloth(*(c - 22 for c in color))
    for x, y, z in np.ndindex(*cells.shape):
        across, is_front = y + 0.5 - 20, x >= DEEP / 2
        side = abs(across)
        out = ring(x, side, 18.5, DEEP - 2)
        shell = out <= 1 < ring(x, side, 16.8, DEEP - 6)
        over = (abs(x + 0.5 - DEEP / 2) / (DEEP / 2 - 1.5)) ** 2.4 + (max(0, z - 20) / 15) ** 2.4
        if is_front and shell and 2 <= z < 17 and side < 17:
            cells[x, y, z] = pick(web)
        elif is_front and 1 < out and ring(x - 4, side, 18.5, DEEP - 2) <= 1 and 2 <= z < 17 and side < 16.5 and y % 9 not in (0, 1):
            cells[x, y, z] = DARK if z == 11 else pick(web if z > 11 else shades)
            if z == 9 and y % 9 in (4, 5) and ring(x - 3, side, 18.5, DEEP - 2) > 1:
                cells[x, y, z] = BUCKLE
        elif shell and 6 <= z < 10:
            cells[x, y, z] = pick(web)                                # around the back
        elif is_front and z >= 17 and abs(side - 9) < 1.8 and over <= 1 < over * 1.5:
            cells[x, y, z] = BUCKLE if z in (22, 23) else pick(web)
        elif not is_front and 10 <= z and over <= 1 < over * 1.5 and abs(side - abs(z - 21) * 0.68) < 1.8:
            cells[x, y, z] = pick(web)
    return cells


def small_vest(color):
    """An old fisherman's vest, cut short, with a pocket on each side."""
    cells = np.zeros((DEEP + 2, 28, 28), int)
    shades, seam = cloth(*color), cloth(*(c - 26 for c in color))
    for x, y, z in np.ndindex(*cells.shape):
        side, is_front = abs(y + 0.5 - 14), x >= DEEP / 2
        out = ring(x, side, 13, DEEP - 6)
        shell = out <= 1 < ring(x, side, 11.4, DEEP - 9.5)
        # Cut out for the neck and the arms.
        cut = z >= 14 and side > 9.6 or z >= 18 and side < (z - 16) * (0.42 if is_front else 0.2)
        if shell and not cut:
            cells[x, y, z] = DARK if side < 1 and is_front else pick(seam if z in (0, 27) or z >= 14 and side > 8.6 else shades)
        elif z >= 26 and out <= 1 and 4.6 < side <= 9.6:
            cells[x, y, z] = pick(seam)                               # over the shoulders
        elif is_front and out > 1 and ring(x - 2, side, 13, DEEP - 6) <= 1 and 3 <= z < 12 and 2.5 < side < 10:
            is_outside = ring(x - 1, side, 13, DEEP - 6) > 1
            cells[x, y, z] = BUCKLE if z == 9 and int(side) == 6 and is_outside else pick(seam if z > 9 else shades)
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


def assault_vest(color):
    """Thick all around, with wide shoulders, a collar, a plate in front and behind, and three pouches."""
    cells = np.zeros((DEEP + 6, 46, 52), int)
    shades, web, seam = cloth(*color), cloth(*(c - 18 for c in color)), ink(*(c - 32 for c in color))
    for x, y, z in np.ndindex(*cells.shape):
        side, is_front = abs(y + 0.5 - 23), x >= DEEP / 2
        about = lambda more: ring(x, side, 20 + more, DEEP - 2 + 2 * more)
        cut = max(0, z - 26) * 0.42
        over = (abs(x + 0.5 - DEEP / 2) / (DEEP / 2)) ** 2.6 + (max(0, z - 30) / 14.5) ** 2.6
        neck = np.hypot((x + 0.5 - DEEP / 2) / 8.4, side / 9.4)
        if 2 <= z < 34 and about(0) <= 1 < about(-4) and side < (22 if z < 22 else 18 - cut):
            cells[x, y, z] = seam if z in (2, 12, 21) and side > 15 or abs(side - 16 + cut) < 0.8 and z > 21 else pick(shades)
        elif 5 <= z < 33 and about(0) > 1 and about(1.6) <= 1 and side < 14 - cut:
            # The pockets that the plates are in.
            edge = z in (5, 32) or side > 12.8 - cut
            cells[x, y, z] = seam if edge else pick(web if z in (19, 20, 24, 25, 29) else shades)
        elif is_front and 4 <= z < 18 and about(1.6) > 1 and ring(x - 4, side, 21, DEEP) <= 1 and side < 14 and (y - 9) % 10 < 8:
            cells[x, y, z] = DARK if z == 13 else pick(web if z > 13 else shades)
        elif 32 <= z < 46 and 5 < side < 15 and over <= 1 < over * 1.6:
            cells[x, y, z] = seam if side > 13.8 else BUCKLE if is_front and z in (35, 36) and side < 12 else pick(shades)
        elif (38 if is_front else 32) <= z < 50 and 0.78 < neck <= 1 and not (is_front and side < 4.5 + (z - 38) * 0.2):
            cells[x, y, z] = seam if z in (40, 49) else pick(shades)
    return cells


# As what somebody wears of them, in ../limb_armour.py.
PADDED, PADDED_SEAM, PADDED_WEB = (72, 76, 66), (47, 50, 43), (58, 60, 50)
STIFF, STIFF_EDGE = (86, 90, 80), (56, 60, 52)


def sleeves(plates):
    """A pair, side by side: from the shoulder to above the elbow, closed by a strap."""
    cells = np.zeros((18, 50, 34), int)
    shades, web, stiff = cloth(*PADDED), cloth(*PADDED_WEB), cloth(*STIFF)
    seam, edge = ink(*PADDED_SEAM), ink(*STIFF_EDGE)
    for x, y, z in np.ndindex(*cells.shape):
        out = abs(y + 0.5 - 25) - 13 - z * 0.06                       # from the middle of each, away from the other
        wide = 8.0 + z * 0.06 - max(0, z - 25) ** 1.5 * (0.10 if out > 0 else 0.32)
        if wide <= 0 or z >= 32:
            continue
        pad = (abs(out) / wide) ** 2.6 + (abs(x + 0.5 - 6) / 5.5) ** 2.6
        if pad <= 1 and z < 30:
            hollow = z < 3 and (abs(out) / (wide - 1.8)) ** 2.6 + (abs(x + 0.5 - 6) / 3.6) ** 2.6 <= 1
            strap = 5 <= z < 9
            cells[x, y, z] = 0 if hollow else pick(web) if strap else seam if z in (0, 13, 19, 25) else pick(shades)
        elif 5 <= z < 9 and x > 6 and abs(out) < 2.6 and (abs(x + 0.5 - 6) / 6.8) <= 1:
            cells[x, y, z] = BUCKLE
        elif plates and x >= 6 and z >= 11:
            # Two plates, the upper one over the lower one.
            upper = z >= 20
            more = 2.0 if upper else 0.9
            if (abs(out) / (wide + 1.2)) ** 3 + ((x + 0.5 - 6) / (5.6 + more)) ** 3 <= 1:
                rim = z in (11, 20, 31) or abs(out) > wide - 0.6
                rivet = z in (14, 23) and 4.4 < abs(out) < 5.6
                cells[x, y, z] = pick(STEEL) if rivet else edge if rim else pick(stiff)
    return cells


def skirt(plates):
    """A belt, with a flap in the middle and a panel for each thigh, spread out flat."""
    cells = np.zeros((12, 56, 40), int)
    shades, web, stiff = cloth(*PADDED), cloth(*PADDED_WEB), cloth(*STIFF)
    seam, edge = ink(*PADDED_SEAM), ink(*STIFF_EDGE)
    thick = 5 if plates else 3
    for x, y, z in np.ndindex(*cells.shape):
        side = abs(y + 0.5 - 28)
        if 33 <= z < 38 and side < 24 and 1 <= x < 4:
            cells[x, y, z] = pick(web)
            continue
        if 32 <= z < 39 and side < 3.4 and 4 <= x < 6:
            cells[x, y, z] = BUCKLE if side > 1.6 or z in (32, 38) else pick(web)
            continue
        # How far it is to the edge of the flap, and to that of the panel, which hangs outwards.
        half = 8.2 - max(0, 11 - z) * 0.62
        flap = min(half - side, z - 1.5)
        off = side - 17.2 - (33 - z) * 0.10
        panel = min(8.0 - abs(off), z - 6.5, 12.5 - abs(off) - max(0, 10 - z) * 1.2)
        for inside, begins, low, high, middle in ((flap, 2, 2, 33, side), (panel, 1, 7, 33, abs(off))):
            if inside <= 0 or not low <= z < high:
                continue
            if begins <= x < begins + thick:
                cells[x, y, z] = seam if inside < 1 or z in (19, 26) and not plates or not plates and middle < 0.6 and z < 19 else pick(shades)
            elif plates and begins + thick <= x < begins + thick + 2 and inside > 2 and z < 30:
                rim = inside < 3 or z == 29 or low == 7 and z in (17, 18)
                cells[x, y, z] = pick(STEEL) if z in (26, 12) and abs(middle - 3.5) < 0.6 else edge if rim else pick(stiff)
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
    "solenya_vest": assault_vest((66, 86, 48)),
    "soft_sleeves": sleeves(False),
    "heavy_sleeves": sleeves(True),
    "soft_skirt": skirt(False),
    "heavy_skirt": skirt(True),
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
