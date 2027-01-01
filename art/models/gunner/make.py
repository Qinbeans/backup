"""make.py PACK [PICTURE]: the gunner, a boss. Padded from the neck to the knees, with a steel helmet
and a cloth over his face, a box of drums as large as a child on his back, and a gun of the pack at
his hip.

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
    """More for the gun, on a frame on his back."""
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


# The gun is one of the pack, which the game puts into his hand. Here is only where its grip is, with the gun
# pointing ahead at rest.
GUN = (13, 6, 40)


def core(x, y, z):
    return DARK


parts = [
    him.torso(torso),
    Part("coat", (-18, -12, 44), (18, 12, 75), (0, 0, 44), "torso").fill(coat),
    him.head(head),
    Part("helmet", (-7, -6, 77), (7, 10, 88), (0, 2, 78), "head").fill(helmet),
    Part("box", (-10, -21, 46), (10, -9, 76), (0, -9, 50), "torso").fill(box),
    *him.limbs(arm, leg),
    Part("gun", (12, 5, 39), (14, 7, 41), GUN, "torso").fill(core),
    # A gun points down in a hand that hangs, so this is turned by a right angle in every clip.
    Part("grasp", (12, 5, 39), (14, 7, 41), GUN, "gun", {"hand": GUN}).fill(core),
]

def armour():
    """What he has on over the coat: shields at the shoulders, painted like the helmet, pads on the thighs with rounds before
    them, and a vest below it all, which shows at the throat and under the hem. Filled last, so that the dirt on the
    others stays where it was. Not made for whoever only borrows from this file."""
    pad, fold = [ink(66, 70, 54), ink(58, 62, 48), ink(74, 78, 60)], ink(40, 42, 34)
    vest, seam = [ink(50, 54, 60), ink(44, 48, 54), ink(56, 60, 66)], ink(32, 34, 38)

    def steel():
        return SCRAPE if b.rng.random() < 0.05 else pick(HELMET)

    def sleeve(off, out, y, z):
        # One tall shield on the outside, bent around the arm, over a thick pad.
        wide = 8.2 - max(0, 56 - z) * 0.8 - max(0, z - 70) * 1.1
        if 2.2 < np.hypot(out, y * 0.72) - 5.4 <= 3.6 and out > 2 and 53 <= z < 75 and abs(y) < wide:
            if abs(y) > wide - 1.3 or z in (53, 74):
                return EDGE
            if 60 <= z < 63:
                return LABEL if (int(y + 20) + z) % 4 < 2 else DARK   # a warning, for whoever gets near the gun
            return steel()
        top = z < 70 or np.hypot(out, y) < 7.4 - (z - 69) * 1.3
        if 52 <= z < 73 and off <= (1.9 if z < 69 else 5) and top:
            return fold if z in (52, 57, 62, 67) else pick(pad)
        return 0

    def skirt(off, out, y, z):
        around = np.degrees(np.arctan2(y, out))
        low = 26 if y > -3 else 29
        if z < low or z >= 41 or out < -3:
            return 0
        if off <= 1.8:
            return pick(STRAP) if z >= 39 else fold if z in (low, 32) or int(around + 180) % 36 < 4 else pick(pad)
        # A plate on the outside, and rounds in loops below it.
        if off <= 2.9 and 33 <= z < 39 and -50 < around < 80:
            return EDGE if z in (33, 38) or not -42 < around < 72 else steel()
        if off <= 2.9 and 28 <= z < 32 and -20 < around < 100 and int(around + 180) % 12 < 7:
            return TIP if z == 31 else pick(STRAP) if z == 29 else pick(BRASS)
        return 0

    def undervest(x, y, z):
        side = abs(x + 0.5)
        if 69 <= z < 73:                                              # a guard for the throat, inside the collar
            ring = b.rounded(x, y, 0, 1, 5.8, 5.6, 2.4) and not b.rounded(x, y, 0, 1.5, 5.1, 5.0, 2)
            return seam if ring and z == 72 else pick(vest) if ring else 0
        if not 39 <= z < 44 or in_torso(x, y, z) <= 1 or in_torso(x, y, z, 1.1) > 1:
            return 0
        return seam if z == 39 or int(side) % 4 == 3 else pick(vest)

    return [*him.sleeves(sleeve), *him.skirts(skirt),
            Part("undervest", (-13, -11, 38), (13, 11, 75), (0, 0, 44), "torso").fill(undervest)]


FORE = np.array((0, 14, 1.0))                                         # where his left hand has it, from the grip


def world(torso, move, turn, at):
    """A turn and a place as seen from his body, as they are in the whole."""
    him_ = posing.Body((0, 0, HIP), torso, move)
    return (*posing.angles(him_.turn @ turned(*turn)), *him_.at(at))


def holds(body, now):
    """`gun` is how that is turned and where its grip is, whatever his body does."""
    gun, now = now["gun"], {k: v for k, v in now.items() if k != "gun"}
    turn = turned(*gun[:3])
    back = lambda at: body.turn.T @ (at - body.joint - body.move) + body.joint
    right, left = back(gun[3:]), back(gun[3:] + turn @ FORE)
    MOVES.append(right - GUN)
    # A fist is around what it holds, and that is right in the middle of it.
    fists = {"right": (right, (1.0, -0.6, -0.4)), "left": (left, (-0.8, -0.3, -0.8))}
    return {**now, "gun": posing.angles(body.turn.T @ turn)} | him.reaches(body, fists)


MOVES = []


def with_moves(made):
    n = len(MOVES) - 1
    held(made, "gun", [(i / n, move) for i, move in enumerate(MOVES)])
    MOVES.clear()
    return made


def still(v):
    return [(0, v)]


def posed(seconds, keys, loop=False, poses=None):
    poses = poses or max(2, round(seconds * b.POSES))
    return with_moves(him.walker.posed(seconds, {k: list(v) for k, v in keys.items()}, loop, poses, holds))


# Before his belly and across it, as seen from his body, so that both arms get around it; and at his hip, with that side back.
LOW, LOW_AT = (4, 0, 52), (9, 14, 47)
REST, OFF = (-3, 0, 0), (0, 0, -0.6)
LOWERED = world(REST, OFF, LOW, LOW_AT)
AIMS = (0, 0, 3, 13, 13, 47)
KICK = (4, 0, 5, 13, 10, 47.5)
SIDEWAYS, INTO = (-8, 0, -36), (0, 1, -5)
ASIDE = (6, 0, 32)                                                    # his head


def carried(lean):
    def rest(body, swing, beat):
        at = (*posing.angles(body.turn @ turned(LOW[0] + 2 * beat, 0, LOW[2] + 2 * swing)), *body.at(LOW_AT))
        return holds(body, {"gun": np.array(at), "head": (-lean * 0.7, 0, -2 * swing)})
    return rest


def at_rest(*all_):
    """The gun before him while his body is turned and moved like this: (time, turn, move)."""
    return [(at, world(turn, move, LOW, LOW_AT)) for at, turn, move in all_]


WALK, RUN = 25, 29                                                    # voxels from one step to the next
walk = with_moves(him.gait(1.0, WALK * 2, 0.64, 1, 3, 1, 38.0, -3, 3.5, 3, 0.8, carried(-3)))
run = with_moves(him.gait(1.0, RUN * 2, 0.60, 1, 4, 2, 37.4, -6, 4.5, 4, 1.2, carried(-6)))
FEET = {"foot_left": still((-10, 4, 0)), "foot_right": still((10, -4, 0))}
WIDE = {"foot_left": still((-11, 11, 0)), "foot_right": still((11, -10, 0))}
# He breathes slowly under all of it, shifts the box on his back, and turns his gun to wherever he looks.
breathes = [(0, (-3, -1.5, 0), (1.6, 0, -0.7)), (0.14, (-1, -1.5, 8), (1.6, 0, -0.4)), (0.32, (-3, -1.5, 8), (1.6, 0, -0.7)), (0.44, (-8, 0, 0), (0, 0, -2)),
            (0.48, (1, 1.5, 0), (-1.6, 0, 0)), (0.54, (-3, 1.5, 0), (-1.6, 0, -0.7)), (0.68, (-1, 1.5, -10), (-1.6, 0, -0.65)), (0.86, (-3, 1.5, -10), (-1.6, 0, -0.6)), (1, (-3, -1.5, 0), (1.6, 0, -0.7))]
stand = posed(9.0, {
    "torso": [(at, turn) for at, turn, _ in breathes], "move": [(at, move) for at, _, move in breathes], "gun": at_rest(*breathes),
    "head": [(0, (0, 0, 0)), (0.12, (0, 0, 24)), (0.32, (0, 0, 24)), (0.44, (6, 0, 0)), (0.54, (0, 0, 0)), (0.66, (0, 0, -24)), (0.86, (0, 0, -24)), (1, (0, 0, 0))], **FEET,
}, True, 60)
jolt = [(0, REST, OFF), (0.5, (4, 0, -6), OFF), (1, REST, OFF)]
startled = posed(0.6, {
    "torso": [(at, turn) for at, turn, _ in jolt], "move": [(at, move) for at, _, move in jolt], "head": [(0, (0, 0, 0)), (0.5, (8, 0, 6)), (1, (0, 0, 0))],
    "gun": at_rest(*jolt), **FEET,
})
# He plants his feet, turns his left side to whoever it is, and takes aim: that takes long enough to get away.
aim = posed(1.4, {
    "torso": [(0, REST), (0.2, (3, 0, -8)), (0.45, SIDEWAYS), (1, SIDEWAYS)], "move": [(0, OFF), (0.45, INTO), (1, INTO)],
    "head": [(0, (0, 0, 0)), (0.45, ASIDE), (1, ASIDE)],
    "gun": [(0, LOWERED), (0.45, AIMS), (0.8, (0.6, 0, 3.6, *AIMS[3:])), (1, AIMS)],
    "foot_left": [(0, (-10, 4, 0)), (0.15, (-10, 8, 4)), (0.3, (-11, 11, 0)), (1, (-11, 11, 0))], "foot_right": [(0, (10, -4, 0)), (0.3, (10, -4, 0)), (0.4, (11, -8, 3)), (0.5, (11, -10, 0)), (1, (11, -10, 0))],
})
# From one shot on. Those that follow begin it again.
shoot = posed(2.6, {
    "torso": [(0, (-5, 0, -39)), (0.05, SIDEWAYS), (0.3, SIDEWAYS), (0.6, REST), (1, REST)], "move": [(0, (0, -0.5, -5)), (0.05, INTO), (0.3, INTO), (0.6, OFF), (1, OFF)],
    "head": [(0, (3, 0, 35)), (0.05, ASIDE), (0.3, ASIDE), (0.6, (0, 0, 0)), (1, (0, 0, 0))], "gun": [(0, KICK), (0.05, AIMS), (0.3, AIMS), (0.6, LOWERED), (1, LOWERED)], **WIDE,
})
hit = [(0, (8, -4, -12), (0, -2, -3)), (1, (-2, 0, 0), OFF)]
hurt = posed(0.14, {
    "torso": [(at, turn) for at, turn, _ in hit], "move": [(at, move) for at, _, move in hit], "head": [(0, (-12, -8, 0)), (1, (0, 0, 0))], "gun": at_rest(*hit), **FEET,
})


# It comes to lie on its side.
FALLS = [(0, AIMS), (0.25, (-24, 30, 14, 20, 16, 26)), (0.45, (0, 84, 24, 32, 14, 8)), (1, (0, 88, 28, 35, 12, 4))]
CORNERS = [np.array((x, y, z), float) for x in (-3.6, 3.6) for y in (-16, 34) for z in (-9, 12)]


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
for own in clips.values():
    own["tracks"].append({"part": "grasp", "keys": [[0, [90, 0, 0]]]})


def like_the_gun(x, y, z):
    """About as large as what he has in his hand, for the pictures of this file alone."""
    dx, dy, dz = x + 0.5 - GUN[0], y - GUN[1], z + 0.5 - GUN[2]
    drum = abs(dx) < 4 and 6 <= dy < 12 and -9 < dz < 0
    return EDGE if abs(dx) < 1.3 and -13 <= dy < 27 and 0 < dz < 5 or drum else 0


if __name__ == "__main__":
    worn_over = armour()
    posing.save(b, Path(sys.argv[1]) / "npcs/gunner", "gunner", "Gunner", parts + worn_over, clips)
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        parts[-1] = Part("grasp", (8, -8, 30), (18, 34, 46), GUN, "gun").fill(like_the_gun)
        parts += worn_over
        for own in clips.values():
            own["tracks"].pop()
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 30)] + [("stand", 0, 215), ("startled", 0.3, 30)]
        views += [("run", i / 6, 90) for i in range(6)]
        views += [("aim", 0.3, 60), ("aim", 1.4, 0), ("aim", 1.4, 90), ("aim", 1.4, 30), ("shoot", 0.0, 60), ("shoot", 1.6, 60)]
        views += [("die", t, 60) for t in (0.3, 0.8, 1.2, 1.4, 1.65, 2.0)]
        posing.sheet(sys.argv[2], parts, clips, views, 4, 104)
