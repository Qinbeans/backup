"""make.py PACK: rounds as they lie in the stash. These are still pictures, one voxel for each
pixel on a tile. `tile` is one of them on its side, at the top: the game writes below it what they are and how many.
They are longer or fatter as the real ones are,
and darker than they look, because the light in the menu is strong. Those of magazines are made
by ../magazines/tiles.py. `tile_round` lies in the mouth of one that is seen from the side, and `tile_end` is
the same from the front, for drums. Their point `round` is at the back of the lowest row, or in its middle.
How large they are goes with the magazines that they are for: as long as there is room between the lips.

`round` is one round by itself, to be turned around when it is looked at closely. It lies along +y,
nose ahead, and its voxels are 0.7 mm for shells and 0.5 mm for all others."""
import json
import math
import struct
import sys
from pathlib import Path

DEEP = 2
BRASS, SHINE = (150, 108, 36), (196, 156, 72)
# On the tile of loose ones, nose to the right: with a neck, with a short case, thick and subsonic, or for a pistol.
NECKED = ["BbBBbTT..", "BbBBBTTTT", "bdbb....."]
STUBBY = ["BbBbTT...", "BbBBTTTTT", "bdb......"]
THICK = ["BbBBTTT..", "BbBBTTTTT", "bdbbttt.."]
PISTOL = [".BbBBTT..", ".BbBBTTT.", ".bdbbtt.."]
SHELL = ["BBHHHHHHH", "BBHHHHHHh", "bbhhhhhhd"]
GRENADE = ["BBHHHaT..", "BBHHHaTTT", "bbhhhat.."]
# Below it there is room for the two small lines. All of it is nine pixels wide and high, as what is on one tile is.
BELOW = ["." * 9] * 6
# What bullets are made of. The kinds are written on their boxes, so none has a colour only to be told by.
COPPER, LIGHT, DARK, LEAD = (128, 64, 34), (146, 76, 42), (96, 50, 30), (112, 104, 92)
BLACK, STEEL, GREEN = (52, 52, 58), (84, 88, 94), (58, 84, 50)
ROUNDS = {"9mm": COPPER, "9mm_hollow_point": LIGHT, "9mm_armour_piercing": BLACK, "9mm_subsonic": DARK, "9mm_wl": LEAD, "9mm_solenya": COPPER, "9mm_solenya_light": STEEL}
RIFLE = {"5_56": COPPER, "5_56_green_tip": GREEN, "5_56_armour_piercing": BLACK, "5_56_open_tip": LIGHT, "5_56_tracer": LIGHT}
SHORT_RIFLE = {"300_blk": COPPER, "300_blk_copper": LIGHT, "300_blk_subsonic": DARK}
LONG_RIFLE = {
    "6_8_spicy": COPPER, "6_8_spicy_hybrid": STEEL,
    "7_62": COPPER, "7_62_match": LIGHT, "7_62_armour_piercing": BLACK, "7_62_subsonic": DARK, "7_62_tracer": LIGHT}
NEW_RIFLE = {
    "9x39": COPPER, "9x39_armour_piercing": BLACK,
    "9x39_heavy": DARK, "9x39_sniper": COPPER, "9x39_hardened": STEEL, "7_62x39": COPPER, "7_62x39_armour_piercing": BLACK,
    "5_45x39": COPPER, "5_45x39_armour_piercing": BLACK, "8_6_blk_subsonic": DARK, "8_6_blk_copper": LIGHT,
    "5_45x39_tracer": GREEN, "7_62x39_tracer": GREEN,
    "5_45x39_hollow_point": LIGHT, "5_45x39_subsonic": DARK, "7_62x39_hollow_point": LIGHT, "7_62x39_subsonic": DARK,
    "5_45x39_hardened": STEEL, "7_62x39_hardened": STEEL}
SHELLS = {"00_buck": (160, 28, 18), "no_4_buck": (44, 112, 40), "slug": (170, 132, 24), "flechette": (36, 62, 170)}


# Those of launchers: what flies, the band around it and its tip, and whether it is long in front.
BIG = {
    "40mm_he": ((150, 118, 40), (60, 64, 58), (190, 150, 50)), "40mm_dual": ((70, 82, 52), (196, 160, 60), (190, 150, 50)), "40mm_buckshot": ((40, 42, 46), (180, 176, 160), (40, 42, 46)),
    "35mm_he": ((64, 74, 50), (196, 160, 60), (190, 150, 50)), "35mm_armour_piercing": ((38, 40, 44), (176, 36, 30), (60, 62, 68)), "35mm_splinter": ((110, 118, 124), (60, 90, 150), (150, 152, 150))}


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
    "9mm_solenya": (21, 1.7, False, COPPER, (52, 54, 62)),
    "9mm_solenya_light": (21, 1.35, False, (70, 74, 82), (72, 100, 176)),
    "9mm_wl": (16, 3.4, True, (202, 96, 58), (222, 186, 44)),
}


# How long the bullet sticks out, how wide its nose ends, and its colours: the jacket, and the tip for so many voxels.
RIFLE_BULLETS = {
    "5_56": (25, 0.7, COPPER, COPPER, 0),
    "5_56_green_tip": (25, 0.7, COPPER, (52, 138, 56), 9),
    "5_56_armour_piercing": (25, 0.6, (70, 74, 82), (196, 34, 28), 9),
    "5_56_open_tip": (26, 1.6, COPPER, (226, 120, 30), 6),
    "5_56_tracer": (26, 0.7, COPPER, (236, 84, 34), 11),
    "300_blk": (40, 0.8, COPPER, COPPER, 0),
    "300_blk_copper": (43, 1.3, (202, 96, 58), (38, 92, 168), 8),
    "300_blk_subsonic": (45, 2.4, (122, 78, 176), (122, 78, 176), 0),
    "6_8_spicy": (40, 0.8, COPPER, COPPER, 0),
    "6_8_spicy_hybrid": (42, 0.7, COPPER, (176, 48, 32), 12),
    "9x39": (35, 1.6, COPPER, COPPER, 0),
    "9x39_armour_piercing": (35, 1.0, COPPER, (52, 54, 62), 12),
    "9x39_heavy": (35, 2.2, COPPER, COPPER, 0),
    "9x39_sniper": (35, 1.1, COPPER, (52, 138, 56), 8),
    "9x39_hardened": (35, 0.8, (70, 74, 82), (72, 100, 176), 12),
    "7_62x39": (35, 0.9, COPPER, COPPER, 0),
    "7_62x39_armour_piercing": (35, 0.8, COPPER, (28, 28, 32), 9),
    "5_45x39": (35, 0.6, COPPER, COPPER, 0),
    "5_45x39_tracer": (36, 0.6, COPPER, (58, 150, 62), 11),
    "7_62x39_tracer": (36, 0.9, COPPER, (58, 150, 62), 12),
    "5_45x39_armour_piercing": (35, 0.5, COPPER, (28, 28, 32), 9),
    "5_45x39_hardened": (36, 0.5, (70, 74, 82), (72, 100, 176), 10),
    "7_62x39_hardened": (36, 0.8, (70, 74, 82), (72, 100, 176), 10),
    "5_45x39_hollow_point": (33, 1.2, COPPER, (226, 120, 30), 6),
    "5_45x39_subsonic": (38, 1.6, (122, 78, 176), (122, 78, 176), 0),
    "7_62x39_hollow_point": (33, 1.6, COPPER, (226, 120, 30), 6),
    "7_62x39_subsonic": (40, 2.2, (122, 78, 176), (122, 78, 176), 0),
    "8_6_blk_subsonic": (58, 2.4, (122, 78, 176), (122, 78, 176), 0),
    "8_6_blk_copper": (52, 1.5, (202, 96, 58), (38, 92, 168), 8),
    "7_62": (38, 0.8, COPPER, COPPER, 0),
    "7_62_match": (40, 1.5, COPPER, (226, 120, 30), 5),
    "7_62_armour_piercing": (39, 0.7, (70, 74, 82), (196, 34, 28), 10),
    "7_62_tracer": (39, 0.8, COPPER, (236, 84, 34), 13),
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
        return (0.8 if name.endswith(("open_tip", "match", "hollow_point")) and along > 0.8 else 0), end + (wide - end) * (1 - along**(2.6 if name.endswith("subsonic") else 1.7))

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


def big(name, flies=False):
    """As thick as a wrist. Its voxels are 1 mm, or as large as those of guns for one that flies, which has left its case."""
    body, band, tip = BIG[name]
    is_slim, is_buck = name.startswith("35mm"), name.endswith("buckshot")
    wide, case = (18.5, 62) if is_slim else (20.5, 46)
    out = 46 if is_slim else 14 if is_buck else 42
    start, by = (case - 14, 0.4) if flies else (0, 1.0)

    def radius(y):
        y = start + y / by
        if y < case:
            return 0, by * (wide + 1.5 if y < 3 else wide)
        along = (y - case) / out
        if is_buck:
            return 0, by * (wide - 1)
        return 0, by * max(3, (wide - 1) * (1 - max(0, along - 0.35) ** 2 * 1.7))

    def color(y, share, angle):
        y = start + y / by
        if y < case and not flies:
            if y < 1 and share < 0.4:
                return bright(NICKEL, 0.6) if share > 0.33 else NICKEL
            return grain(bright((150, 152, 150), 0.7 if y in (3, 4) or y > case - 2 else 1.0), int(y) // 4, round(angle * 3))
        along = (y - case) / out
        if is_buck:
            return grain(body, int(y) // 3, round(angle * 3))
        return grain(tip if along > 0.72 else band if 0.12 < along < 0.24 else body, int(y) // 3, round(angle * 3))

    long = int((case + out - start) * by)
    across = 2 * math.ceil(by * (wide + 1.5))
    return (across, long, across), turned(across, long, radius, color)


def main(pack):
    for name, tip in (ROUNDS | RIFLE | SHORT_RIFLE | LONG_RIFLE | NEW_RIFLE).items():
        colors = {"t": tip, "T": bright(tip, 1.3), "b": BRASS, "B": SHINE, "d": bright(BRASS, 0.6)}
        # The one on a magazine is longer and thinner.
        is_long = name in RIFLE | SHORT_RIFLE | LONG_RIFLE | NEW_RIFLE
        lying = PISTOL if not is_long else THICK if name[0] == "9" else STUBBY if name in SHORT_RIFLE or name[:3] == "8_6" else NECKED
        save(pack / "ammo" / name / "tile", lying + BELOW, colors)
        lies = ["BBt.", "bbtt"] if name in ROUNDS else ["BBBBtt"] if name in RIFLE or "x39" in name and name[0] != "9" else ["BBBttt"] if name in SHORT_RIFLE or name[0] == "9" else ["BBBBt..", "bbbbttt"]
        save(pack / "ammo" / name / "tile_round", lies, colors, {"round": [1, 0, 0]})
        save(pack / "ammo" / name / "tile_end", ["Tt", "Bb"], colors, {"round": [1, 1, 0]})
        write(pack / "ammo" / name / "round", *(rifle if is_long else nine)(name))
    for name, hull in SHELLS.items():
        colors = {"h": hull, "H": bright(hull, 1.35), "d": bright(hull, 0.65), "b": BRASS, "B": SHINE}
        save(pack / "ammo" / name / "tile", SHELL + BELOW, colors)
        save(pack / "ammo" / name / "tile_round", ["BHHHHHH", "bhhhhhh", "bdddddd"], colors, {"round": [1, 0, 0]})
        save(pack / "ammo" / name / "tile_end", [".HH.", "HhhH", "hhhd", ".dd."], colors, {"round": [1, 2, 0]})
        write(pack / "ammo" / name / "round", *shell(name, hull))

    for name, (body, band, tip) in BIG.items():
        colors = {"t": tip, "h": body, "H": bright(body, 1.35), "d": bright(body, 0.65), "a": band, "b": (96, 98, 98), "B": (150, 152, 150), "T": bright(tip, 1.3)}
        save(pack / "ammo" / name / "tile", GRENADE + BELOW, colors)
        save(pack / "ammo" / name / "tile_round", ["BBBHHat.", "BbbhhatT", "bbbddat."], colors, {"round": [1, 0, 0]})
        save(pack / "ammo" / name / "tile_end", [".BB.", "BttB", "Bttb", ".bb."], colors, {"round": [1, 2, 0]})
        write(pack / "ammo" / name / "round", *big(name))
        write(pack / "ammo" / name / "live", *big(name, flies=True))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
