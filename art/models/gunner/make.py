"""make.py PACK [PICTURE]: the gunner, a boss. Padded from the neck to the knees, with a steel helmet
and a cloth over his face, a box of rounds as large as a child on his back, and at his hip a gun
with three barrels that belongs on a stand.

His body comes from ../giant.py."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from giant import GRIP, HIP, Giant, held, in_torso
from posing import turned

him = Giant(67, ankles=True)
b = him.b
ink, pick, worn, Part = b.ink, b.pick, b.worn, b.Part

COAT = [ink(82, 88, 64), ink(74, 80, 58), ink(90, 96, 70)]            # olive, thick and quilted
STITCH = ink(54, 58, 44)
GRIME = [ink(52, 52, 42), ink(60, 58, 46)]
TROUSERS = [ink(62, 62, 60), ink(54, 54, 54), ink(70, 70, 66)]
STRAP = [ink(44, 38, 30), ink(54, 46, 36)]
BOOT = [ink(32, 30, 28), ink(42, 38, 34)]
SOLE = ink(20, 19, 18)
GLOVE = [ink(58, 50, 42), ink(48, 42, 36)]
SKIN = [ink(176, 134, 112), ink(166, 125, 104)]
CLOTH = [ink(48, 46, 46), ink(40, 38, 40)]                            # over his face
HELMET = [ink(92, 98, 84), ink(82, 88, 76), ink(102, 106, 92)]
EDGE = ink(50, 54, 48)
SCRAPE = ink(142, 142, 130)
BROW, EYE, WHITE = ink(54, 38, 30), ink(34, 28, 26), ink(180, 162, 144)
BOX = [ink(104, 96, 62), ink(94, 86, 56), ink(114, 106, 70)]
LABEL = ink(206, 190, 120)
RED = ink(150, 44, 30)
STEEL = [ink(72, 74, 78), ink(62, 64, 68), ink(84, 86, 90)]
DARK = ink(34, 36, 38)
WORN = ink(140, 142, 142)
BRASS = [ink(198, 156, 66), ink(172, 132, 52)]
TIP = ink(150, 84, 48)


def torso(x, y, z, _):
    side = abs(x + 0.5)
    if z < 44:
        return pick(STRAP) if z >= 41 else worn(x, y, z, TROUSERS, GRIME, 0.1)
    return worn(x, y, z, COAT, GRIME, 0.08)


def coat(x, y, z):
    """Quilted, thicker than he is, with a collar up to his ears and a skirt behind."""
    side = abs(x + 0.5)
    if z >= 70:
        ring = b.rounded(x, y, 0, 1, 7.4, 7.2, 2.4) and not b.rounded(x, y, 0, 1, 5.8, 5.6, 2.4)
        return 0 if not ring or z >= 75 or y > 4 and side < 3 else STITCH if z == 74 else pick(COAT)
    if in_torso(x, y, z, 1.8) > 1 or in_torso(x, y, z, 0) <= 1:
        return 0
    if side < 0.7 and y > 0:
        return STITCH
    # Two belts of rounds, crossed on his chest.
    cross = abs(abs(side - (z - 48) * 0.62)) < 1.7
    if y > 0 and cross and z < 69:
        return pick(BRASS) if (z + x) % 2 else TIP if z % 3 == 0 else pick(STRAP)
    if z % 5 == 0 or (int(side) % 5 == 4 and z % 5 != 2):
        return STITCH
    return worn(x, y, z, COAT, GRIME, 0.1 if z > 48 else 0.25)


def head(side, y, z, x):
    if y >= 3 and z in (78, 79) and side < 4:                         # all one sees of him
        if z == 79 and 1 < side < 3:
            return EYE if side < 2 else WHITE
        return pick(SKIN)
    if y >= 3 and z == 80 and side < 4:
        return BROW if side > 0.9 else pick(SKIN)
    fold = (z * 2 + x) % 7 == 0
    return CLOTH[1] if fold else CLOTH[0]


def helmet(x, y, z):
    y -= 2
    r = 6.0 - max(0, z - 82) ** 1.6 * 0.5
    low = 80 if y > 3 else 77
    dome = z >= low and b.rounded(x, y, 0, 0, r, r + 0.7, 2.3)
    lip = z == low and b.rounded(x, y, 0, 0, 6.8, 7.4, 2.3)
    if not (dome or lip) or b.rounded(x, y, 0, 0, 4.7, 5.3, 2.6) and z < 83:
        return 0
    if z == low:
        return EDGE
    if z in (82,) and abs(x + 0.5) > 4:
        return EDGE
    return SCRAPE if b.rng.random() < 0.06 else pick(HELMET)


def box(x, y, z):
    """What feeds the gun, on a frame on his back."""
    side = abs(x + 0.5)
    if -13 <= y < -9 and 5 < side < 7 and 46 <= z < 76:
        return EDGE
    if not (side < 10 and -21 <= y < -11 and 50 <= z < 74):
        return 0
    if z in (50, 73) or side > 9 and y in (-21, -12) or z == 66:
        return EDGE
    if y == -21 and 56 <= z < 62 and side < 6:
        return RED if z in (58, 59) and side < 5 and x % 3 else LABEL
    if y == -21 and z in (67, 68) and side < 2:
        return WORN                                                   # the catch of the lid
    return SCRAPE if b.rng.random() < 0.03 else pick(BOX)


def belt(x, y, z):
    """From the box to the gun, around his right side."""
    way = ((14, -14, 54), (20, -8, 50), (22, 0, 46), (18, 8, 42), (14, 12, 41))
    p = np.array((x, y, z)) + 0.5
    for i, (one, two) in enumerate(zip(way, way[1:])):
        one, two = np.array(one, float), np.array(two, float)
        along = np.clip((p - one) @ (two - one) / ((two - one) @ (two - one)), 0, 1)
        off = np.abs(p - one - (two - one) * along)
        if off[0] < 1.3 and off[1] < 1.6 and off[2] < 2.2:
            return TIP if off[2] > 1.4 else pick(BRASS) if (x + y) % 2 else pick(STRAP)
    return 0


def arm(z, out, dx, dy):
    if z < 37:
        if dy > 1.5 or dx < -2:
            return GLOVE[1] if z % 2 == 0 else GLOVE[0]
        return pick(GLOVE)
    if z in (38, 43) or z in (56, 62, 67):
        return STITCH
    if 45 <= z < 52 and dy < -2:
        return pick(GRIME)
    return worn(0, 0, z, COAT, GRIME, 0.1)


def leg(z, out, dx, dy):
    if z < 9:
        return SOLE if z < 2 else pick(STRAP) if z in (5, 8) else pick(BOOT)
    if 14 <= z < 25 and dy > 1.5:                                     # pads on the knees
        return EDGE if z in (14, 24) else pick(HELMET)
    if z >= 33 and out > 0.9 and abs(dx) > 3 and 33 <= z < 38:
        return pick(STRAP)
    return worn(0, 0, z, TROUSERS, GRIME, 0.25 if z < 14 else 0.1)


# The gun points ahead at rest. Its joint is the grip behind, where his right hand is.
GUN = (13, 6, 40)
BARRELS = (GUN[0], 30, GUN[2])


def gun(x, y, z):
    dx, dy, dz = x + 0.5 - GUN[0], y - GUN[1], z + 0.5 - GUN[2]
    if -3 <= dy < 1 and abs(dx) < 1 and abs(dz) < 4:                  # a grip like that of a spade
        return DARK
    if 1 <= dy < 4 and abs(dx) < 1.6 and 2 < abs(dz) < 4:
        return pick(STEEL)
    if 3 <= dy < 21 and abs(dx) < 4 and abs(dz) < 4.6:                # where it all goes in
        if abs(dx) > 3 and abs(dz) > 3.6:
            return 0
        if dx > 3 and 6 <= dy < 13 and abs(dz) < 2:
            return pick(BRASS)
        return WORN if b.rng.random() < 0.04 else EDGE if dy in (3, 20) or dy == 14 else pick(STEEL)
    if 21 <= dy < 24 and np.hypot(dx, dz) < 4.4:
        return DARK
    if dy in (9, 20) and abs(dx) < 1 and 4 < dz < 10 or 9 <= dy < 21 and abs(dx) < 1.2 and 8.6 < dz < 11:
        return DARK                                                   # the handle on top
    return 0


def barrels(x, y, z):
    dx, dz = x + 0.5 - BARRELS[0], z + 0.5 - BARRELS[2]
    if y in (38, 39, 50, 51) and np.hypot(dx, dz) < 4:
        return EDGE
    for turn in (90, 210, 330):
        cx, cz = 2.3 * np.cos(np.radians(turn)), 2.3 * np.sin(np.radians(turn))
        if np.hypot(dx - cx, dz - cz) < 1.35:
            return DARK if y >= 54 else pick(STEEL[1:]) if y % 9 else WORN
    return 0


parts = [
    him.torso(torso),
    Part("coat", (-18, -12, 44), (18, 12, 75), (0, 0, 44), "torso").fill(coat),
    him.head(head),
    Part("helmet", (-7, -6, 77), (7, 10, 88), (0, 2, 78), "head").fill(helmet),
    Part("box", (-10, -21, 46), (10, -9, 76), (0, -9, 50), "torso").fill(box),
    Part("belt", (12, -17, 38), (25, 15, 58), (14, -14, 54), "torso").fill(belt),
    *him.limbs(arm, leg),
    Part("gun", (GUN[0] - 5, 2, 34), (GUN[0] + 5, 30, 51), GUN, "torso").fill(gun),
    Part("barrels", (GUN[0] - 5, 30, 35), (GUN[0] + 5, 56, 45), BARRELS, "gun", {"nozzle": (GUN[0], 57, 40)}).fill(barrels),
]

TOP = (0, 9, 9)                                                       # the handle for his left hand, from the grip


def holds(body, now):
    turn, move = now.pop("gun"), now.pop("gun_move")
    right = np.array(GUN, float) + move
    left = turned(*turn) @ np.array(TOP, float) + right
    # A fist is around what it holds, and that is right in the middle of it.
    fists = {"right": (right, (1.0, -0.8, -0.2)), "left": (left, (-1.0, -0.3, -0.5))}
    return {**now, "gun": turn} | him.reaches(body, fists)


def still(v):
    return [(0, v)]


def posed(seconds, keys, loop=False, poses=None):
    poses = poses or max(2, round(seconds * b.POSES))
    made = him.walker.posed(seconds, {k: list(v) for k, v in keys.items()}, loop, poses, holds)
    return held(made, "gun", [(i / poses, posing.between(keys["gun_move"], i / poses)) for i in range(poses + 1)])


def spins(clip, turns):
    """The barrels go round so often, as a list of (part of the time, turns)."""
    for track in clip["tracks"]:
        if track["part"] == "barrels":
            clip["tracks"].remove(track)
            break
    n = round(clip["duration"] * b.POSES)
    at, much = zip(*turns)
    keys = [[round(i / n * clip["duration"], 4), [0, round(float(np.interp(i / n, at, much)) * 360, 2), 0]] for i in range(n + 1)]
    clip["tracks"].append({"part": "barrels", "keys": keys})
    return clip


LOW, LOW_MOVE = (-16, 0, 10), (0, 2, 0)
AIMS, AIM_MOVE = (0, 0, 4), (0, 0, 5)


def carried(lean):
    def rest(body, swing, beat):
        return holds(body, {"gun": np.array(LOW, float) + (3 * beat, 0, 2 * swing), "gun_move": np.array(LOW_MOVE, float), "head": (-lean * 0.7, 0, -2 * swing)})
    return rest


def fixed(clip):
    return held(clip, "gun", [(0, LOW_MOVE)])


WALK, RUN = 25, 29                                                    # voxels from one step to the next
walk = fixed(him.gait(1.0, WALK * 2, 0.64, 1, 3, 1, 38.0, -3, 3.5, 3, 0.8, carried(-3)))
run = fixed(him.gait(1.0, RUN * 2, 0.60, 1, 4, 2, 37.4, -6, 4.5, 4, 1.2, carried(-6)))
OFF = (0, 0, -0.6)
FEET = {"foot_left": still((-10, 4, 0)), "foot_right": still((10, -4, 0))}
WIDE = {"foot_left": still((-11, 11, 0)), "foot_right": still((11, -10, 0))}
# He breathes slowly under all of it, shifts the box on his back, and turns his gun to wherever he looks.
stand = posed(9.0, {
    "torso": [(0, (-3, -1.5, 0)), (0.14, (-1, -1.5, 8)), (0.32, (-3, -1.5, 8)), (0.44, (-8, 0, 0)), (0.48, (1, 1.5, 0)), (0.54, (-3, 1.5, 0)), (0.68, (-1, 1.5, -10)), (0.86, (-3, 1.5, -10)), (1, (-3, -1.5, 0))],
    "move": [(0, (1.6, 0, -0.7)), (0.14, (1.6, 0, -0.4)), (0.32, (1.6, 0, -0.7)), (0.44, (0, 0, -2)), (0.48, (-1.6, 0, 0)), (0.54, (-1.6, 0, -0.7)), (0.86, (-1.6, 0, -0.6)), (1, (1.6, 0, -0.7))],
    "head": [(0, (0, 0, 0)), (0.12, (0, 0, 24)), (0.32, (0, 0, 24)), (0.44, (6, 0, 0)), (0.54, (0, 0, 0)), (0.66, (0, 0, -24)), (0.86, (0, 0, -24)), (1, (0, 0, 0))],
    "gun": [(0, LOW), (0.14, (-14, 0, 12)), (0.44, LOW), (0.48, (-12, 0, 10)), (0.54, LOW), (1, LOW)], "gun_move": still(LOW_MOVE), **FEET,
}, True, 60)
startled = posed(0.6, {
    "torso": [(0, (-3, 0, 0)), (0.5, (4, 0, -6)), (1, (-3, 0, 0))], "move": [(0, OFF), (1, OFF)], "head": [(0, (0, 0, 0)), (0.5, (8, 0, 6)), (1, (0, 0, 0))],
    "gun": [(0, LOW), (0.5, (14, 0, 14)), (1, (-6, 0, 6))], "gun_move": [(0, LOW_MOVE), (1, (0, 1, 2))], **FEET,
})
# He plants his feet and leans in, and the barrels get going: that takes long enough to get away.
AIMED = {"torso": (-8, 0, 0), "move": (0, 1, -5), "head": (6, 0, 0)}
aim = spins(posed(1.4, {
    "torso": [(0, (-3, 0, 0)), (0.2, (3, 0, 0)), (0.45, AIMED["torso"]), (1, AIMED["torso"])], "move": [(0, OFF), (0.45, AIMED["move"]), (1, AIMED["move"])],
    "head": [(0, (0, 0, 0)), (0.45, AIMED["head"]), (1, AIMED["head"])],
    "gun": [(0, LOW), (0.2, (10, 0, 6)), (0.45, AIMS), (0.8, (0.6, 0, 4.6)), (1, AIMS)], "gun_move": [(0, LOW_MOVE), (0.45, AIM_MOVE), (1, AIM_MOVE)],
    "foot_left": [(0, (-10, 4, 0)), (0.15, (-10, 8, 4)), (0.3, (-11, 11, 0)), (1, (-11, 11, 0))], "foot_right": [(0, (10, -4, 0)), (0.3, (10, -4, 0)), (0.4, (11, -8, 3)), (0.5, (11, -10, 0)), (1, (11, -10, 0))],
}), [(0, 0), (0.25, 0), (0.5, 0.35), (0.75, 1.3), (1, 3)])
# From one shot on. Those that follow begin it again.
shoot = spins(posed(2.6, {
    "torso": [(0, (-4, 0, -4)), (0.05, AIMED["torso"]), (0.3, AIMED["torso"]), (0.6, (-3, 0, 0)), (1, (-3, 0, 0))], "move": [(0, (0, -1, -5)), (0.05, AIMED["move"]), (0.3, AIMED["move"]), (0.6, OFF), (1, OFF)],
    "head": [(0, (3, 0, 3)), (0.05, AIMED["head"]), (0.3, AIMED["head"]), (0.45, (-14, 0, -10)), (0.8, (-14, 0, -10)), (1, (0, 0, 0))],
    "gun": [(0, (4, 0, 6)), (0.05, AIMS), (0.3, AIMS), (0.5, (-22, 0, 14)), (0.8, (-24, 0, 14)), (1, LOW)], "gun_move": [(0, (0, -3, 5)), (0.05, AIM_MOVE), (0.3, AIM_MOVE), (0.5, LOW_MOVE), (1, LOW_MOVE)], **WIDE,
}), [(0, 0.17), (0.05, 0.6), (0.3, 1.7), (0.6, 2.2), (0.75, 2.33), (1, 2.33)])
hurt = posed(0.14, {
    "torso": [(0, (8, -4, -12)), (1, (-2, 0, 0))], "move": [(0, (0, -2, -3)), (1, OFF)], "head": [(0, (-12, -8, 0)), (1, (0, 0, 0))],
    "gun": [(0, (12, 0, -10)), (1, LOW)], "gun_move": still(LOW_MOVE), **FEET,
})


FALLS = [(0, (*AIMS, 13, 8, 44)), (0.25, (-30, 0, 14, 20, 16, 26)), (0.45, (-2, 0, 24, 27, 14, 8)), (1, (0, 0, 28, 30, 12, 6))]
CORNERS = [np.array((x, y, z), float) for x in (-4, 4) for y in (-3, 50) for z in (-4.6, 4.6)]


def dying(body=None, falls=FALLS, corners=CORNERS):
    """He sinks to his knees, and the box pulls him over on his back. `falls`: how the gun is turned and where its
    grip is, from hand to floor. `corners` are those of the gun."""
    keys = {
        "torso": [(0, (6, 0, 0)), (0.25, (-16, 0, 0)), (0.45, (-6, 0, 0)), (0.6, (18, 0, 0)), (0.8, (66, 0, -4)), (0.86, (62, 0, -4)), (1, (66, 0, -5))],
        "head": [(0, (14, 0, 0)), (0.25, (-22, 0, 0)), (0.45, (12, 0, 0)), (0.8, (10, 0, 0)), (1, (-26, 0, 24))],
        "leg_left": [(0, (8, 0, 0)), (0.25, (40, 0, 0)), (0.45, (14, 0, 0)), (0.6, (22, 0, 0)), (0.8, (40, 6, 0)), (1, (44, 12, 0))],
        "shin_left": [(0, (-14, 0, 0)), (0.25, (-98, 0, 0)), (0.45, (-100, 0, 0)), (0.6, (-112, 0, 0)), (0.8, (-76, 0, 0)), (1, (-62, 0, 0))],
        "leg_right": [(0, (0, 0, 0)), (0.25, (34, 0, 0)), (0.45, (8, 0, 0)), (0.6, (16, 0, 0)), (0.8, (22, -4, 0)), (1, (20, -8, 0))],
        "shin_right": [(0, (-14, 0, 0)), (0.25, (-94, 0, 0)), (0.45, (-96, 0, 0)), (0.6, (-108, 0, 0)), (0.8, (-30, 0, 0)), (1, (-12, 0, 0))],
        "arm_left": [(0, (50, 10, 0)), (0.3, (30, 20, 0)), (0.6, (60, 40, 0)), (0.8, (40, 60, 0)), (1, (6, 66, 0))], "forearm_left": [(0, (50, 0, 0)), (0.6, (20, 0, 0)), (1, (14, 0, 0))],
        "arm_right": [(0, (30, -10, 0)), (0.3, (20, -20, 0)), (0.6, (60, -36, 0)), (0.8, (36, -56, 0)), (1, (4, -62, 0))], "forearm_right": [(0, (60, 0, 0)), (0.6, (24, 0, 0)), (1, (16, 0, 0))],
    }
    moves = {"torso": [(0, (0, 0, -1)), (0.25, (0, 0, -16)), (0.45, (0, 0, -19)), (0.6, (0, -2, -19)), (0.8, (0, -8, -24)), (1, (0, -8, -24))]}
    seconds, n = 2.0, 24
    moves["torso"] = posing.on_floor(body or parts[:-2], b.clip(seconds, keys, moves), "torso")
    line = lambda keys, at: np.array([np.interp(at, [k[0] for k in keys], [k[1][i] for k in keys]) for i in range(3)])
    # The gun slips out of his hands, and lies on the floor beside him.
    turns, ways = [], []
    for i in range(n + 1):
        at = i / n
        body = posing.Body((0, 0, HIP), line(keys["torso"], at), line(moves["torso"], at))
        now = posing.between(falls, at)
        own, where = turned(*now[:3]), now[3:].copy()
        where[2] += max(0, -min((own @ c + where)[2] for c in corners))
        turns.append((at, tuple(posing.angles(body.turn.T @ own).tolist())))
        ways.append((at, body.turn.T @ (where - body.move - body.joint) + body.joint - np.array(GUN, float)))
    for i in range(1, n + 1):                                         # the short way round
        before, now = np.array(turns[i - 1][1]), np.array(turns[i][1])
        turns[i] = turns[i][0], tuple((now + 360 * np.round((before - now) / 360)).tolist())
    keys["gun"] = turns
    return held(b.clip(seconds, keys, moves), "gun", ways)


clips = dict(stand=stand, walk=walk, run=run, startled=startled, aim=aim, shoot=shoot, hurt=hurt, die=dying())

if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/gunner", "gunner", "Gunner", parts, clips)
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 30)] + [("stand", 0, 215), ("startled", 0.3, 30)]
        views += [("run", i / 6, 90) for i in range(6)]
        views += [("aim", 0.3, 60), ("aim", 1.4, 0), ("aim", 1.4, 90), ("aim", 1.4, 30), ("shoot", 0.0, 60), ("shoot", 1.6, 60)]
        views += [("die", t, 60) for t in (0.3, 0.8, 1.2, 1.4, 1.65, 2.0)]
        posing.sheet(sys.argv[2], parts, clips, views, 4, 104)
