"""make.py PACK: the Engineer, the boss of the Dam. A huge man in the worn overalls of the plant, with a thick leather
apron down to his shins and gauntlets up to his elbows. One half of his face is burned, and the other is behind half a
welded mask. On his back are coils in a frame, and a cable goes from there to a copper rod at his belt that he rams into the floor. In
his hands is a gun of the pack. `torn` is the frame with its coils burst.

His body comes from ../giant.py, and how he stands and walks from ../gunner."""
import importlib.util
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from giant import HIP, held, in_torso
from posing import turned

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
    """From the frame around his left side to the rod at his belt, as thick as a wrist."""
    ways = ((-9, -17, 47), (-16, -14, 43), (-19, -7, 43), (-18, -2, 47))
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


# What he shoots with is a gun of the pack, which the game puts into his hand. Here is only where its grip is.
GUN = g.GUN
ROD, LONG = (-16, 4, 45), 31                                          # its handle at his belt, and how far down it goes


def core(x, y, z):
    """Inside his fist."""
    return DARK


def rod(x, y, z):
    """Copper, with a rubber handle, a ring below that, a point, and the end of the cable."""
    dx, dy, dz = x + 0.5 - ROD[0], y + 0.5 - ROD[1], z + 0.5 - ROD[2]
    out = np.hypot(dx, dy)
    if -5 < dz < 5 and out < 1.6:
        return HAZARD[0] if abs(dz) < 1 else DARK
    if -7 < dz <= -5 and out < 3.2:
        return BARE
    if -LONG < dz <= -7 and out < (1.6 if dz > 4 - LONG else 0.9):
        return BARE if dz < 5 - LONG else pick(COPPER)
    return DARK if lines(((-16, 4, 50), (-17, 1, 51), (-18, -2, 48)), 1.4, x, y, z) else 0


body = [
    him.torso(torso),
    Part("apron", (-18, -12, 14), (18, 14, 75), (0, 0, 44), "torso").fill(apron),
    Part("tools", (11, -8, 26), (14, 8, 52), (11, 0, 44), "torso").fill(lambda x, y, z: tools(-1 - x, y, z)),
    him.head(head),
    Part("mask", (-7, -6, 71), (7, 11, 85), (0, 2, 78), "head").fill(mask),
    Part("coils", (-12, -23, 43), (12, -8, 75), (0, -9, 50), "torso").fill(frame),
    Part("torn", (-12, -23, 43), (12, -8, 75), (0, -9, 50), "torso", {"leak": (3, -18, 60)}).fill(lambda x, y, z: frame(x, y, z, True)),
    Part("cable", (-22, -20, 38), (-6, 1, 52), (-14, -14, 54), "torso").fill(cable),
    *him.limbs(arm, leg),
]
parts = [
    *body,
    Part("rod", (-22, -5, 45 - LONG), (-12, 8, 54), ROD, "torso").fill(rod),
    Part("gun", (12, 5, 39), (14, 7, 41), GUN, "torso").fill(core),
    # A gun points down in a hand that hangs, so this is turned by a right angle in every clip.
    Part("grasp", (12, 5, 39), (14, 7, 41), GUN, "gun", {"hand": GUN}).fill(core),
]

FORE = np.array((0, 16, -1.0))                                        # where his left hand has the gun, from its grip
DRUM = np.array((0, 11, -9.0))


def world(torso, move, turn, at):
    """A turn and a place as seen from his body, as they are in the whole."""
    him_ = posing.Body((0, 0, HIP), torso, move)
    return (*posing.angles(him_.turn @ turned(*turn)), *him_.at(at))


def holds(body, now):
    """`gun` and `rod` are how those are turned and where their grips are. `takes`: where his left hand has the gun,
    `free` how far it is from there to `hand`, and `out` how far the rod is out of his belt and in it."""
    ways, turns = {}, {}
    gun, now = now["gun"], {k: v for k, v in now.items() if k != "gun"}
    turn = turned(*gun[:3])
    turns["gun"] = posing.angles(body.turn.T @ turn)
    back = lambda at: body.turn.T @ (at - body.joint - body.move) + body.joint
    right, left = back(gun[3:]), back(gun[3:] + turn @ now.pop("takes", FORE))
    stake, out = now.pop("rod", None), float(now.pop("out", [0])[0])
    turns["rod"], at = (0, 0, 0), np.array(ROD, float)
    if stake is not None and out > 0:
        own = np.array(posing.angles(body.turn.T @ turned(*stake[:3])))
        turns["rod"], at = own * out, at + (back(stake[3:]) - at) * out
    hand, free = now.pop("hand", np.array(ROD, float)), float(now.pop("free", [0])[0])
    left = left + ((at if out > 0 else hand) - left) * free
    MOVES["gun"].append(right - GUN)
    MOVES["rod"].append(at - ROD)
    fists = {"right": (right, (1.0, -0.6, -0.4)), "left": (left, (-0.8, -0.3, -0.8))}
    return {**now, **turns} | him.reaches(body, fists)


MOVES = {"gun": [], "rod": []}


def with_moves(made):
    for name, moves in MOVES.items():
        n = len(moves) - 1
        held(made, name, [(i / n, move) for i, move in enumerate(moves)])
        moves.clear()
    return made


def posed(seconds, keys, loop=False, poses=None):
    poses = poses or max(2, round(seconds * b.POSES))
    # Numbers alone are lists for whoever goes from one to the next.
    keys = {k: [(at, np.atleast_1d(np.array(v, float))) for at, v in own] for k, own in keys.items()}
    return with_moves(him.walker.posed(seconds, keys, loop, poses, holds))


# Across his body, as seen from that, and at his hip with that side back.
LOW, LOW_AT = (16, 0, 56), (8, 13, 46)
REST, STANDS = (-3, 0, 0), g.OFF
LOWERED = world(REST, STANDS, LOW, LOW_AT)
AIMS = (0, 0, 2, 9, 9, 47)
KICK = (5, 0, 3, 9, 6, 48)
SIDEWAYS, INTO = (-8, 0, -38), (0, 1, -4)
ASIDE = (6, 0, 34)                                                    # his head


def carried(lean):
    def rest(body, swing, beat):
        at = (*posing.angles(body.turn @ turned(LOW[0] + 2 * beat, 0, LOW[2] + 2 * swing)), *body.at(LOW_AT))
        return holds(body, {"gun": np.array(at), "head": (-lean * 0.7, 0, -2 * swing)})
    return rest


still = g.still
walk = with_moves(him.gait(1.0, g.WALK * 2, 0.64, 1, 3, 1, 38.0, -3, 3.5, 3, 0.8, carried(-3)))
run = with_moves(him.gait(1.0, g.RUN * 2, 0.60, 1, 4, 2, 37.4, -6, 4.5, 4, 1.2, carried(-6)))
STANCE = {"foot_left": still((-10, 10, 0)), "foot_right": still((11, -8, 0))}


def at_rest(*all_, more=(0, 0, 0)):
    """The gun across him while his body is turned and moved like this: (time, turn, move)."""
    return [(at, world(turn, move, np.array(LOW) + more, LOW_AT)) for at, turn, move in all_]


breathes = [(0, (-3, -1.5, 0), (1.6, 0, -0.7)), (0.14, (-1, -1.5, 8), (1.6, 0, -0.4)), (0.32, (-3, -1.5, 8), (1.6, 0, -0.7)), (0.46, (-6, 1.5, 0), (-1.6, 0, -0.7)),
            (0.68, (-1, 1.5, -10), (-1.6, 0, -0.5)), (0.86, (-3, 1.5, -10), (-1.6, 0, -0.6)), (1, (-3, -1.5, 0), (1.6, 0, -0.7))]
stand = posed(9.0, {
    "torso": [(at, turn) for at, turn, _ in breathes], "move": [(at, move) for at, _, move in breathes], "gun": at_rest(*breathes),
    "head": [(0, (0, 0, 0)), (0.12, (0, 0, 24)), (0.32, (0, 0, 24)), (0.46, (4, 0, 0)), (0.66, (0, 0, -24)), (0.86, (0, 0, -24)), (1, (0, 0, 0))], **g.FEET,
}, True, 60)
jolt = [(0, REST, STANDS), (0.5, (4, 0, -6), STANDS), (1, REST, STANDS)]
startled = posed(0.6, {
    "torso": [(at, turn) for at, turn, _ in jolt], "move": [(at, move) for at, _, move in jolt], "head": [(0, (0, 0, 0)), (0.5, (8, 0, 6)), (1, (0, 0, 0))],
    "gun": at_rest(*jolt), **g.FEET,
})
aim = posed(1.4, {
    "torso": [(0, REST), (0.2, (2, 0, -8)), (0.45, SIDEWAYS), (1, SIDEWAYS)], "move": [(0, STANDS), (0.45, INTO), (1, INTO)], "head": [(0, (0, 0, 0)), (0.45, ASIDE), (1, ASIDE)],
    "gun": [(0, LOWERED), (0.45, AIMS), (0.8, (0.8, 0, 2.4, *AIMS[3:])), (1, AIMS)],
    "foot_left": [(0, (-10, 4, 0)), (0.15, (-10, 8, 4)), (0.3, (-10, 10, 0)), (1, (-10, 10, 0))], "foot_right": [(0, (10, -4, 0)), (0.3, (10, -4, 0)), (0.4, (11, -6, 3)), (0.5, (11, -8, 0)), (1, (11, -8, 0))],
})
# From one shot on. Those that follow begin it again.
shoot = posed(2.6, {
    "torso": [(0, (-3, 0, -42)), (0.07, SIDEWAYS), (0.3, SIDEWAYS), (0.6, REST), (1, REST)], "move": [(0, (0, -1, -4)), (0.07, INTO), (0.3, INTO), (0.6, STANDS), (1, STANDS)],
    "head": [(0, (3, 0, 38)), (0.07, ASIDE), (0.3, ASIDE), (0.6, (0, 0, 0)), (1, (0, 0, 0))], "gun": [(0, KICK), (0.07, AIMS), (0.3, AIMS), (0.6, LOWERED), (1, LOWERED)], **STANCE,
})
hit = [(0, (8, -4, -12), (0, -2, -3)), (1, (-2, 0, 0), STANDS)]
hurt = posed(0.14, {
    "torso": [(at, turn) for at, turn, _ in hit], "move": [(at, move) for at, _, move in hit], "head": [(0, (-12, -8, 0)), (1, (0, 0, 0))], "gun": at_rest(*hit), **g.FEET,
})

# He stands there with the gun up, takes the drum off, gets another one from behind, and racks it.
LOADS, BENT = (30, 14, 30, 10, 12, 47), (-8, 0, -14)
POUCH = (-15, -3, 46)
reload = posed(5.0, {
    "torso": [(0, REST), (0.08, BENT), (0.9, BENT), (1, REST)], "move": still(STANDS), "head": [(0, (0, 0, 0)), (0.1, (-22, 0, 6)), (0.85, (-22, 0, 6)), (1, (0, 0, 0))],
    "gun": [(0, LOWERED), (0.08, LOADS), (0.18, LOADS), (0.21, (22, 14, 30, *LOADS[3:])), (0.3, LOADS), (0.68, LOADS), (0.71, (37, 14, 30, *LOADS[3:])), (0.76, LOADS), (0.88, LOADS), (0.9, (24, 14, 30, *LOADS[3:])), (0.94, LOADS), (1, LOWERED)],
    "takes": [(0, FORE), (0.1, DRUM), (0.72, DRUM), (0.82, (0, 11, 3)), (0.94, FORE), (1, FORE)],
    "free": [(0, 0), (0.18, 0), (0.32, 1), (0.52, 1), (0.66, 0), (1, 0)], "hand": still(POUCH), **g.FEET,
})

# He takes the rod from his belt, holds it up, for all to see, and it comes down at the end. Then he leans on it for as long as the floor is live.
SPARE = (52, 0, -12)                                                  # the gun, in one hand, as seen from his body
SPARE_AT = (18, 7, 42)
UP, DOWN = (-14, 0, 0, -20, 15, 88), (4, 0, 0, -16, 23, LONG - 1.5)
OVER = (-34, 0, -8)
rises = [(0.14, REST, STANDS), (0.35, (5, 0, 8), (0, -1, -1)), (0.86, (6, 0, 10), (0, -2, -1)), (1, OVER, (0, 2, -9))]
spare = [(at, world(turn, move, SPARE, SPARE_AT)) for at, turn, move in rises]
brace = posed(1.6, {
    "torso": [(0, REST), *((at, turn) for at, turn, _ in rises)], "move": [(0, STANDS), *((at, move) for at, _, move in rises)],
    "head": [(0, (0, 0, 0)), (0.14, (-8, 0, 20)), (0.35, (-6, 0, -8)), (0.86, (-8, 0, -10)), (1, (16, 0, 8))],
    "gun": [(0, LOWERED), *spare], "free": [(0, 0), (0.14, 1), (1, 1)], "hand": still(ROD), "out": [(0, 0), (0.14, 0), (0.35, 1), (1, 1)],
    "rod": [(0, UP), *((0.35 + i * 0.05, (UP[0] + 1.6 * (-1) ** i, *UP[1:])) for i in range(11)), (1, DOWN)], **g.WIDE,
}, poses=32)
rests = [(0, OVER, (0, 2, -9)), *((0.04 + i * 0.04, (OVER[0] + 0.8 * (-1) ** i, 0, -8), (0, 2, -9)) for i in range(19)), (0.9, (-8, 0, 0), (0, 0, -2)), (1, REST, STANDS)]
quake = posed(2.4, {
    "torso": [(at, turn) for at, turn, _ in rests], "move": [(at, move) for at, _, move in rests],
    "head": [(0, (18, 0, 8)), (0.3, (26, 0, 18)), (0.6, (26, 0, -10)), (0.8, (18, 0, 8)), (1, (0, 0, 0))],
    "gun": [(at, world(turn, move, SPARE, SPARE_AT)) for at, turn, move in rests[:-1]] + [(1, LOWERED)],
    "free": [(0, 1), (0.92, 1), (1, 0)], "hand": still(ROD), "out": [(0, 1), (0.8, 1), (0.92, 0), (1, 0)], "rod": still(DOWN), **g.WIDE,
}, poses=48)
# The gun ends on its side, as the drum below it is wide.
die = g.dying(body, [(0, (*AIMS,)), (0.25, (-30, 30, 14, 20, 16, 30)), (0.45, (-4, 84, 24, 27, 14, 10)), (1, (0, 90, 28, 30, 12, 6))],
              [np.array((x, y, z), float) for x in (-5.5, 5.5) for y in (-17, 57) for z in (-16, 6)])
clips = dict(stand=stand, walk=walk, run=run, startled=startled, aim=aim, shoot=shoot, hurt=hurt, die=die, reload=reload, brace=brace, quake=quake)
for own in clips.values():
    own["tracks"] = [track for track in own["tracks"] if track["part"] not in ("barrels", "grasp")]
    own["tracks"].append({"part": "grasp", "keys": [[0, [90, 0, 0]]]})


def like_the_gun(x, y, z):
    """About as large as what he has in his hand, for the pictures of this file alone."""
    dx, dy, dz = x + 0.5 - GUN[0], y - GUN[1], z + 0.5 - GUN[2]
    drum = abs(dx) < 5.3 and 7 <= dy < 14 and -16 < dz < -1
    return PLATE[0] if abs(dx) < 1.4 and -17 <= dy < 36 and 0 < dz < 6 or drum or abs(dx) < 1 and 36 <= dy < 57 and 2 < dz < 4.4 else 0


if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/engineer", "engineer", "The Engineer", parts, clips)
    next(part for part in parts if part.name == "torn").hidden = True
    print(posing.lowest(body, clips))
    if len(sys.argv) > 2:
        shown = parts + [Part("proxy", (GUN[0] - 6, -12, 23), (GUN[0] + 6, 64, 48), GUN, "gun").fill(like_the_gun)]
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 270)] + [("walk", 0.3, 30), ("run", 0.3, 60)]
        views += [("aim", 1.4, v) for v in (0, 90, 270)] + [("shoot", 0, 30), ("startled", 0.3, 30), ("die", 2.0, 60)]
        views += [("reload", t, 30) for t in (0.6, 1.0, 2.2, 3.4, 4.2, 4.9)]
        views += [("brace", t, 30) for t in (0.2, 0.6, 1.2, 1.6)] + [("quake", 1.0, 270), ("quake", 2.2, 30)]
        posing.sheet(sys.argv[2], shown, clips, views, 4, 104)
