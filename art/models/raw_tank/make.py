"""make.py PACK [PICTURE]: Raw Tank, the boss of the Quarry. A sunburnt man in dusty dungarees, with a wide hard hat, a cloth down
his neck and leather gloves. In his left hand is the bucket of a digger, teeth down, which hides nearly all of him from the
front, and which he slams into the ground. In his right is a launcher, which is a gun of the pack. Nothing is on his back. Run
../mending/mend.py after this.

The body comes from ../giant.py. What he holds is posed as it stands in the room and not as seen from his chest, so
that the bucket stays where shots meet it however he sways."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from giant import HIP, Giant, held, in_torso
from posing import turned

who = Giant(57, ankles=True)
b = who.b
ink, pick, worn, Part = b.ink, b.pick, b.worn, b.Part

SKIN = [ink(188, 108, 78), ink(176, 98, 70), ink(196, 118, 86)]       # too long in the sun
BURNT = [ink(170, 76, 58), ink(160, 70, 54)]
SHIRT = [ink(196, 184, 160), ink(182, 168, 142), ink(206, 196, 174)]
SWEAT = [ink(150, 136, 110), ink(140, 126, 102)]
DENIM = [ink(82, 98, 122), ink(74, 90, 112), ink(92, 108, 130)]
DUST = [ink(158, 142, 114), ink(144, 128, 102), ink(170, 154, 126)]
SEAM = ink(56, 66, 84)
BRASS = ink(190, 156, 78)
LEATHER = [ink(152, 112, 62), ink(138, 100, 54), ink(164, 124, 72)]
BOOT = [ink(96, 66, 42), ink(84, 58, 36), ink(108, 76, 50)]
SOLE = ink(30, 26, 22)
HAIR = [ink(150, 104, 56), ink(134, 92, 48)]
EYE, IRIS = ink(214, 204, 186), ink(52, 62, 70)
HAT = [ink(214, 190, 124), ink(202, 176, 110), ink(224, 202, 140)]    # it was yellow once
SCRAPE = ink(158, 140, 98)
CLOTH = [ink(220, 210, 188), ink(206, 194, 170)]
CHECK = [ink(172, 62, 50), ink(156, 54, 44)]
YELLOW = [ink(206, 150, 36), ink(192, 138, 32), ink(218, 162, 46)]    # a digger's
RUST = [ink(122, 74, 44), ink(106, 62, 38)]
BARE = [ink(150, 148, 142), ink(136, 134, 128), ink(164, 162, 156)]   # what the rock has polished
IRON = [ink(72, 74, 76), ink(62, 64, 66), ink(84, 86, 88)]
DARK = ink(28, 28, 28)
STRAP = [ink(62, 50, 38), ink(52, 42, 32)]


def torso(x, y, z, _):
    """Dungarees with a bib and straps, over a shirt without sleeves."""
    side = abs(x + 0.5)
    if z < 46 or y >= 0 and z < 61 and side < 8.5:
        if y >= 0 and z == 45 or y >= 0 and z >= 46 and side > 7.4:
            return SEAM
        if y >= 0 and 51 <= z < 57 and side < 4:                      # its pocket
            return SEAM if z in (51, 56) or side > 3 else pick(DENIM)
        return worn(x, y, z, DENIM, DUST, 0.22 if z < 46 else 0.12)
    if y >= 0 and z in (61, 62) and 5 < side < 8:
        return BRASS
    if 5 < side < 8 and (y >= 0 or z >= 46):
        return pick(DENIM)
    if z >= 67 and side < 7 or z >= 70:
        return pick(BURNT if y < 0 else SKIN)
    if y < 0 and np.hypot(side / 5.5, (z - 62) / 9) < 1 + 0.12 * np.sin(x * 1.7 + z):
        return pick(SWEAT)                                            # down his back, which nothing covers
    return worn(x, y, z, SHIRT, DUST, 0.2)


def head(side, y, z, x):
    if y >= 3 and z == 78 and 1 < side < 3.4:
        return IRIS if side < 2.2 else EYE
    if y >= 3 and z == 79 and side < 3.8:
        return HAIR[1]
    if y >= 4 and side < 1 and 76 <= z < 79:
        return pick(BURNT)
    if y >= 3 and (z == 75 and side < 4 or z in (73, 74) and 2.6 < side < 4.4):
        return pick(HAIR)                                             # a moustache that hangs down
    if y < 2 and z >= 76 and side > 3.6 or y < -2:
        return pick(HAIR) if z >= 75 else pick(BURNT)
    return pick(BURNT) if b.rng.random() < 0.3 else pick(SKIN)


def hard_hat(x, y, z):
    """With a brim all around, as wide as that of a straw one."""
    y -= 2
    out = np.hypot((x + 0.5) / 10.6, (y + 0.5) / 11.4)
    if z == 80 and out <= 1 and not b.rounded(x, y, 0, 0, 4.4, 5.0, 2.6) or z == 79 and 0.88 < out <= 1.0:
        return SCRAPE if out > 0.9 and (x * 5 + y * 3) % 11 == 0 else pick(HAT)
    size = 6.4 - max(0, z - 84) ** 1.6 * 0.55
    if not 81 <= z < 88 or not b.rounded(x, y, 0, 0, size, size + 0.7, 2.4) or z < 84 and b.rounded(x, y, 0, 0, 4.7, 5.3, 2.6):
        return 0
    if z == 81:
        return pick(STRAP)
    if abs(x + 0.5) < 1 or z == 87:                                   # a ridge from front to back
        return HAT[2]
    return SCRAPE if (x * 7 + y * 5 + z * 3) % 23 == 0 else pick(HAT)


def cloth(x, y, z):
    """From under the hat down to the shoulders, at the back and the sides."""
    y -= 2
    out = 5.6 + max(0, 79 - z) * 0.22
    if not 66 <= z < 80 or y > 0.5 - max(0, 74 - z) * 0.2:
        return 0
    if not b.rounded(x, y, 0, 0, out + 0.9, out + 0.9, 2.5) or b.rounded(x, y, 0, 0, out - 0.4, out - 0.2, 2.5):
        return 0
    if z == 66 and x % 2:
        return 0
    return pick(CHECK) if (x // 2 + z // 2) % 3 == 0 else pick(CLOTH)


def arm(z, out, dx, dy):
    if z < 41:
        return pick(LEATHER) if z != 40 else SEAM
    if z >= 63:
        return worn(0, 0, z, SHIRT, DUST, 0.2)
    return pick(BURNT) if z >= 58 or b.rng.random() < 0.25 else pick(SKIN)


def leg(z, out, dx, dy):
    if z < 9:
        return SOLE if z < 2 else pick(BARE) if z < 5 and dy > 7 else worn(0, 0, z, BOOT, DUST, 0.15)
    if z < 14:
        return worn(0, 0, z, BOOT, DUST, 0.25)
    if z == 14:
        return SEAM
    if 18 <= z < 25 and dy > 3 and abs(dx) < 3:                       # patched at the knee
        return pick(LEATHER)
    return worn(0, 0, z, DENIM, DUST, 0.34 if z < 30 else 0.18)


# The bucket stands before him. Its joint is the bar across its inside, where his left hand is.
GRIP_L = (-6, 11, 46)
SIDES, LOW, HIGH = (-19, 17), 10, 76


def bucket(x, y, z):
    across = x + 0.5 - (SIDES[0] + SIDES[1]) / 2
    side = abs(across)
    if side > 18:
        return 0
    if abs(z + 0.5 - GRIP_L[2]) < 1.2 and 10 <= y < 13 and side < 17:
        return IRON[0] if y < 12 else 0                               # the bar
    front = 20.5 - ((z - 46) / 30) ** 2 * 5.5                         # its back is round
    if z < LOW + 6:                                                   # five teeth
        tooth = min(abs(across - n) for n in (-16, -8, 0, 8, 16))
        return pick(BARE) if tooth < 0.4 + (z - LOW) * 0.42 and front - 2.6 <= y < front else 0
    is_cheek = side > 16.4 and 12 + max(0, abs(z - 44) - 24) * 0.8 <= y < front
    is_back = front - 2.2 <= y < front
    is_lug = 3.5 < side < 6.5 and 50 <= z < 64 and front <= y < front + 3.6 - abs(z + 0.5 - 57) * 0.35
    if is_lug:
        return DARK if abs(z + 0.5 - 57) < 1.6 and y < front + 2.2 else pick(IRON)
    if not (is_cheek or is_back):
        return 0
    if z < LOW + 12 or z < LOW + 16 and (x * 3 + z) % 5 < 2:
        return pick(BARE)
    if z in (HIGH - 1, HIGH - 2):
        return pick(IRON)
    if y < front - 1.2 and is_back:
        return pick(RUST)                                             # inside nobody painted it again
    if side < 1.5 and z < 50 or z in (34, 35):                        # ribs welded on
        return pick(IRON)
    rusty = np.sin(x * 0.9 + z * 0.35) + np.sin(z * 0.7 - x * 0.4)
    return pick(RUST) if rusty > 1.72 or z < LOW + 22 and rusty > 0.9 else pick(BARE) if (x * 11 + z * 5) % 37 == 0 else pick(YELLOW)


GRIP_R = (20, 6, 36)                                                   # where the grip of the launcher is


parts = [
    who.torso(torso),
    who.head(head),
    Part("hard_hat", (-11, -10, 79), (11, 14, 88), (0, 2, 78), "head").fill(hard_hat),
    Part("cloth", (-10, -8, 66), (10, 4, 80), (0, 2, 78), "head").fill(cloth),
    *who.limbs(arm, leg),
    Part("bucket", (SIDES[0] - 0, 10, LOW), (SIDES[1], 24, HIGH), GRIP_L, "torso").fill(bucket),
    # What he fires is a gun of the pack, which the game puts into his hand. Here is only where its grip is.
    Part("launcher", (19, 5, 35), (21, 7, 37), GRIP_R, "torso").fill(lambda x, y, z: DARK),
    # A gun points down in a hand that hangs, so this is turned by a right angle in every clip.
    Part("grasp", (19, 5, 35), (21, 7, 37), GRIP_R, "launcher", {"hand": GRIP_R}).fill(lambda x, y, z: DARK),
]
RESTS = {"bucket": np.array(GRIP_L, float), "launcher": np.array(GRIP_R, float)}
ELBOWS = {"left": (-1.0, -0.5, -0.4), "right": (1.0, -0.8, -0.2)}     # which way they point
UP, UP_AT = (0, 0, 0), GRIP_L
READY, READY_AT = (52, 0, 4), (21, 8, 46)                             # its muzzle beside his face
ways = {name: [] for name in RESTS}


def holds(body, now):
    """Turns what he holds as it stands in the room into turns as seen from his chest, and puts his hands there."""
    grips, turns = {}, {}
    for name, rest in RESTS.items():
        turn, at = now.pop(name), np.array(now.pop(f"{name}_at"), float)
        own = body.turn.T @ (at - body.move - body.joint) + body.joint
        ways[name].append(own - rest)
        grips[name], turns[name] = own, posing.angles(body.turn.T @ turned(*turn))
    fists = {"left": (grips["bucket"], ELBOWS["left"]), "right": (grips["launcher"], ELBOWS["right"])}
    return {**now, **turns} | who.reaches(body, fists)


def carrying(make):
    """A clip in which he holds all that."""
    for way in ways.values():
        way.clear()
    clip = make()
    for name, way in ways.items():
        held(clip, name, [(i / (len(way) - 1), own) for i, own in enumerate(way)])
    return clip


def still(v):
    return [(0, v)]


def posed(seconds, keys, loop=False, poses=None):
    poses = poses or max(2, round(seconds * b.POSES))
    return carrying(lambda: who.walker.posed(seconds, {k: list(v) for k, v in keys.items()}, loop, poses, holds))


def carried(lean, bumps):
    def rest(body, swing, beat):
        return holds(body, {"launcher": np.array(READY, float) + (0.7 * beat, 0, 0), "launcher_at": np.array(READY_AT, float) + (0, -0.8 * swing, 0.5 * bumps * beat),
                            "bucket": np.array(UP, float) + (0, 1.2 * swing, 0), "bucket_at": np.array(UP_AT, float) + (0, 0, bumps * beat),
                            "head": (-lean * 0.7, 0, -2 * swing)})
    return rest


WALK, RUN = 24, 28                                                    # voxels from one step to the next
walk = carrying(lambda: who.gait(1.0, WALK * 2, 0.64, 1, 3, 1, 38.0, -3, 4, 3, 0.8, carried(-3, 0.5)))
run = carrying(lambda: who.gait(1.0, RUN * 2, 0.60, 1, 4, 2, 37.4, -8, 5, 5, 1.3, carried(-8, 1.0)))
OFF = (0, 0, -1.6)
FEET = {"foot_left": still((-10, 4, 0)), "foot_right": still((10, -4, 0))}
WIDE = {"foot_left": still((-11, 8, 0)), "foot_right": still((11, -7, 0))}
BY_HIM = {"launcher": still(READY), "launcher_at": still(READY_AT)}
# He stands the bucket on its teeth, and leans on it.
DOWN_AT = (-6, 13, 36.5)
stand = posed(5.0, {
    "torso": [(0, (-6, 0, 0)), (0.5, (-4, 0, 3)), (1, (-6, 0, 0))], "move": [(0, OFF), (0.5, (1, 0, -1)), (1, OFF)],
    "head": [(0, (2, 0, 0)), (0.2, (2, 0, 30)), (0.4, (2, 0, 30)), (0.6, (4, 0, -30)), (0.8, (4, 0, -30)), (1, (2, 0, 0))],
    "bucket": still((3, 0, 0)), "bucket_at": still(DOWN_AT), "launcher": [(0, (48, 0, 5)), (0.5, (49, 0, 5)), (1, (48, 0, 5))], "launcher_at": still((21.5, 7, 47.5)), **FEET,
}, True, 60)
startled = posed(0.7, {
    "torso": [(0, (-6, 0, 0)), (0.5, (5, 0, -8)), (1, (-4, 0, 0))], "move": [(0, OFF), (1, OFF)], "head": [(0, (2, 0, 0)), (0.5, (8, 0, 8)), (1, (0, 0, 0))],
    "bucket": [(0, (3, 0, 0)), (0.5, (-8, 0, 0)), (1, UP)], "bucket_at": [(0, DOWN_AT), (0.5, (-6, 14, 50)), (1, UP_AT)],
    "launcher": [(0, (48, 0, 5)), (1, READY)], "launcher_at": [(0, (21.5, 7, 47.5)), (1, READY_AT)], **FEET,
})
# The bucket goes back and up beside his head, its teeth ahead, and trembles there for all to see. Then it comes down.
HIGH_UP, HIGH_AT = (118, 0, 4), (-35, 6, 71)
HALF, HALF_AT = (92, 0, 4), (-14, 22, 62)
IN, IN_AT = (38, 0, 0), (-6, 29, 23)
OUT_R, OUT_R_AT = (34, 0, -16), (25, 3, 47)                            # the other hand is out of the way then
brace = posed(1.1, {
    "torso": [(0, (-4, 0, 0)), (0.35, (8, 0, 20)), (0.92, (13, 0, 26)), (1, (-6, 0, 10))], "move": [(0, OFF), (0.35, (0, -1, -1)), (0.92, (0, -2.5, -1.4)), (1, (0, 0, -4))],
    "head": [(0, (0, 0, 0)), (0.35, (-8, 0, -18)), (0.92, (-14, 0, -24)), (1, (0, 0, -10))],
    "bucket": [(0, UP), (0.2, (50, 0, 14)), (0.42, HIGH_UP), (0.92, HIGH_UP), (1, HALF)],
    "bucket_at": [(0, UP_AT), (0.2, (-17, 14, 58)), *((0.42 + i * 0.05, (-35 + 0.35 * (-1) ** i, 6, 70 + i * 0.25 + 0.45 * (-1) ** i)) for i in range(11)), (1, HALF_AT)],
    "launcher": [(0, READY), (0.4, OUT_R), (1, OUT_R)], "launcher_at": [(0, READY_AT), (0.4, OUT_R_AT), (1, OUT_R_AT)],
    **WIDE,
}, poses=22)
# In, and there it sticks. He leans on it until the ground is still, and then has to pull it out again.
quake = posed(2.4, {
    "torso": [(0, (-14, 0, 4)), (0.02, (-36, 0, -8)), (0.06, (-33, 0, -7)), (0.12, (-35, 0, -8)), (0.5, (-34, 0, -8)), (0.6, (-26, 0, 0)), (0.66, (-31, 0, -4)), (0.76, (-14, 0, 8)), (1, (-4, 0, 0))],
    "move": [(0, (0, 1, -6)), (0.02, (0, 3, -13)), (0.5, (0, 3, -12.5)), (0.6, (0, 0, -10)), (0.66, (0, 1, -11)), (0.76, (0, -2, -5)), (1, OFF)],
    "head": [(0, (0, 0, -4)), (0.02, (20, 0, 6)), (0.5, (24, 0, 6)), (0.6, (14, 0, 0)), (0.76, (8, 0, -8)), (1, (0, 0, 0))],
    "bucket": [(0, (72, 0, 2)), (0.02, IN), (0.06, (42, 0, 0)), (0.12, IN), (0.5, IN), (0.6, (28, 0, 3)), (0.66, (34, 0, -2)), (0.78, (16, 0, 0)), (0.95, UP), (1, UP)],
    "bucket_at": [(0, (-9, 28, 44)), (0.02, IN_AT), (0.06, (-6, 29, 24)), (0.12, IN_AT), (0.5, IN_AT), (0.6, (-6, 27, 25)), (0.66, (-6, 27.5, 24)), (0.78, (-6, 18, 42)), (0.95, UP_AT), (1, UP_AT)],
    "launcher": [(0, OUT_R), (0.02, (22, 0, -20)), (0.5, (24, 0, -20)), (0.8, READY), (1, READY)], "launcher_at": [(0, OUT_R_AT), (0.02, (25, 6, 42)), (0.5, (25, 6, 42)), (0.8, READY_AT), (1, READY_AT)],
    **WIDE,
}, poses=48)
# For whoever is at his back: a knee comes up and the bucket with it, and all of his weight comes down.
LIFT, LIFT_AT = (-24, 0, 10), (-10, 18, 62)
rear = posed(0.8, {
    "torso": [(0, (-4, 0, 0)), (0.4, (8, 0, 6)), (1, (12, 0, 8))], "move": [(0, OFF), (0.4, (2, -2, -0.6)), (1, (3, -2, -0.4))],
    "head": [(0, (0, 0, 0)), (0.4, (-8, 0, 40)), (1, (-10, 0, 50))],
    "bucket": [(0, UP), (0.4, LIFT), (1, LIFT)], "bucket_at": [(0, UP_AT), (0.4, LIFT_AT), (1, (-10, 18, 65))],
    "launcher": still(READY), "launcher_at": [(0, READY_AT), (0.5, (22.5, 6.5, 49.5)), (1, (22.5, 6.5, 50))],
    "foot_left": still((-10, 4, 0)), "foot_right": [(0, (10, -4, 0)), (0.4, (11, 9, 15)), (1, (11, 10, 18))],
}, poses=16)
stamp = posed(1.1, {
    "torso": [(0, (8, 0, 8)), (0.08, (-22, 0, 0)), (0.35, (-20, 0, 0)), (1, (-4, 0, 0))], "move": [(0, (3, 0, -1)), (0.08, (1, 1, -7)), (0.35, (1, 1, -6)), (1, OFF)],
    "head": [(0, (-6, 0, 36)), (0.08, (12, 0, 10)), (0.5, (10, 0, 0)), (1, (0, 0, 0))],
    "bucket": [(0, LIFT), (0.08, UP), (1, UP)], "bucket_at": [(0, (-10, 18, 58)), (0.08, (-6, 21, 36.5)), (0.35, (-6, 21, 36.5)), (1, UP_AT)],
    "launcher": still(READY), "launcher_at": [(0, (22.5, 6.5, 50)), (0.08, (21.5, 7, 44)), (0.4, (21.5, 7, 44)), (1, READY_AT)],
    "foot_left": still((-10, 4, 0)), "foot_right": [(0, (11, 9, 12)), (0.08, (12, 6, 0)), (0.7, (12, 6, 0)), (1, (10, -4, 0))],
}, poses=22)
# The bucket is drawn back and shoved into whoever is there, teeth and all.
BACK, BACK_AT = (12, 0, 26), (-13, 9, 47)
OUT, OUT_AT = (-26, 0, -14), (-2, 22, 50)
wind_up = posed(1.0, {
    "torso": [(0, (-4, 0, 0)), (0.6, (6, 0, 24)), (1, (8, 0, 28))], "move": [(0, OFF), (0.6, (0, -3, -3)), (1, (0, -4, -4))],
    "head": [(0, (0, 0, 0)), (0.6, (-6, 0, -20)), (1, (-8, 0, -24))],
    "bucket": [(0, UP), (0.6, BACK), (1, BACK)], "bucket_at": [(0, UP_AT), (0.6, BACK_AT), (1, BACK_AT)],
    "launcher": still(READY), "launcher_at": [(0, READY_AT), (1, (20.5, 10.5, 47))], **WIDE,
})
swing = posed(1.1, {
    "torso": [(0, (4, 0, 18)), (0.12, (-20, 0, -22)), (0.4, (-20, 0, -20)), (1, (-4, 0, 0))], "move": [(0, (0, 0, -4)), (0.12, (0, 5, -6)), (0.4, (0, 5, -6)), (1, OFF)],
    "head": [(0, (0, 0, -14)), (0.12, (12, 0, 16)), (0.4, (12, 0, 14)), (1, (0, 0, 0))],
    "bucket": [(0, BACK), (0.12, OUT), (0.4, OUT), (1, UP)], "bucket_at": [(0, (-10, 14, 48)), (0.12, OUT_AT), (0.4, OUT_AT), (1, UP_AT)],
    "launcher": still(READY), "launcher_at": [(0, (20.5, 9.5, 47)), (0.12, (22, 3.5, 46.5)), (0.4, (22, 3.5, 46.5)), (1, READY_AT)], **WIDE,
})
hurt = posed(0.14, {
    "torso": [(0, (8, -4, -12)), (1, (-4, 0, 0))], "move": [(0, (0, -2, -3)), (1, OFF)], "head": [(0, (-12, -8, 0)), (1, (0, 0, 0))],
    "bucket": [(0, (6, 0, 14)), (1, UP)], "bucket_at": [(0, (-9, 10, 43)), (1, UP_AT)], **BY_HIM, **FEET,
})


# Over the bucket, for whoever is far off: the barrel goes up, waits, and jumps.
AIMS, AIMS_AT = (36, 0, 0), (13, 12, 73)
aim = posed(1.85, {
    "torso": [(0, (-4, 0, 0)), (0.25, (4, 0, -8)), (0.59, (5, 0, -8)), (0.62, (10, 0, -14)), (0.75, (4, 0, -8)), (1, (-4, 0, 0))],
    "move": [(0, OFF), (0.25, (-1, 0, -1.4)), (0.59, (-1, 0, -1.4)), (0.62, (-1, -2, -2)), (0.75, (-1, 0, -1.4)), (1, OFF)],
    "head": [(0, (0, 0, 0)), (0.25, (2, 6, 4)), (0.75, (2, 6, 4)), (1, (0, 0, 0))], "bucket": still(UP), "bucket_at": still(UP_AT),
    "launcher": [(0, READY), (0.25, AIMS), (0.59, AIMS), (0.62, (54, 0, 4)), (0.78, AIMS), (1, READY)],
    "launcher_at": [(0, READY_AT), (0.25, AIMS_AT), (0.59, AIMS_AT), (0.62, (13, 7, 75)), (0.78, AIMS_AT), (1, READY_AT)], **WIDE,
}, poses=37)


def lying(name, keys, body, at):
    """What he let go of, and how far it is kept over the floor."""
    now = posing.between(keys, at)
    turn, where = turned(*now[:3]), now[3:].copy()
    part = next(part for part in parts if part.name == name)
    cells = np.argwhere(part.cells) + part.low - part.joint
    where[2] += max(0, -((cells @ turn.T)[:, 2].min() + where[2]))
    own = body.turn.T @ (where - body.move - body.joint) + body.joint
    return posing.angles(body.turn.T @ turn), own - RESTS[name]


LETS_GO = 0.27                                                        # until then he holds all that as he dies


def dying():
    """To the knees, the bucket falls flat before him, and he falls to its side. The launcher falls too."""
    keys = {
        "torso": [(0, (8, 0, 0)), (0.25, (-10, 0, 0)), (0.5, (-4, 0, -8)), (0.78, (-80, 0, -14)), (0.84, (-76, 0, -14)), (1, (-80, 0, -15))],
        "head": [(0, (16, 0, 0)), (0.25, (-20, 0, 0)), (0.5, (14, 0, 0)), (0.8, (20, 0, 0)), (1, (14, 0, -30))],
        "leg_left": [(0, (8, 0, 0)), (0.25, (38, 0, 0)), (0.5, (12, 0, 0)), (0.78, (-4, 6, 0)), (1, (-6, 8, 0))],
        "shin_left": [(0, (-14, 0, 0)), (0.25, (-96, 0, 0)), (0.5, (-100, 0, 0)), (0.78, (-24, 0, 0)), (1, (-6, 0, 0))],
        "leg_right": [(0, (0, 0, 0)), (0.25, (32, 0, 0)), (0.5, (8, 0, 0)), (0.78, (2, -8, 0)), (1, (0, -12, 0))],
        "shin_right": [(0, (-14, 0, 0)), (0.25, (-94, 0, 0)), (0.5, (-96, 0, 0)), (0.78, (-30, 0, 0)), (1, (-14, 0, 0))],
        "arm_left": [(0, (50, 10, 0)), (0.3, (24, 16, 0)), (0.6, (80, 20, 0)), (0.8, (150, 24, 0)), (1, (160, 30, 0))], "forearm_left": [(0, (50, 0, 0)), (0.6, (40, 0, 0)), (1, (30, 0, 0))],
        "arm_right": [(0, (30, -10, 0)), (0.3, (16, -16, 0)), (0.6, (70, -26, 0)), (0.8, (120, -34, 0)), (1, (126, -46, 0))], "forearm_right": [(0, (60, 0, 0)), (0.6, (36, 0, 0)), (1, (26, 0, 0))],
    }
    moves = {"torso": [(0, (0, 0, -1)), (0.25, (0, 0, -16)), (0.5, (0, 0, -19)), (0.78, (6, 2, -30)), (1, (6, 2, -34))]}
    seconds, n = 2.3, 28
    own = [part for part in parts if part.name not in (*RESTS, "grasp")]
    moves["torso"] = posing.on_floor(own, b.clip(seconds, keys, moves), "torso")
    line = lambda keys, at: np.array([np.interp(at, [k[0] for k in keys], [k[1][i] for k in keys]) for i in range(3)])
    falls = {
        "bucket": [(0, (*UP, *UP_AT)), (LETS_GO, (2, 0, 4, -9, 15, 36.5)), (0.4, (-16, 0, 16, -16, 18, 36)), (0.62, (-84, 0, 22, -22, 14, 14)), (0.68, (-78, 0, 22, -22, 14, 16)), (0.74, (-88, 0, 22, -22, 14, 12)), (1, (-88, 0, 22, -22, 14, 12))],
        "launcher": [(0, (*READY, *READY_AT)), (LETS_GO, (40, 0, -6, 22, 14, 33)), (0.42, (-6, 84, -34, 31, 8, 5)), (0.5, (4, 80, -36, 32, 8, 7)), (0.58, (0, 88, -38, 33, 8, 5)), (1, (0, 88, -38, 33, 8, 5))],
    }
    drops, places = {name: [] for name in falls}, {name: [] for name in falls}
    holding = {}
    for i in range(n + 1):
        at = i / n
        body = posing.Body((0, 0, HIP), line(keys["torso"], at), line(moves["torso"], at))
        for name, way in falls.items():
            turn, place = lying(name, way, body, at)
            if drops[name]:                                           # the short way round
                turn = turn + 360 * np.round((np.array(drops[name][-1][1]) - turn) / 360)
            drops[name].append((at, tuple(turn.tolist())))
            places[name].append((at, place))
        if at <= LETS_GO:
            fists = {side: (places[name][-1][1] + RESTS[name], ELBOWS[side]) for side, name in (("left", "bucket"), ("right", "launcher"))}
            for arm, turn in who.reaches(body, fists).items():
                holding.setdefault(arm, []).append((at, tuple(turn)))
    for arm, turns in holding.items():
        keys[arm] = turns + [key for key in keys[arm] if key[0] > LETS_GO + 0.1]
    clip = b.clip(seconds, keys | drops, moves)
    for name, way in places.items():
        held(clip, name, way)
    return clip


clips = dict(stand=stand, walk=walk, run=run, startled=startled, brace=brace, quake=quake, rear=rear, stamp=stamp, wind_up=wind_up, swing=swing, hurt=hurt, aim=aim, die=dying())
for clip in clips.values():
    clip["tracks"].append({"part": "grasp", "keys": [[0, [90, 0, 0]]]})


def like_the_launcher(x, y, z):
    """About as large as what he has in his hand, for the pictures of this file alone."""
    dx, dy, dz = x + 0.5 - GRIP_R[0], y - GRIP_R[1], z + 0.5 - GRIP_R[2]
    drum = np.hypot(dx, dz - 3) < 4.6 and 5 <= dy < 11
    return IRON[2] if drum else DARK if np.hypot(dx, dz - 6) < 1.7 and -2 <= dy < 26 or abs(dx) < 1 and 4 < dz < 7 and -14 < dy < 0 else 0


if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/raw_tank", "raw_tank", "Raw Tank", parts, clips)
    print(posing.lowest(parts, clips))
    if len(sys.argv) > 2:
        posing.sheet.palette = list(b.PALETTE)
        parts.append(Part("proxy", (GRIP_R[0] - 6, -10, 31), (GRIP_R[0] + 6, 34, 46), GRIP_R, "launcher").fill(like_the_launcher))
        views = [("stand", 0, v) for v in (0, 90, 180, 30)] + [("run", 0, 0), ("startled", 0.35, 30), ("walk", 0.3, 90), ("run", 0.3, 215)]
        views += [("aim", t, v) for t, v in ((0.8, 0), (0.8, 90), (0.8, 30), (1.16, 90))]
        views += [("brace", t, v) for t, v in ((0.2, 30), (0.9, 0), (0.9, 60), (0.9, 215))]
        views += [("quake", t, v) for t, v in ((0, 60), (0.4, 30))]
        views += [("rear", 0.7, 30), ("stamp", 0.1, 30)]
        views += [("die", t, 60) for t in (0.1, 0.3, 0.6, 0.7, 0.85, 1.1)]
        posing.sheet(sys.argv[2], parts, clips, views, 3, 120)
