"""tiles.py PACK: magazines as they lie in the stash. Still pictures, one voxel for each pixel, and darker
than they look, because the light in the menu is strong. Seen from the side as they are in the gun, so that the
rounds in their mouth are level and point to the right, whichever way the body leans. The outline and the
colour tell the gun: no two families are alike, and nothing but the number of rounds is written on them. The
game does that in the lower right corner.

ALL has a line for each: its family, on how many tiles it is, and how many rows are left free at the foot.
Drums are seen from the front, as they are round only there, and so is the round in them. Two points are for
rounds: `round`, and `second` for one of another kind under it. A tile with a point `front` shows them so."""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "rounds"))
from make import bright, write  # noqa: E402

DEEP, WIDE, BROAD = 2, 11, 24
HIGH = {1: 11, 2: 24, 3: 37}
BRASS, HULL, HOLE = (128, 92, 34), (120, 26, 18), (6, 6, 8)


class Family:
    """`wide` is that of the body. `ahead(share)` is how far it is ahead of its mouth, so far down: a grip
    leans back, and rounds that get thinner make a bend. `face(x, y, wide, rows)` is a colour where it is not
    `color`. `round_high` is how many rows its rounds take."""

    def __init__(self, color, wide, ahead, face, foot, round_high):
        self.color, self.wide, self.ahead, self.face, self.foot, self.round_high = color, wide, ahead, face, foot, round_high


def holes(x, y, wide, rows):
    """Small ones at the back, through which one counts the rounds."""
    return BRASS if x == 2 and y % 3 == 0 and 2 < y < rows - 3 else None


def smoke(x, y, wide, rows):
    """All the rounds are seen through it."""
    if 0 < x < wide - 1 and 1 < y < rows - 2 and y % 2 == 0:
        return bright(BRASS, 0.8 if x < wide - 2 else 0.5)
    return None


def pressed(x, y, wide, rows):
    """Two long grooves in sheet metal."""
    return (24, 27, 31) if x in (2, 5) and 2 < y < rows - 2 else None


def ribbed(x, y, wide, rows):
    """A smooth upper half, and ribs to hold on to."""
    if y > rows * 0.4 and y % 2 == 0 and 0 < x < wide - 1 and y < rows - 1:
        return (31, 26, 17)
    return (38, 32, 21) if x == 3 and 1 < y <= rows * 0.4 else None


def beaded(x, y, wide, rows):
    """A short one of bare steel: a step along its front, and three beads."""
    if x == wide - 4 and y > 1:
        return (15, 18, 20)
    return (22, 26, 28) if 1 < x < wide - 5 and y in (4, 6, 8) else None


def grooves(x, y, wide, rows):
    """A thick one, with grooves along its bend."""
    return (9, 8, 8) if x in (3, 6) and 2 < y < rows - 2 else None


def lines(x, y, wide, rows):
    """Bright ribs that follow the bend, in blued steel."""
    return (64, 70, 80) if x in (2, 4) and 2 < y < rows - 2 else None


def speckled(x, y, wide, rows):
    """Plastic that is as brown as rust, with one rib and darker flakes."""
    if x == 3 and 2 < y < rows - 2:
        return (150, 70, 36)
    return (84, 34, 16) if (x * 5 + y * 3) % 11 == 0 and y > 1 else None


def smooth(x, y, wide, rows):
    """Nothing but a step along its front."""
    return (12, 13, 14) if x == wide - 3 and y > 1 else None


def windowed(x, y, wide, rows):
    """Pale, with a window that shows copper, and a foot of another colour."""
    if y >= rows - 3:
        return (106, 76, 154)
    if x in (5, 6) and 2 < y < rows - 4:
        return (168, 98, 58) if y % 3 else (44, 43, 39)
    return None


def hollowed(x, y, wide, rows):
    """Two wide hollows in green steel, each with a bright edge, above a plain foot."""
    if 2 < y < rows - 3:
        return (30, 37, 25) if x in (2, 5) else (92, 108, 80) if x in (3, 6) else None
    return None


def cuts(x, y, wide, rows):
    """Cut across, so that a hand in the dark can tell it."""
    return (14, 15, 16) if y > 2 and y % 3 == 0 and 1 < x < wide - 2 and y < rows - 2 else None


def crossed(x, y, wide, rows):
    """Of steel, with two wide bands around it."""
    return (74, 79, 86) if y in (rows // 3, rows // 3 + 1, 2 * rows // 3, 2 * rows // 3 + 1) else None


FAMILIES = {
    "g9": Family((27, 29, 32), 6, lambda share: -4.0 * share, holes, 2, 2),
    "smg9": Family((27, 30, 37), 6, lambda share: 0.0, smoke, 2, 2),
    "stanag": Family((54, 58, 63), 8, lambda share: 3.0 * (max(0.0, share - 0.3) / 0.7) ** 1.5, pressed, 1, 1),
    "mk7": Family((57, 48, 33), 9, lambda share: 0.0, ribbed, 1, 2),
    "jukebox": Family((84, 83, 76), 9, lambda share: 0.0, windowed, 1, 2),
    "xrc": Family((58, 70, 50), 9, lambda share: 0.0, hollowed, 1, 2),
    "huntx": Family((36, 41, 44), 10, lambda share: 0.0, beaded, 1, 2),
    "saba": Family((38, 26, 22), 9, lambda share: 2.0 * share**1.6, grooves, 2, 3),
    "k47": Family((30, 33, 40), 7, lambda share: 4.0 * share**1.4, lines, 2, 1),
    "k74": Family((112, 48, 24), 7, lambda share: 2.6 * share**1.5, speckled, 2, 1),
    "k9": Family((30, 32, 33), 8, lambda share: 1.2 * share, smooth, 1, 1),
    "shaft": Family((42, 43, 46), 8, lambda share: 2.4 * share**1.6, cuts, 2, 1),
    "thunderstorm": Family((40, 43, 48), 9, lambda share: 0.0, crossed, 1, 1),
    "c11": Family((34, 36, 38), 8, lambda share: 0.0, smooth, 2, 2),
}
ALL = {
    "g9_magazine": ("g9", 1, 1), "g9_17_round_magazine": ("g9", 1, 0), "g9_33_round_magazine": ("g9", 2, 0), "g9_drum_magazine": ("g9", 2, "drum"),
    "smg9_magazine": ("smg9", 2, 0), "smg9_15_round_magazine": ("smg9", 1, 0), "smg9_drum_magazine": ("smg9", 2, "drum"),
    "stanag_magazine": ("stanag", 2, 0), "stanag_20_round_magazine": ("stanag", 1, 0), "stanag_40_round_magazine": ("stanag", 3, 4), "stanag_drum_magazine": ("stanag", 3, "drum"),
    "mk7_magazine": ("mk7", 2, 4), "mk7_10_round_magazine": ("mk7", 1, 0), "mk7_25_round_magazine": ("mk7", 2, 0), "mk7_drum_magazine": ("mk7", 3, "drum"),
    "jukebox_magazine": ("jukebox", 2, 6), "xrc_magazine": ("xrc", 2, 2),
    "huntx_magazine": ("huntx", 2, 8),
    "saba_magazine": ("saba", 2, 1), "saba_5_round_magazine": ("saba", 1, 0), "saba_10_round_magazine": ("saba", 3, 6), "saba_drum_magazine": ("saba", 3, "drum"),
    "k47_magazine": ("k47", 2, 0), "k47_20_round_magazine": ("k47", 1, 0), "k47_40_round_magazine": ("k47", 3, 3), "k47_drum_magazine": ("k47", 3, "drum"),
    "k74_magazine": ("k74", 2, 0), "k74_20_round_magazine": ("k74", 1, 0), "k74_45_round_magazine": ("k74", 3, 2),
    "k9_magazine": ("k9", 2, 6),
    "shaft_magazine": ("shaft", 2, 5), "threadcutter_magazine": ("shaft", 1, 0), "shaft_30_round_magazine": ("shaft", 2, 0),
    "thunderstorm_magazine": ("thunderstorm", 2, 4),
    "c11_drum_magazine": ("c11", 2, "drum"),
}


def light(color):
    return tuple(int(c * 1.22 + 18) for c in color)


def dark(color):
    """Still brighter than what is behind it, or a body would seem to be narrower than it is."""
    return tuple(int(c * 0.62 + 3) for c in color)


def side(family, tiles, free):
    """The mouth with its lips, the body and a foot plate. Returns where the round goes too."""
    cells, wide, mouth = {}, family.wide, max(1, family.round_high - 1)
    rows = HIGH[tiles] - free - mouth
    # A short one has only the upper part of the outline.
    length = 0.45 if tiles == 1 else 1.0
    least, most = sorted((0, round(family.ahead(length))))
    left = -least if tiles == 1 else (WIDE - wide - most + least) // 2 - least
    for y in range(rows):
        at = left + round(family.ahead(length * y / (rows - 1)))
        is_foot = y >= rows - family.foot
        for x in range(-1 if is_foot and family.foot > 1 else 0, wide + (1 if is_foot else 0)):
            if not 0 <= at + x < WIDE:
                continue
            if is_foot:
                color = light(bright(family.color, 0.8)) if y == rows - family.foot else dark(family.color)
            elif 0 < x < wide - 1:
                color = HOLE if y == 0 else family.face(x, y, wide, rows) or family.color
            else:
                color = light(family.color) if x == 0 else dark(family.color)
            cells[at + x, mouth + y] = color
    # The lips hold the round at the back, and it slides out over the front.
    cells[left, mouth - 1] = light(family.color)
    return cells, (left + 1, mouth)


def disc(cells, middle, half, color):
    for y in range(int(middle[1] - half), int(middle[1] + half)):
        for x in range(int(middle[0] - half), int(middle[0] + half)):
            dx, dy = x + 0.5 - middle[0], y + 0.5 - middle[1]
            away = math.hypot(dx, dy)
            if away <= half:
                cells[x, y] = color(dx, dy, away)


def drum(name, family, tiles):
    """A closed face with a hub to wind it up. The neck stands on its middle and goes down into it."""
    high, half = HIGH[tiles], 9 if tiles == 2 else 11
    middle, cells = (BROAD // 2, high - half), {}
    is_clear = name in ("smg9", "saba")

    def face(dx, dy, away):
        facing = (-dx - dy) / max(away, 1) / 1.42
        if away > half - 1.2:
            return light(family.color) if facing > -0.2 else dark(family.color)
        if away < 2.2:
            return bright(family.color, 1.6 if facing > 0 else 0.6)
        if not is_clear and away > 3.6 and abs(abs(dx) - abs(dy)) < 0.6:
            return bright(family.color, 0.55)
        return family.color

    disc(cells, middle, half, face)
    if is_clear:
        # Rounds behind a window, at even angles: two by two pixels, or shells of four.
        far, slant, size = (6, 4, 1) if name == "smg9" else (7, 5, 1.6)
        for x, y in ((far, 0), (-far, 0), (0, far), (0, -far), *((a * slant, b * slant) for a in (1, -1) for b in (1, -1))):
            disc(cells, (middle[0] + x, middle[1] + y), 2 if size > 1 else 1, lambda dx, dy, away: HULL if size > 1 and away > 1 else BRASS)
    if name == "c11":
        # Three rounds as they lie in it, seen through its end.
        for x, y in ((0, -4.4), (-4, 2.6), (4, 2.6)):
            disc(cells, (middle[0] + x, middle[1] + y), 3, lambda dx, dy, away: bright(BRASS, 0.7) if away > 1.6 else BRASS)
    neck = 8 if name in ("saba", "c11") else 6
    ends = high - 2 * half + 3
    mouth = 4 if name == "saba" else 2
    for y in range(mouth - 1, ends):
        # It gets wider where it goes in.
        wide = neck // 2 + (1 if y >= ends - 4 else 0)
        for x in range(-wide, wide):
            is_edge = x in (-wide, wide - 1)
            color = light(family.color) if x == -wide else dark(family.color) if is_edge or y == ends - 1 else family.color
            cells[middle[0] + x, y] = HOLE if y < mouth and not is_edge else color
    return cells, (middle[0], mouth - 1)


def main(pack):
    for name, (family, tiles, free) in ALL.items():
        is_drum, own = free == "drum", FAMILIES[family]
        cells, (column, row) = drum(family, own, tiles) if is_drum else side(own, tiles, free)
        high, wide = HIGH[tiles], BROAD if is_drum else WIDE
        voxels = {(x, column, high - 1 - y): color for (column, y), color in cells.items() for x in range(DEEP)}
        lower = 4 if is_drum and family == "saba" else 2 if is_drum else own.round_high + 1
        points = {"round": [1, column, high - 1 - row], "second": [1, column, high - 1 - row - lower]}
        if is_drum:
            points["front"] = points["round"]
        write(pack / "magazines" / name / "tile", (DEEP, wide, high), voxels, points)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
