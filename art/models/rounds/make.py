"""make.py PACK: magazines and rounds as they lie in the stash. These are still pictures, one voxel for each
pixel on a tile, drawn so that the number of rounds has room at the foot,
and darker than they look, because the light in the menu is strong. The magazines that one sees in
the hands are pieces of the guns."""
import json
import struct
import sys
from pathlib import Path

DEEP = 2
BRASS, SHINE = (150, 108, 36), (196, 156, 72)
STEEL, EDGE, LIP = (20, 23, 28), (36, 41, 48), (78, 84, 90)
CARD, CARD_EDGE = (22, 18, 12), (44, 36, 24)
ROUNDS = {"9mm": (120, 58, 30), "9mm_hollow_point": (226, 104, 14), "9mm_armour_piercing": (190, 22, 20), "9mm_subsonic": (112, 60, 190)}
SHELLS = {"00_buck": (160, 28, 18), "no_4_buck": (44, 112, 40), "slug": (170, 132, 24), "flechette": (36, 62, 170)}


def bright(color, by):
    return tuple(min(255, int(c * by)) for c in color)


def save(folder, rows, colors, points=None):
    """`rows` from the top down, seen from the side, with a letter for each voxel."""
    palette = list(dict.fromkeys(colors.values()))
    number = {letter: palette.index(color) + 1 for letter, color in colors.items()}
    wide, high = len(rows[0]), len(rows)
    assert all(len(row) == wide for row in rows), rows
    cells = [(x, y, high - 1 - down, number[c]) for down, row in enumerate(rows) for y, c in enumerate(row) if c != "." for x in range(DEEP)]
    chunk = lambda name, data: name + struct.pack("<II", len(data), 0) + data
    body = chunk(b"SIZE", struct.pack("<III", DEEP, wide, high)) + chunk(b"XYZI", struct.pack("<I", len(cells)) + b"".join(map(bytes, cells)))
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in palette).ljust(1024, b"\0"))
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{folder.name}.vox").write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)
    (folder / f"{folder.name}.points.json").write_text(json.dumps({"size": [DEEP, wide, high], "points": points or {}}) + "\n")


def magazine(high, bend):
    """Two free rows for the round on top, its lips, and a foot. `bend` is how many rows lean ahead."""
    rows = ["." * 9] * 2
    for row in range(high - 3):
        body = "llllLLL" if row == 0 else "esssssE" if row % 4 or high < 12 else "eSSSSSE"
        rows.append(".." + body if row < bend else "." + body + ".")
    return rows + ["eeeeeeeee"]


def wide_magazine():
    """For shells: as wide as the tile, with ribs, and leaning ahead towards the foot."""
    rows = ["." * 9] * 2 + [".lllLLLL."]
    for row in range(18):
        body = "eSSSSSE" if row % 3 == 2 else "esssssE"
        rows.append("." + body + "." if row < 9 else body + "..")
    return rows + ["eeeeeeee."]


def main(pack):
    steel = {"s": STEEL, "S": bright(STEEL, 0.8), "e": EDGE, "E": bright(EDGE, 0.7), "l": LIP, "L": bright(LIP, 0.8)}
    for name, high, bend in (("g9_magazine", 9, 0), ("smg9_magazine", 22, 8)):
        # The round lies on the lips, its middle over theirs.
        middle = 5.5 if bend else 4.5
        save(pack / "magazines" / name / "tile", magazine(high, bend), steel, {"round": [1, middle, high - 2]})
    save(pack / "magazines" / "saba_magazine" / "tile", wide_magazine(), steel, {"round": [1, 4.5, 20]})
    for name, tip in ROUNDS.items():
        colors = {"t": tip, "T": bright(tip, 1.3), "b": BRASS, "B": SHINE, "c": CARD, "C": CARD_EDGE}
        save(pack / "ammo" / name / "tile", ["T.T.T.T.T", "t.t.t.t.t", "B.B.B.B.B", "CCCCCCCCC", *["CcccccccC"] * 4, "CCCCCCCCC"], colors)
        save(pack / "ammo" / name / "tile_round", ["BBBBTT.", "bbbbttt"], colors, {"round": [1, 3.5, 0]})
    for name, hull in SHELLS.items():
        colors = {"h": hull, "H": bright(hull, 1.35), "d": bright(hull, 0.65), "c": CARD, "C": CARD_EDGE}
        save(pack / "ammo" / name / "tile", ["HHhd.HHhd", *["Hhhd.Hhhd"] * 2, "CCCCCCCCC", *["CcccccccC"] * 4, "CCCCCCCCC"], colors)
        colors |= {"b": BRASS, "B": SHINE}
        save(pack / "ammo" / name / "tile_round", ["BBHHHHHH", "bbhhhhhh"], colors, {"round": [1, 4, 0]})


if __name__ == "__main__":
    main(Path(sys.argv[1]))
