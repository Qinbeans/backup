"""make.py PACK [PICTURE]: the people of Solenya, who hold the mountain. Smocks in the grey of the rocks,
weathered faces, and the green scarf by which they know each other, whose end hangs down their backs.

They are built like the raider, and hold a gun like him. What is the same comes from his file and the hunter's."""
import importlib.util
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import faces
import limb_armour

spec = importlib.util.spec_from_file_location("hunter", Path(__file__).parent.parent / "hunter/make.py")
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
r, b = h.r, h.b
ink, pick, rounded, worn, Part = b.ink, b.pick, b.rounded, b.worn, b.Part

h.dress(83, ((74, 76, 68), (66, 68, 62), (82, 84, 74)), ((52, 52, 46), (62, 60, 50)), ((46, 38, 32), (56, 46, 38)),
        (24, 22, 20), ((44, 44, 42), (52, 52, 50)), (40, 38, 34), ((70, 72, 70), (60, 62, 60)))
b.STEEL[:] = [ink(82, 84, 84), ink(70, 72, 72), ink(96, 98, 98)]
SMOCK = [ink(146, 146, 132), ink(136, 136, 124), ink(156, 156, 140), ink(112, 114, 104)]
SEAM = ink(94, 96, 88)
GREEN = [ink(74, 112, 38), ink(62, 98, 32), ink(88, 126, 46)]
MASK = [ink(46, 48, 48), ink(38, 40, 40)]
WEB = [ink(62, 62, 48), ink(54, 54, 42), ink(72, 72, 56)]
POUCH = [ink(76, 74, 56), ink(66, 64, 48)]
MAG = [ink(110, 58, 32), ink(96, 50, 28)]                             # as old ones are
FUR = [ink(70, 56, 42), ink(58, 46, 34), ink(84, 68, 50)]
LEATHER = [ink(58, 44, 32), ink(50, 38, 28)]
PACK_CLOTH = [ink(96, 100, 74), ink(86, 90, 66), ink(106, 110, 82)]


# An open face, weathered, with a full beard.
head = faces.Face(b, 7, ((170, 130, 104), (158, 118, 94)), (64, 50, 38), (44, 38, 34)).bare(beard=1)


def scarf(x, y, z):
    """Around the neck up to the chin, with one end down the back."""
    side = abs(x + 0.5)
    ring = 46 <= z < 52 and rounded(x, y, 0, 0.3, 5.9, 6.1, 2.4) and not rounded(x, y, 0, 0, 3.1, 3.2, 2.4)
    if ring:
        return GREEN[1] if (z + x // 3) % 3 == 0 else pick(GREEN)
    if -9 <= y < -7 and 26 <= z < 47 and 1 <= x < 6:
        if z == 26 and x % 2:
            return 0
        return GREEN[1] if z % 4 == 0 else pick(GREEN)
    return 0


def wool_cap(x, y, z):
    """Knitted, round and close, with a wide fold."""
    size = 4.8 - max(0, z - 60) * 0.75
    if z < 57 or z < 61 and rounded(x, y, 0, 0, 3.8, 4.1, 2.6) or not rounded(x, y, 0, 0, size, size + 0.2, 2.3):
        return 0
    return GREEN[1 if x % 2 else 0] if z < 60 else pick(MASK)


def fur_hat(x, y, z):
    """With its flaps down over the ears."""
    side = abs(x + 0.5)
    if 51 <= z < 57 and 3.8 <= side < 5.8 and -3 <= y < 2:
        return pick(FUR)
    if z < 57 and not (z >= 53 and y < -2):
        return 0
    size = 5.6 - max(0, z - 59) * 0.7
    if z < 60 and rounded(x, y, 0, 0, 3.8, 4.1, 2.6) or z >= 62 or not rounded(x, y, 0, 0, size, size + 0.2, 2.6):
        return 0
    return pick(LEATHER) if z >= 60 else pick(FUR)


def cover(x, y, z):
    """A steel helmet under a pale cover."""
    side = abs(x + 0.5)
    if 53 <= z < 57 and 3.9 < side < 5.6 and -2 <= y < 2:
        return pick(MASK)
    low = 57 if y > -2 else 55
    size = 5.0 - max(0, z - 59) * 0.7
    if z < low or z < 60 and rounded(x, y, 0, 0, 3.8, 4.1, 2.6) or not rounded(x, y, 0, 0, size, size + 0.4, 2.4):
        return 0
    if z == 59:
        return pick(GREEN)                                            # a band around it
    return SEAM if (x * 3 + y * 5 + z) % 9 == 0 else pick(SMOCK)


def plate_carrier(x, y, z):
    """Over the smock: plates, and three long bent magazines before them."""
    side = abs(x + 0.5)
    plate = side < 5.8 - max(0, z - 43) * 0.45 and 32 <= z < 47
    if plate and (4 <= y < 6 or -7 <= y < -5):
        return WEB[1] if z in (35, 39, 43) else worn(x, y, z, WEB, b.GRIME, 0.06)
    if 31 <= z < 39 and 6 <= y < 8 and side < 5.6:
        if side < 0.5 or 1.9 < side < 2.4:
            return 0
        return pick(MAG) if z >= 36 else pick(POUCH)
    if 33 <= z < 38 and 6.4 <= side < 8.6 and -4 <= y < 4:
        return pick(WEB)
    if 46 <= z < 48 and 3 < side < 5.4 and -6 <= y < 5 and abs(y + 0.5) > 4:
        return pick(WEB)
    return 0


def small_vest(x, y, z):
    """Only what holds magazines, on straps that cross behind."""
    side = abs(x + 0.5)
    if 32 <= z < 40 and 5 <= y < 7 and side < 6:
        if side < 0.6 or 2.0 < side < 2.6 or 4.0 < side < 4.6:
            return LEATHER[0] if z < 37 else 0
        return pick(LEATHER) if z != 38 else pick(MAG)
    if 40 <= z < 47 and 4 <= y < 6 and 3 < side < 5:
        return pick(LEATHER)
    if 33 <= z < 47 and -7 <= y < -5 and abs(side - (z - 33) * 0.36) < 1.1:
        return pick(LEATHER)
    if 34 <= z < 37 and 6.4 <= side < 8.2 and -4 <= y < 5:
        return pick(LEATHER)
    return 0


def backpack(x, y, z):
    """On top of everything, with a blanket rolled across it."""
    if z >= 47:
        return pick(SMOCK) if rounded(y, z, -10.6, 48.8, 2.0, 2.0, 2) and abs(x + 0.5) < 7 else 0
    if not (rounded(x, z, 0, 38, 5.8, 8.6, 4) and -13 <= y < -7):
        return 0
    if y == -13 and 32 <= z < 39 and abs(x + 0.5) < 3.6:
        return PACK_CLOTH[1]
    if abs(abs(x + 0.5) - 3) < 0.6 and y <= -12:
        return pick(LEATHER)
    return worn(x, y, z, PACK_CLOTH, b.GRIME, 0.08)


def solenya_vest(x, y, z):
    """Over the smock, thick all around, with wide shoulders, a plate in front and behind, and three pouches."""
    side = abs(x + 0.5)
    smock = lambda more: rounded(x, y, 0, 0, 7.1 + max(0, 34 - z) * 0.16 + max(0, z - 34) * 0.08 - max(0, z - 45) * 0.8 + more,
                                 4.9 + max(0, 34 - z) * 0.17 + more)
    if smock(0):
        return 0
    cut = max(0, z - 42) * 0.4
    if 46 <= z < 50 and 2 < side < 6.6 and -6 <= y < 6:
        return VEST_EDGE if side > 5.6 else pick(VEST)
    if 32 <= z < 38 and 7 <= y < 9 and side < 6 and int(x + 6) % 4:
        return 0 if y == 8 and z == 32 else MASK[1] if z == 36 else pick(VEST_WEB if z > 36 else VEST)
    if 32 <= z < 47 and (y == 6 or y == -7) and side < 5.8 - cut:
        return VEST_EDGE if z in (32, 46) or side > 4.9 - cut else pick(VEST_WEB) if z in (39, 42) else pick(VEST)
    if 31 <= z < 47 and smock(1.0) and (z < 42 or side < 6.8 - cut):
        return VEST_EDGE if z in (31, 36, 40) and side > 5 else pick(VEST)
    return 0


parts = h.body(
    head,
    h.coat(SMOCK, SEAM, 20),
    Part("scarf", (-7, -9, 26), (7, 7, 52), (0, 0, 46), "torso").fill(scarf),
    Part("wool_cap", (-6, -6, 57), (6, 6, 64), (0, 0, 57), "head").fill(wool_cap),
    Part("fur_hat", (-7, -7, 50), (7, 7, 64), (0, 0, 57), "head").fill(fur_hat),
    Part("combat_helmet", (-6, -6, 53), (6, 7, 64), (0, 0, 57), "head").fill(cover),
    Part("plate_carrier", (-10, -8, 31), (10, 9, 49), (0, 0, 31), "torso").fill(plate_carrier),
    Part("small_vest", (-10, -8, 31), (10, 8, 48), (0, 0, 31), "torso").fill(small_vest),
    Part("backpack", (-8, -14, 29), (8, -7, 52), (0, 0, 31), "torso").fill(backpack),
)
# Filled last, so that the dirt on the others stays where it was. In the colours of the things.
VEST, VEST_WEB, VEST_EDGE = [ink(66, 86, 48), ink(59, 79, 42), ink(73, 93, 54)], [ink(52, 70, 36), ink(47, 64, 32)], ink(40, 54, 28)
parts.append(Part("solenya_vest", (-10, -8, 31), (10, 9, 51), (0, 0, 31), "torso").fill(solenya_vest))
limbs = limb_armour.LimbArmour(b, lambda z: (7.1 + max(0, 34 - z) * 0.16, 4.9 + max(0, 34 - z) * 0.17))
for plates in (True, False):
    parts += limbs.sleeves(plates) + limbs.skirt(plates)

if __name__ == "__main__":
    h.write(Path(sys.argv[1]), "solenya", parts)
    if len(sys.argv) > 2:
        sys.path.insert(0, str(Path(__file__).parent.parent))
        import posing
        posing.sheet.palette = list(b.PALETTE)
        gear = {"a": {"wool_cap", "small_vest"}, "b": {"fur_hat", "plate_carrier"}, "c": {"wool_cap", "backpack"}, "d": {"combat_helmet", "plate_carrier"},
                "e": {"combat_helmet"} | {p.name for p in parts[-9:-4]},
                "f": {"combat_helmet", "solenya_vest"} | {p.name for p in parts[-4:]}}
        clips = h.people.armed(b, h.people.CALM, r.arms, r.seen_from, b.die)
        for name, has in gear.items():
            for p in parts:
                p.hidden = p.name in set().union(*gear.values()) - has
            views = [("stand", 0, 0), ("stand", 0, 180), ("stand", 0, 35), ("run", 0.25, 90), ("aim", 0.6, 30), ("aim", 0.6, 90)]
            posing.sheet(sys.argv[2].replace(".png", f"_{name}.png"), parts, clips, views, 4, 76)
