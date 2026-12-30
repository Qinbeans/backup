"""make.py PACK: the Engineer, the boss of the Dam. A huge man in the worn overalls of the plant, with a thick leather
apron down to his shins and gauntlets up to his elbows. One half of his face is burned, and the other is behind half a
welded mask. On his back are coils in a frame, and a cable goes from there to the gun that he has made himself: a drum, a wide pipe,
and below it a rod that he rams into the floor. `torn` is the frame with its coils burst.

His body comes from ../giant.py, and how he stands and walks from ../gunner."""
import importlib.util
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from giant import in_torso

spec = importlib.util.spec_from_file_location("gunner", Path(__file__).parent.parent / "gunner/make.py")
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
him, b = g.him, g.b
ink, pick, worn, Part = b.ink, b.pick, b.worn, b.Part

CLOTH = [ink(58, 72, 78), ink(50, 64, 70), ink(66, 80, 84)]           # overalls, washed out
OIL = [ink(38, 42, 42), ink(46, 48, 46)]
SEAM, TAPE = ink(38, 48, 54), ink(150, 148, 128)                      # tape that shone once
HIDE = [ink(112, 76, 48), ink(98, 66, 42), ink(124, 86, 56)]          # the apron
CHAR = [ink(48, 36, 30), ink(60, 44, 34)]
STRAP = [ink(44, 34, 26), ink(54, 42, 32)]
SKIN = [ink(186, 140, 114), ink(174, 130, 106)]
BURNT = [ink(164, 92, 76), ink(134, 68, 58), ink(180, 110, 92), ink(120, 62, 54)]
HAIR = [ink(70, 62, 56), ink(84, 76, 70)]
EYE, WHITE, BLIND = ink(34, 30, 28), ink(196, 180, 162), ink(176, 180, 176)
PLATE = [ink(92, 96, 98), ink(80, 84, 86), ink(106, 110, 110)]
WELD, BARE = ink(56, 52, 50), ink(158, 160, 156)
RUST = [ink(118, 72, 44), ink(100, 60, 38)]
COPPER = [ink(190, 110, 58), ink(168, 94, 48), ink(206, 128, 72)]
DARK, GLASS = ink(26, 26, 28), ink(120, 196, 214)
BOOT, SOLE = [ink(36, 34, 32), ink(46, 42, 38)], ink(18, 18, 18)      # rubber
HAZARD = [ink(196, 158, 44), ink(34, 32, 30)]


def torso(x, y, z, _):
    side = abs(x + 0.5)
    if z >= 70:
        return pick(BURNT if x > 0 else SKIN)
    if z in (62, 63) or z == 40:
        return TAPE if (x + z) % 7 else pick(OIL)
    return SEAM if side < 0.8 and y < 0 or z == 57 else worn(x, y, z, CLOTH, OIL, 0.12)


def apron(x, y, z):
    """Leather, from his chest to below his knees, burnt at the edge, with straps over his shoulders."""
    side = abs(x + 0.5)
    if z >= 40:
        inside = in_torso(x, y, z, 1.6) <= 1 < in_torso(x, y, z, 0.1)
        if not inside:
            return 0
        if z >= 62:
            return pick(STRAP) if 5 < side < 8 and z < 72 else 0
        if y <= 0:
            return pick(STRAP) if z in (45, 46, 47) else 0
        if side > 11 - max(0, z - 52) * 0.35:
            return 0
        if z in (45, 46, 47):
            return BARE if side < 1.5 else pick(STRAP)
    else:
        ahead = 9 + (40 - z) * 0.10
        if side > 10.5 or not ahead <= y < ahead + 1.4 or z < 16 + int(2 * np.sin(x * 1.3) + 1.5):
            return 0
        if side > 9.5:
            return pick(STRAP)
    if z < 21 or np.sin(x * 0.8 + z * 0.3) + np.sin(z * 0.5 - x * 0.35) > 1.55:
        return pick(CHAR)
    if z in (32, 33, 52) and 3 < side < 8:
        return pick(STRAP)                                            # pockets
    return pick(HIDE)


def tools(x, y, z):
    """A wrench and a hammer in his belt, on his left."""
    dx, dz = y + 0.5, z + 0.5 - 40
    if not -14 <= x < -11:
        return 0
    if abs(dx + 3) < 1.1 and -12 < dz < 6 or 4 <= dz < 9 and 1 < abs(dx + 3) < 3:
        return pick(PLATE)
    if abs(dx - 3) < 0.9 and -13 < dz < 4:
        return pick(HIDE)
    return pick(RUST) if 4 <= dz < 7.5 and abs(dx - 3) < 3.2 else 0


def head(side, y, z, x):
    burnt = x >= 0
    if y >= 3 and z == 78 and 1 < side < 3.4:
        return BLIND if burnt else EYE if side < 2.2 else WHITE
    if y >= 3 and z == 75 and side < 3:
        return BURNT[3] if burnt else pick(HAIR)
    if burnt:
        scar = np.sin(x * 1.7 + z * 0.9) + np.sin(z * 1.3 - y * 1.1)
        return pick(SKIN) if scar > 0.9 else BURNT[1] if scar < -1.2 else pick(BURNT)
    if z >= 81 or y < 1 and z >= 76:
        return pick(HAIR)
    if y >= 1 and z < 77:
        return pick(HAIR) if z != 76 else pick(SKIN)                  # a beard, where one still grows
    return pick(SKIN)


def mask(x, y, z):
    """Half a welder's mask over his left cheek and brow, riveted to a band around his head."""
    y -= 2
    if z in (80, 81) and b.rounded(x, y, 0, 0, 5.6, 6.2, 2.6) and not b.rounded(x, y, 0, 0, 4.8, 5.4, 2.6):
        return pick(STRAP)
    if not (72 <= z < 84 and -6 <= x < 0 and y >= 0):
        return 0
    if not b.rounded(x, y, 0, 0, 6.3, 7.2, 2.4) or b.rounded(x, y, 0, 0, 5.0, 5.7, 2.6):
        return 0
    if z in (77, 78) and -5 <= x < -1 and y > 2:
        return DARK if z == 77 else GLASS
    if x == -1 or z in (72, 83):
        return WELD
    return BARE if (x * 5 + z * 3) % 13 == 0 else pick(PLATE)


def frame(x, y, z, burst=False):
    """Two coils, one beside the other, in a cage of welded bars, with what holds them on his back."""
    side = abs(x + 0.5)
    if -12 <= y < -8 and 5 < side < 7 and 46 <= z < 70:
        return pick(STRAP)
    if not (side < 11 and -22 <= y < -10 and 44 <= z < 74):
        return 0
    edges = (side > 9.6) + (y in (-22, -21, -11)) + (z in (44, 45, 72, 73, 59))
    if edges >= 2:
        return HAZARD[(x + z) // 3 % 2] if z in (44, 45, 72, 73) else pick(PLATE)
    dx, dy = side - 5, y + 0.5 + 16
    out = np.hypot(dx, dy)
    if burst and x > -6 and 50 <= z < 68 and out > 1.8 + abs(np.sin(x * 2.1 + z)) * 2.4:
        return DARK if out < 4.0 and (x + z) % 3 == 0 else 0
    if out < 4.3 and 47 <= z < 71:
        if burst and (x + y * 3 + z) % 4 == 0:
            return pick(CHAR)
        return WELD if z % 4 == 0 else pick(COPPER)
    if out < 2 and 71 <= z < 73:
        return BARE
    return 0


def lines(ways, size, x, y, z):
    at = np.array((x, y, z)) + 0.5
    for one, two in zip(ways, ways[1:]):
        one, two = np.array(one, float), np.array(two, float)
        t = np.clip((at - one) @ (two - one) / ((two - one) @ (two - one)), 0, 1)
        if np.linalg.norm(at - one - (two - one) * t) < size:
            return True
    return False


def cable(x, y, z):
    """From the frame around his right side to the gun, as thick as a wrist."""
    ways = ((9, -17, 47), (17, -13, 44), (21, -4, 41), (19, 6, 39), (14, 10, 40))
    return (HAZARD[0] if (x + y + z) % 9 == 0 else DARK) if lines(ways, 1.4, x, y, z) else 0


def arm(z, out, dx, dy):
    if z < 48:                                                        # gauntlets
        return CHAR[0] if z in (46, 47) else pick(CHAR) if z < 40 and b.rng.random() < 0.3 else pick(HIDE)
    if z in (60, 61):
        return TAPE
    return SEAM if z == 55 else worn(0, 0, z, CLOTH, OIL, 0.15)


def leg(z, out, dx, dy):
    if z < 17:
        return SOLE if z < 2 or z == 16 else pick(BOOT)
    return TAPE if z in (24, 25) else worn(0, 0, z, CLOTH, OIL, 0.3 if z < 24 else 0.14)


GUN = g.GUN


def gun(x, y, z):
    """A grip, a box welded out of plate, and a drum below it."""
    dx, dy, dz = x + 0.5 - GUN[0], y - GUN[1], z + 0.5 - GUN[2]
    if -3 <= dy < 1 and abs(dx) < 1 and abs(dz) < 4:
        return DARK
    if 1 <= dy < 20 and abs(dx) < 3 and -2.6 < dz < 4.4:
        if dy in (1, 10, 19) or abs(dx) > 2 and dz > 3.5:
            return WELD
        return pick(COPPER) if dx > 2 and 12 <= dy < 17 and abs(dz) < 1.5 else pick(RUST) if (x + y * 3 + z * 5) % 11 == 0 else pick(PLATE)
    if abs(dx) < 3.2 and np.hypot(dy - 13.5, dz + 6.5) < 5.6:         # the drum
        return HAZARD[0] if abs(dx) > 2 and np.hypot(dy - 13.5, dz + 6.5) < 2 else WELD if abs(dx) < 1 else pick(CLOTH)
    if dy in (9, 19) and abs(dx) < 1 and 4 < dz < 10 or 9 <= dy < 20 and abs(dx) < 1.2 and 8.6 < dz < 11:
        return pick(HIDE)                                             # the handle on top
    return 0


def barrel(x, y, z):
    """A wide pipe with holes, and the rod below it, which has rings to keep it off the rest."""
    dx, dy, dz = x + 0.5 - GUN[0], y - GUN[1], z + 0.5 - GUN[2]
    out = np.hypot(dx, dz - 1)
    if 20 <= dy < 42 and out < 2.7 + (dy >= 38) * 0.8:
        if out < 1.6 and dy >= 38 or 24 <= dy < 36 and dy % 4 == 0 and abs(dx) > 1.6:
            return DARK
        return pick(RUST) if dy < 24 else pick(PLATE)
    if 18 <= dy < 51 and np.hypot(dx, dz + 4) < (1.7 if dy in (24, 30, 36) else 1.0):
        return BARE if dy >= 40 else ink(214, 206, 184) if dy in (24, 30, 36) else pick(COPPER)
    return WELD if dy in (27, 40) and abs(dx) < 1 and -4 < dz < 0 else 0


parts = [
    him.torso(torso),
    Part("apron", (-18, -12, 14), (18, 14, 75), (0, 0, 44), "torso").fill(apron),
    Part("tools", (-14, -8, 26), (-11, 8, 52), (-11, 0, 44), "torso").fill(tools),
    him.head(head),
    Part("mask", (-7, -6, 71), (7, 11, 85), (0, 2, 78), "head").fill(mask),
    Part("coils", (-12, -23, 43), (12, -8, 75), (0, -9, 50), "torso").fill(frame),
    Part("torn", (-12, -23, 43), (12, -8, 75), (0, -9, 50), "torso", {"leak": (3, -18, 60)}).fill(lambda x, y, z: frame(x, y, z, True)),
    Part("cable", (8, -20, 36), (24, 14, 50), (14, -14, 54), "torso").fill(cable),
    *him.limbs(arm, leg),
    Part("gun", (GUN[0] - 5, 2, 27), (GUN[0] + 5, 27, 51), GUN, "torso").fill(gun),
    Part("barrels", (GUN[0] - 5, 24, 34), (GUN[0] + 5, 58, 46), g.BARRELS, "gun", {"nozzle": (GUN[0], 49, 41), "tip": (GUN[0], 57, 36)}).fill(barrel),
]


def alike(clip):
    """As the gunner does it, but nothing on this gun goes round."""
    return {**clip, "tracks": [track for track in clip["tracks"] if track["part"] != "barrels"]}


# The rod goes up, for all to see, and comes down at the end. Then he leans on it for as long as the floor is live.
UP, UP_MOVE = (34, 0, 8), (-3, 3, 14)
IN, IN_MOVE = (-42, 0, 6), (-5, 10, 12)
brace = g.posed(1.6, {
    "torso": [(0, (-3, 0, 0)), (0.3, (2, 0, 8)), (0.85, (4, 0, 10)), (1, (-22, 0, 0))], "move": [(0, g.OFF), (0.3, (0, -1, -1)), (0.85, (0, -2, -1)), (1, (0, 2, -7))],
    "head": [(0, (0, 0, 0)), (0.3, (-6, 0, -8)), (0.85, (-10, 0, -10)), (1, (10, 0, 0))],
    "gun": [(0, g.LOW), (0.3, UP), *((0.35 + i * 0.05, (34 + 1.2 * (-1) ** i, 0, 8)) for i in range(11)), (1, IN)],
    "gun_move": [(0, g.LOW_MOVE), (0.3, UP_MOVE), (0.85, UP_MOVE), (1, IN_MOVE)], **g.WIDE,
}, poses=32)
quake = g.posed(2.4, {
    "torso": [(0, (-24, 0, 0)), *((0.04 + i * 0.04, (-23 + 0.8 * (-1) ** i, 0, 0)) for i in range(20)), (0.88, (-10, 0, 4)), (1, (-3, 0, 0))],
    "move": [(0, (0, 2, -7)), (0.8, (0, 2, -7)), (1, g.OFF)], "head": [(0, (12, 0, 0)), (0.3, (20, 0, 14)), (0.6, (20, 0, -14)), (0.8, (14, 0, 0)), (1, (0, 0, 0))],
    "gun": [(0, IN), (0.8, IN), (1, g.LOW)], "gun_move": [(0, IN_MOVE), *((0.04 + i * 0.04, (-5, 10, 12 + 0.5 * (-1) ** i)) for i in range(20)), (0.88, (-2, 6, 6)), (1, g.LOW_MOVE)], **g.WIDE,
}, poses=48)
clips = {name: alike(clip) for name, clip in g.clips.items()} | dict(brace=brace, quake=quake)

if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/engineer", "engineer", "The Engineer", parts, clips)
    next(part for part in parts if part.name == "torn").hidden = True
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 270)] + [("stand", 0, 30), ("startled", 0.3, 30)]
        views += [("brace", t, 60) for t in (0.5, 1.2, 1.6)] + [("quake", t, 60) for t in (0.4, 1.2, 2.2)]
        views += [("aim", 1.4, 0), ("aim", 1.4, 90), ("run", 0.2, 90), ("run", 0.5, 90), ("die", 1.2, 60), ("die", 2.0, 60)]
        posing.sheet(sys.argv[2], parts, clips, views, 4, 104)
