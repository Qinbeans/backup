"""make.py PACK: magazines and rounds as they lie in the stash. These are still pictures, one voxel for each
pixel on a tile, drawn so that the number of rounds has room at the foot,
and darker than they look, because the light in the menu is strong. The magazines that one sees in
the hands are pieces of the guns.

`round` is one round by itself, to be turned around when it is looked at closely. It lies along +y,
nose ahead, and its voxels are 0.7 mm for shells and 0.5 mm for all others."""
import json
import math
import struct
import sys
from pathlib import Path

DEEP = 2
BRASS, SHINE = (150, 108, 36), (196, 156, 72)
STEEL, EDGE, LIP = (20, 23, 28), (36, 41, 48), (78, 84, 90)
RUST = (110, 48, 24)
CARD, CARD_EDGE = (22, 18, 12), (44, 36, 24)
ROUNDS = {"9mm": (120, 58, 30), "9mm_hollow_point": (226, 104, 14), "9mm_armour_piercing": (190, 22, 20), "9mm_subsonic": (112, 60, 190)}
RIFLE = {"5_56": (120, 58, 30), "5_56_green_tip": (46, 128, 44), "5_56_armour_piercing": (190, 22, 20), "5_56_open_tip": (226, 104, 14)}
SHORT_RIFLE = {"300_blk": (150, 78, 40), "300_blk_copper": (198, 74, 52), "300_blk_subsonic": (112, 60, 190)}
LONG_RIFLE = {
    "6_8_spicy": (150, 78, 40), "6_8_spicy_hybrid": (190, 40, 20),
    "7_62": (120, 58, 30), "7_62_match": (226, 104, 14), "7_62_armour_piercing": (190, 22, 20), "7_62_subsonic": (112, 60, 190)}
NEW_RIFLE = {
    "9x39": (120, 58, 30), "9x39_armour_piercing": (190, 22, 20), "7_62x39": (150, 78, 40), "7_62x39_armour_piercing": (190, 22, 20),
    "5_45x39": (120, 58, 30), "5_45x39_armour_piercing": (190, 22, 20), "8_6_blk_subsonic": (112, 60, 190), "8_6_blk_copper": (198, 74, 52)}
SHELLS = {"00_buck": (160, 28, 18), "no_4_buck": (44, 112, 40), "slug": (170, 132, 24), "flechette": (36, 62, 170)}


def bright(color, by):
    return tuple(min(255, int(c * by)) for c in color)


def save(folder, rows, colors, points=None):
    """`rows` from the top down, seen from the side, with a letter for each voxel."""
    wide, high = len(rows[0]), len(rows)
    assert all(len(row) == wide for row in rows), rows
    cells = {(x, y, high - 1 - down): colors[c] for down, row in enumerate(rows) for y, c in enumerate(row) if c != "." for x in range(DEEP)}
    write(folder, (DEEP, wide, high), cells, points, colors.values())


def write(folder, size, cells, points=None, colors=()):
    """`cells` is a colour for each place. `colors` come first in the palette."""
    palette = list(dict.fromkeys([*colors, *cells.values()]))
    assert len(palette) < 256
    number = {color: i + 1 for i, color in enumerate(palette)}
    cells = [(*at, number[color]) for at, color in cells.items()]
    chunk = lambda name, data: name + struct.pack("<II", len(data), 0) + data
    body = chunk(b"SIZE", struct.pack("<III", *size)) + chunk(b"XYZI", struct.pack("<I", len(cells)) + b"".join(map(bytes, cells)))
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in palette).ljust(1024, b"\0"))
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{folder.name}.vox").write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)
    (folder / f"{folder.name}.points.json").write_text(json.dumps({"size": list(size), "points": points or {}}) + "\n")


def magazine(high, bend):
    """Two free rows for the round on top, its lips, and a foot. `bend` is how many rows lean ahead."""
    rows = ["." * 9] * 2
    for row in range(high - 3):
        body = "llllLLL" if row == 0 else "esssssE" if row % 4 or high < 12 else "eSSSSSE"
        rows.append(".." + body if row < bend else "." + body + ".")
    return rows + ["eeeeeeeee"]


def wide_magazine(high=22):
    """For shells: as wide as the tile, with ribs, and leaning ahead towards the foot."""
    rows = ["." * 9] * 2 + [".lllLLLL."]
    for row in range(high - 4):
        body = "eSSSSSE" if row % 3 == 2 else "esssssE"
        rows.append("." + body + "." if row < (high - 4) / 2 else body + "..")
    return rows + ["eeeeeeee."]


def drum(high):
    """Seen from the front, as it is round only there: a stem with the round on top, and the drum below it."""
    wide, half = 22, min(10.5, (high - 7) / 2)
    rows, middle = [], high - 0.5 - half
    for y in range(high):
        row = ""
        for x in range(wide):
            away, turn = math.hypot(x + 0.5 - wide / 2, y + 0.5 - middle), math.atan2(y + 0.5 - middle, x + 0.5 - wide / 2)
            stem = 7 <= x < 15 and 2 <= y < middle
            if away <= half:
                row += "e" if away > half - 1.6 or away < 2.4 else "S" if abs(math.sin(turn * 3)) < 0.25 else "s"
            elif stem:
                row += ("l" if x < 12 else "L") if y == 2 else "e" if x == 7 else "E" if x == 14 else "s"
            else:
                row += "."
        rows.append(row)
    return rows


def turned(across, length, radius, color):
    """Something round around +y. `radius(y)` is in voxels and `color(y, share, angle)` for a place that far
    out, from 0 to 1. Only what can be seen is kept: a shell full of voxels would be a large file."""
    middle, solid = across / 2, {}
    for y in range(length):
        inner, outer = radius(y)
        for x in range(across):
            for z in range(across):
                dx, dz = x + 0.5 - middle, z + 0.5 - middle
                away = math.hypot(dx, dz)
                if inner <= away <= outer:
                    solid[x, y, z] = color(y, away / outer, math.atan2(dz, dx))
    sides = ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))
    return {at: c for at, c in solid.items() if any(tuple(a + b for a, b in zip(at, side)) not in solid for side in sides)}


COPPER, LEAD, NICKEL, CASE = (188, 108, 62), (92, 96, 104), (188, 186, 176), (206, 160, 70)
# How long the bullet sticks out, how pointed it is, whether it is open at the nose, and its colours.
BULLETS = {
    "9mm": (20, 2.2, False, COPPER, COPPER),
    "9mm_hollow_point": (18, 2.6, True, COPPER, (226, 120, 30)),
    "9mm_armour_piercing": (21, 1.45, False, (70, 74, 82), (196, 34, 28)),
    "9mm_subsonic": (23, 3.4, False, (122, 78, 176), (122, 78, 176)),
}


# How long the bullet sticks out, how wide its nose ends, and its colours: the jacket, and the tip for so many voxels.
RIFLE_BULLETS = {
    "5_56": (25, 0.7, COPPER, COPPER, 0),
    "5_56_green_tip": (25, 0.7, COPPER, (52, 138, 56), 9),
    "5_56_armour_piercing": (25, 0.6, (70, 74, 82), (196, 34, 28), 9),
    "5_56_open_tip": (26, 1.6, COPPER, (226, 120, 30), 6),
    "300_blk": (40, 0.8, COPPER, COPPER, 0),
    "300_blk_copper": (43, 1.3, (202, 96, 58), (38, 92, 168), 8),
    "300_blk_subsonic": (45, 2.4, (122, 78, 176), (122, 78, 176), 0),
    "6_8_spicy": (40, 0.8, COPPER, COPPER, 0),
    "6_8_spicy_hybrid": (42, 0.7, COPPER, (176, 48, 32), 12),
    "9x39": (35, 1.6, COPPER, COPPER, 0),
    "9x39_armour_piercing": (35, 1.0, COPPER, (52, 54, 62), 12),
    "7_62x39": (35, 0.9, COPPER, COPPER, 0),
    "7_62x39_armour_piercing": (35, 0.8, COPPER, (28, 28, 32), 9),
    "5_45x39": (35, 0.6, COPPER, COPPER, 0),
    "5_45x39_armour_piercing": (35, 0.5, COPPER, (28, 28, 32), 9),
    "8_6_blk_subsonic": (58, 2.4, (122, 78, 176), (122, 78, 176), 0),
    "8_6_blk_copper": (52, 1.5, (202, 96, 58), (38, 92, 168), 8),
    "7_62": (38, 0.8, COPPER, COPPER, 0),
    "7_62_match": (40, 1.5, COPPER, (226, 120, 30), 5),
    "7_62_armour_piercing": (39, 0.7, (70, 74, 82), (196, 34, 28), 10),
    "7_62_subsonic": (42, 2.4, (122, 78, 176), (122, 78, 176), 0),
}
# How long the brass is, where its shoulder begins and ends, how wide its neck is, and how wide the bullet.
RIFLE_CASES = {
    "9x39": (77, 60, 66, 10.2, 9.2), "7_62x39": (77, 61, 67, 8.6, 7.9), "5_45x39": (79, 63, 69, 6.3, 5.6), "8_6_blk": (86, 70, 74, 9.4, 8.6),
    "5_56": (90, 70, 77, 6.4, 5.4), "300_blk": (70, 56, 60, 8.5, 7.7), "6_8": (102, 80, 86, 7.9, 7.0), "7_62": (102, 78, 86, 8.7, 7.8)}
# How wide the foot of each is and the rest of its case, and how wide a square both fit into.
RIFLE_FEET = {
    "9x39": (11.3, 11.3, 24), "7_62x39": (11.3, 11.3, 24), "5_45x39": (10.0, 10.0, 22), "8_6_blk": (12.0, 11.9, 24),
    "5_56": (9.6, 9.4, 20), "300_blk": (9.6, 9.4, 20), "6_8": (12.0, 11.9, 24), "7_62": (12.0, 11.9, 24)}
STEEL_FOOT = 24                                                       # of a hybrid case, the lower part of which is not brass


def grain(color, *at):
    """A little uneven, always the same way."""
    return bright(color, 0.94 + 0.04 * (hash(at) % 4))


def nine(name):
    """19 mm of brass and a bullet."""
    out, blunt, is_open, jacket, tip = BULLETS[name]
    case, rim, nose = 38, 9.9, 9.0

    def radius(y):
        if y < 2:
            return 0, rim
        if y < 4:
            return 0, rim - 1.6  # the groove for the extractor
        if y < case:
            return 0, rim - 0.4 * y / case
        along = (y - case + 0.5) / out
        outer = nose * (1 - along**blunt) ** (1 / blunt) if along < 1 else 0
        outer = max(outer, 3.4 if is_open else 1.5)
        return (2.3 if is_open and y >= case + out - 7 else 0), outer

    def color(y, share, angle):
        if y == 0:
            if share < 0.44:
                return bright(NICKEL, 0.6) if share > 0.36 else NICKEL
            return CASE if share < 0.93 else bright(CASE, 0.8)
        if y < case:
            return grain(bright(CASE, 0.72 if y in (2, 3) else 1.0 if y < case - 2 else 0.85), y // 3, round(angle * 2))
        if is_open and y >= case + out - 7 and share < 0.8:
            return LEAD
        return grain(tip if y >= case + out - 6 else jacket, y // 2, round(angle * 2))

    return (20, case + out, 20), turned(20, case + out, radius, color)


def rifle(name):
    """Brass with a shoulder and a neck, from 35 to 51 mm of it, and a long pointed bullet."""
    out, end, jacket, tip, tipped = RIFLE_BULLETS[name]
    kind = next(kind for kind in RIFLE_CASES if name.startswith(kind))
    case, shoulder, narrow, neck, wide = RIFLE_CASES[kind]
    rim, body, across = RIFLE_FEET[kind]
    foot = STEEL_FOOT if name.endswith("hybrid") else 0

    def radius(y):
        if y < 3:
            return 0, rim
        if y < 6:
            return 0, rim - 1.8  # the groove for the extractor
        if y < shoulder:
            return 0, body - 0.4 * y / shoulder
        if y < narrow:
            return 0, body - 0.4 - (body - 0.4 - neck) * (y - shoulder) / (narrow - shoulder)
        if y < case:
            return 0, neck
        along = (y - case + 0.5) / out
        return (0.8 if name.endswith(("open_tip", "match")) and along > 0.8 else 0), end + (wide - end) * (1 - along**(2.6 if name.endswith("subsonic") else 1.7))

    def color(y, share, angle):
        if y == 0:
            if share < 0.46:
                return bright(NICKEL, 0.6) if share > 0.38 else NICKEL
            base = (128, 134, 142) if foot else CASE
            return base if share < 0.93 else bright(base, 0.8)
        if y < foot:
            return grain(bright((128, 134, 142), 0.7 if y in (3, 4, 5) or y == foot - 1 else 1.0), y // 4, round(angle * 2))
        if y < case:
            by = 0.72 if y in (3, 4, 5) else 0.86 if shoulder - 2 <= y <= narrow else 0.8 if y == case - 1 else 1.0
            return grain(bright(CASE, by), y // 4, round(angle * 2))
        return grain(tip if y >= case + out - tipped else jacket, y // 2, round(angle * 2))

    return (across, case + out, across), turned(across, case + out, radius, color)


def shell(name, hull):
    """A brass head, ribbed plastic, and folded shut. A slug looks out of a rolled edge."""
    across, length, head, wide = 32, 100, 15 if name != "slug" else 22, 14.6

    def radius(y):
        if y < 2:
            return 0, 15.9
        if y < head:
            return 0, wide + 0.4
        if name == "slug" and y >= length - 6:
            return (0 if y < length - 4 else 12.2), wide - (y >= length - 2) * 0.8
        # The folds sink in towards the middle.
        return (0 if y < length - 3 else 3.0 + 3.2 * (y - length + 3)), wide - max(0, y - length + 4) * 0.6

    def color(y, share, angle):
        if y == 0:
            if share < 0.36:
                return bright(NICKEL, 0.55) if share > 0.29 else NICKEL
            return CASE if share < 0.92 else bright(CASE, 0.8)
        if y < head:
            return grain(bright(CASE, 0.75 if y == 2 or y == head - 1 else 1.0), y // 3, round(angle * 3))
        if y >= length - 5 and share < 0.84:
            if name == "slug":
                return bright(LEAD, 1.15 if share < 0.3 else 0.9)
            return bright(hull, 0.55 if abs(math.sin(angle * 4)) < 0.3 else 1.1)
        # What is in it is printed around it, as three bands.
        if 52 <= y < 66 and (y - 52) % 5 < 2:
            return (206, 200, 178)
        ribs = 1.0 if round(angle * 24 / math.pi) % 2 else 0.84
        return bright(hull, ribs * 1.25)

    return (across, length, across), turned(across, length, radius, color)


def main(pack):
    steel = {"s": STEEL, "S": bright(STEEL, 0.8), "e": EDGE, "E": bright(EDGE, 0.7), "l": LIP, "L": bright(LIP, 0.8)}
    # Some are of a plastic that is as brown as rust.
    rust = steel | dict(zip("sSeE", (RUST, bright(RUST, 0.8), bright(RUST, 1.35), bright(RUST, 0.7))))
    for name, high, bend in (("g9_magazine", 9, 0), ("smg9_magazine", 22, 8), ("stanag_magazine", 20, 10), ("mk7_magazine", 21, 4), ("huntx_magazine", 13, 0),
                             ("k47_magazine", 21, 13), ("k74_magazine", 21, 10), ("k9_magazine", 15, 6),
                             ("shaft_magazine", 20, 4), ("threadcutter_magazine", 9, 0), ("shaft_30_round_magazine", 22, 12), ("thunderstorm_magazine", 20, 0)):
        # The round lies on the lips, its middle over theirs.
        middle = 5.5 if bend else 4.5
        save(pack / "magazines" / name / "tile", magazine(high, bend), rust if name.startswith("k74") else steel, {"round": [1, middle, high - 2]})
    save(pack / "magazines" / "saba_magazine" / "tile", wide_magazine(), steel, {"round": [1, 4.5, 20]})
    # The sizes beside those.
    for name, high, bend in (("g9_17_round", 9, 0), ("g9_33_round", 22, 0), ("smg9_15_round", 9, 0), ("stanag_20_round", 9, 0),
                             ("stanag_40_round", 35, 16), ("mk7_25_round", 22, 8),
                             ("k47_20_round", 9, 0), ("k47_40_round", 35, 24), ("k74_20_round", 9, 0), ("k74_45_round", 35, 18)):
        save(pack / "magazines" / f"{name}_magazine" / "tile", magazine(high, bend), rust if name.startswith("k74") else steel, {"round": [1, 5.5 if bend else 4.5, high - 2]})
    for name, high in (("saba_5_round", 9), ("saba_10_round", 35)):
        save(pack / "magazines" / f"{name}_magazine" / "tile", wide_magazine(high), steel, {"round": [1, 4.5, high - 2]})
    for name, high in (("g9", 22), ("smg9", 22), ("stanag", 35), ("mk7", 35), ("saba", 35), ("k47", 35)):
        save(pack / "magazines" / f"{name}_drum_magazine" / "tile", drum(high), steel, {"round": [1, 11, high - 2]})
    for name, tip in (ROUNDS | RIFLE | SHORT_RIFLE | LONG_RIFLE | NEW_RIFLE).items():
        colors = {"t": tip, "T": bright(tip, 1.3), "b": BRASS, "B": SHINE, "c": CARD, "C": CARD_EDGE}
        # Rifle rounds stand higher in their box, and the one on a magazine is longer and thinner.
        is_long = name in RIFLE | SHORT_RIFLE | LONG_RIFLE | NEW_RIFLE
        rows = ["T.T.T.T.T", *(["t.t.t.t.t"] * (1 + is_long)), "B.B.B.B.B", "CCCCCCCCC", *["CcccccccC"] * (4 - is_long), "CCCCCCCCC"]
        save(pack / "ammo" / name / "tile", rows, colors)
        save(pack / "ammo" / name / "tile_round", ["BBBB....", "bbbbbttt"] if is_long else ["BBBBTT.", "bbbbttt"], colors, {"round": [1, 4 if is_long else 3.5, 0]})
        write(pack / "ammo" / name / "round", *(rifle if is_long else nine)(name))
    for name, hull in SHELLS.items():
        colors = {"h": hull, "H": bright(hull, 1.35), "d": bright(hull, 0.65), "c": CARD, "C": CARD_EDGE}
        save(pack / "ammo" / name / "tile", ["HHhd.HHhd", *["Hhhd.Hhhd"] * 2, "CCCCCCCCC", *["CcccccccC"] * 4, "CCCCCCCCC"], colors)
        colors |= {"b": BRASS, "B": SHINE}
        save(pack / "ammo" / name / "tile_round", ["BBHHHHHH", "bbhhhhhh"], colors, {"round": [1, 4, 0]})
        write(pack / "ammo" / name / "round", *shell(name, hull))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
