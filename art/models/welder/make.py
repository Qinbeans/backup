"""make.py PACK [PICTURE]: a welder. A broad man with his shield down, plate from his chest to his knees, a lance in both
hands, and on his back, higher than his head, the bottle that it all comes from. That one is yellow, to be seen.

Joints come from ../posing.py."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent))
import posing
from posing import Limb, Tracks, angles, turned

b = posing.bandit(41)
ink, pick, rounded, worn, Part = b.ink, b.pick, b.rounded, b.worn, b.Part

LEATHER = [ink(84, 62, 44), ink(74, 54, 38), ink(94, 70, 50)]
SOOT = [ink(46, 38, 32), ink(38, 34, 30)]
PLATE = [ink(104, 108, 110), ink(92, 96, 98), ink(114, 118, 118)]
EDGE = ink(56, 58, 60)
RIVET = ink(158, 160, 156)
RUST = [ink(118, 68, 38), ink(98, 56, 34)]
MASK = [ink(58, 62, 64), ink(50, 54, 56), ink(66, 70, 72)]
GLASS = [ink(28, 40, 36), ink(70, 90, 80)]
SKIN, HAIR = [ink(166, 124, 98), ink(154, 113, 88)], [ink(78, 70, 64), ink(66, 59, 54)]
BOTTLE = [ink(214, 164, 38), ink(200, 150, 34), ink(224, 176, 52)]
BAND = ink(150, 34, 26)
BLACK = ink(26, 26, 26)
BRASS = [ink(170, 132, 60), ink(146, 110, 50)]
BOOT = [ink(36, 32, 28), ink(46, 40, 34)]
SOLE = ink(22, 20, 18)
GLOVE = [ink(112, 92, 66), ink(98, 80, 56)]
HOSE = [ink(30, 30, 32), ink(52, 44, 40)]

HIP, KNEE, SIDE = 28, 14, 4
SHOULDER, ELBOW, WRIST, GRIP = (11, 0, 48), 35, 26, 22


def rusty(clean, share=0.07):
    return pick(RUST) if b.rng.random() < share else pick(clean)


def torso(x, y, z):
    side = abs(x + 0.5)
    if 46 <= z < 52 and 8 <= side < 14 - max(0, z - 49) and -5 <= y < 5:   # plates on the shoulders
        return EDGE if z == 46 or side > 13 else rusty(PLATE)
    wide = 7.6 + max(0, z - 34) * 0.12 - max(0, z - 48) * 1.6
    if z >= 53 or not rounded(x, y, 0, 0, wide, 5.6, 3):
        return 0
    if z in (30, 31):
        return BLACK
    return worn(x, y, z, LEATHER, SOOT, 0.12)


def head(x, y, z):
    """Behind the shield: a neck, ears, grey hair, and the band that holds it."""
    if not rounded(x, y, 0, 0, 4.4 - max(0, z - 60) * 0.8, 4.6 - max(0, z - 60) * 0.8, 2.6):
        return 0
    if z in (59, 60):
        return BLACK
    if z > 60 or y < 0 and z > 54:
        return pick(HAIR)
    return pick(LEATHER) if z < 53 else pick(SKIN)


def mask(x, y, z):
    """A flat shield before all of his face, bent back at the sides, with a window of dark glass."""
    side = abs(x + 0.5)
    front = 7 if side < 4 else 6 if side < 5 else 5
    if side > 6 - max(0, 52 - z) * 0.7 or not front - 2 <= y < front:
        return 0
    if 56 <= z < 59 and side < 3.2:
        return GLASS[1] if z == 58 and x in (-3, -2) else GLASS[0]
    if 55 <= z < 60 and side < 4.2:
        return EDGE
    if z in (50, 64):
        return EDGE
    return pick(SOOT) if b.rng.random() < 0.08 + max(0, 54 - z) * 0.05 else pick(MASK)


def apron(x, y, z):
    """Three plates, one over the other, on leather that hangs to its knees."""
    side = abs(x + 0.5)
    front = 7 + (1 if z in (45, 44, 36, 35, 27, 26) else 0) + (1 if z < 27 else 0)
    if side > 7.6 or not 5 <= y < front or (z < 19 and side > 6.5):
        return 0
    if z < 19:
        return pick(SOOT) if (x + z) % 5 == 0 else pick(LEATHER)
    if side > 6 and z in (43, 34, 25):
        return RIVET
    if z in (46, 37, 36, 28, 27, 19):
        return EDGE
    burnt = 0.05 + max(0, 1 - np.hypot(x - 2, z - 30) / 7) * 0.5      # where the sparks fall
    return pick(SOOT) if b.rng.random() < burnt else rusty(PLATE)


def bottle(x, y, z):
    cy, side = -10.0, abs(x + 0.5)
    if z >= 66:                                                       # the valve, and a guard around it
        if z < 69 and rounded(x, y, 0, cy, 1.4, 1.4, 2):
            return pick(BRASS)
        if z == 69 and side < 3 and abs(y + 0.5 - cy) < 1:
            return BAND
        return 0
    r = 4.6 if z < 60 else 4.6 * max(0, 1 - ((z - 59.5) / 7.5) ** 2) ** 0.5
    if z < 27 or not rounded(x, y, 0, cy, r, r, 2):
        return 0
    if z in (34, 35, 50, 51):
        return BLACK                                                  # what it is strapped on with
    if 40 <= z < 46:
        return BLACK if (x + z + 40) % 6 < 3 else pick(BOTTLE)
    if z >= 57:
        return BAND
    return rusty(BOTTLE, 0.05)


def leg(way):
    c = SIDE * way
    n = "right" if way > 0 else "left"

    def thigh(x, y, z):
        return worn(x, y, z, LEATHER, SOOT, 0.14) if rounded(x, y, c, 0, 3.8, 4.2) else 0

    def shin(x, y, z):
        if z < 6:
            inside = abs(x + 0.5 - c) <= 3.7 and -3.8 <= y + 0.5 <= (6.6 if z < 4 else 4)
            if not inside:
                return 0
            return SOLE if z == 0 else pick(PLATE) if y > 3 and z > 1 else pick(BOOT)
        if y >= 3 and abs(x + 0.5 - c) < 3 and y < 5:                 # a plate on the shin
            return EDGE if z in (6, 13) else rusty(PLATE)
        return worn(x, y, z, LEATHER, SOOT, 0.25) if rounded(x, y, c, 0, 3.6, 3.7) else 0

    return [Part(f"leg_{n}", (c - 4, -5, KNEE), (c + 4, 5, HIP + 1), (c, 0, HIP), "torso").fill(thigh),
            Part(f"shin_{n}", (c - 4, -4, 0), (c + 4, 7, KNEE + 1), (c, 0, KNEE), f"leg_{n}").fill(shin)]


def arm(way):
    c = SHOULDER[0] * way
    n = "right" if way > 0 else "left"

    def upper(x, y, z):
        return worn(x, y, z, LEATHER, SOOT, 0.12) if rounded(x, y, c, 0, 3.0, 3.2) else 0

    def fore(x, y, z):
        if z < WRIST - 1:                                             # a fist
            if abs(x + 0.5 - c) > 2.6 or abs(y + 0.5) > 2.6:
                return 0
            # Four fingers around it, and the thumb over them.
            thumb = (x + 0.5 - c) * way < -1.5 and z in (GRIP, GRIP + 1)
            return pick(GLOVE) if thumb or y % 2 or z > GRIP + 1 else SOOT[0]
        r = 3.4 if z < WRIST + 5 else 2.8                             # the gauntlet is wide
        if not rounded(x, y, c, 0, r, r):
            return 0
        return SOOT[0] if z == WRIST + 4 else pick(GLOVE) if z < WRIST + 5 else worn(x, y, z, LEATHER, SOOT, 0.16)

    return [Part(f"arm_{n}", (c - 4, -4, ELBOW), (c + 4, 4, SHOULDER[2] + 3), (c, 0, SHOULDER[2]), "torso").fill(upper),
            Part(f"forearm_{n}", (c - 4, -4, GRIP - 2), (c + 4, 4, ELBOW + 2), (c, 0, ELBOW), f"arm_{n}").fill(fore)]


# At rest the lance points ahead of its middle. Both fists are around it.
LANCE = (3, 9, 34)
HANDS = {"right": (0, 0, 0), "left": (0, 11, 0)}


def lance(x, y, z):
    dx, dz = x + 0.5 - LANCE[0], z + 0.5 - LANCE[2]
    if 5 <= y < 8 and abs(dx) < 1 and -6 <= dz < 0:
        return pick(HOSE)
    if 12 <= y < 15 and abs(dx) < 1.6 and -1.6 < dz < 4:              # what one turns it on with
        return pick(BRASS)
    if 3 <= y < 26 and np.hypot(dx, dz) < 1.6:
        return EDGE if y in (3, 25) else rusty(PLATE, 0.15)
    if 26 <= y < 33 and np.hypot(dx, dz) < (2.5 if y >= 29 else 1.2):
        return 0 if y == 32 and np.hypot(dx, dz) < 1.2 else pick(SOOT) if y >= 30 else pick(BRASS)
    return 0


parts = [
    Part("torso", (-14, -6, 28), (14, 6, 53), (0, 0, HIP), points={"feet": (0, 0, 0)}).fill(torso),
    Part("head", (-5, -5, 51), (5, 5, 65), (0, 0, 52), "torso").fill(head),
    Part("mask", (-7, 3, 49), (7, 7, 65), (0, 0, 60), "head").fill(mask),
    Part("apron", (-8, 5, 13), (8, 9, 47), (0, 5, 46), "torso").fill(apron),
    Part("bottle", (-5, -15, 27), (5, -5, 70), (0, -5, 40), "torso").fill(bottle),
    *arm(-1), *arm(1),
    *leg(-1), *leg(1),
    Part("lance", (0, 3, 28), (6, 33, 38), LANCE, "torso", {"nozzle": (3, 33, 34)}).fill(lance),
]

ANKLE = 4
parts = posing.with_feet(b, parts, ANKLE)
WALKER = posing.Walker(b, SIDE, HIP, KNEE, ANKLE, 3.8, 5.4, 3.7)
ARMS = {n: Limb(f"arm_{n}", f"forearm_{n}", (SHOULDER[0] * w, 0, SHOULDER[2]), (SHOULDER[0] * w, 0, ELBOW), (SHOULDER[0] * w, 0, GRIP), (0, -1, 0))
        for n, w in (("left", -1), ("right", 1))}


def holds(body, now):
    """The lance is turned and moved as they say, and both arms go where it is. All of that is as
    seen from the torso."""
    turn, move = now.pop("lance"), now.pop("lance_move", np.zeros(3))
    own = turned(*turn)
    out = {**now, "lance": turn}
    for name, way in (("left", -1), ("right", 1)):
        fist = own @ np.array(HANDS[name], float) + LANCE + move
        out |= ARMS[name].reach(body, body.at(fist), body.turn @ np.array((way * 0.9, -0.5, -0.8)))[0]
    return out


def held(made, moves):
    """The lance is moved as well as turned."""
    seconds = made["duration"]
    for track in made["tracks"]:
        if track["part"] == "lance":
            track["moves"] = [[round(at * seconds, 4), list(v)] for at, v in moves]
    return made


LOW = (-24, 0, 24)                                                    # as it carries it
AIMS = (-2, 0, 6)


def gait(metres, carries, lift, hip, lean, roll):
    tracks = Tracks()
    for i in range(b.POSES + 1):
        at = i / b.POSES
        feet = {}
        for name, own in (("left", at), ("right", at + 0.5)):
            y, z, up = WALKER.step(own % 1, metres / 0.03, carries, metres / 0.03 * carries / 2 + 1, lift, 9, 24)
            feet[name] = ((SIDE + 0.5) * (-1 if name == "left" else 1), y, z, up)
        mid = np.cos(2 * np.pi * (at - carries / 2))                  # 1 when it stands on the left foot
        beat = np.cos(4 * np.pi * (at - carries / 2))
        now = {"head": (-lean * 0.6, roll * mid, 2 * mid), "apron": (2 + 2 * beat, 0, 0), "lance": (LOW[0] + 3 * beat, 0, LOW[2] + 3 * mid)}
        WALKER.pose(tracks, at, (lean, -roll * mid, -3 * mid), (-1.2 * mid, 0, hip - HIP + 0.6 * beat), feet, lambda body: holds(body, now))
    return b.clip(1.0, tracks.turns, tracks.moves, True)


def still(v):
    return [(0, v)]


posed = lambda *args, **more: WALKER.posed(*args, **more, holds=holds)
FEET = {"foot_left": still((-5, 4, 0)), "foot_right": still((5, -4, 0))}
walk = gait(0.84, 0.64, 1.2, 26.8, -5, 3)
run = gait(1.00, 0.62, 1.8, 26.4, -9, 4)
# The bottle is heavy: he hitches it up, and leans against its weight.
stand = posed(9.0, {
    "torso": [(0, (-5, -1.5, 0)), (0.14, (-3, -1.5, 5)), (0.34, (-5, -1.5, 5)), (0.42, (-11, 0, 0)), (0.46, (-1, 0, 0)), (0.52, (-5, 1.5, 0)), (0.66, (-3, 1.5, -6)), (0.86, (-5, 1.5, -6)), (1, (-5, -1.5, 0))],
    "move": [(0, (1.1, 0, -0.4)), (0.34, (1.1, 0, -0.3)), (0.42, (0, 0, -0.5)), (0.46, (0, 0, 0)), (0.52, (-1.1, 0, -0.4)), (0.86, (-1.1, 0, -0.3)), (1, (1.1, 0, -0.4))],
    "head": [(0, (3, 0, 0)), (0.12, (3, 0, 22)), (0.34, (3, 0, 22)), (0.42, (8, 0, 0)), (0.52, (3, 0, 0)), (0.64, (3, 0, -22)), (0.86, (3, 0, -22)), (1, (3, 0, 0))],
    "apron": [(0, (2, 0, 0)), (0.42, (8, 0, 0)), (0.46, (0, 0, 0)), (0.52, (3, 0, 0)), (1, (2, 0, 0))],
    "lance": [(0, LOW), (0.14, (LOW[0] + 3, 0, LOW[2])), (0.42, (LOW[0] - 4, 0, LOW[2])), (0.52, LOW), (1, LOW)], **FEET,
}, True, 60)
startled = posed(0.6, {
    "torso": [(0, (-4, 0, 0)), (0.5, (4, 0, 0)), (1, (-3, 0, 0))], "move": [(0, (0, 0, -0.5)), (1, (0, 0, -0.8))],
    "head": [(0, (2, 0, 0)), (0.4, (10, 8, 0)), (1, (2, 0, 0))], "apron": still((2, 0, 0)),
    "lance": [(0, LOW), (0.5, (-6, 0, 20)), (1, (-14, 0, 16))], **FEET,
})
WIDE = {"foot_left": still((-6, 7, 0)), "foot_right": still((6, -6, 0))}
wind_up = posed(0.9, {
    "torso": [(0, (-8, 0, 0)), (0.6, (3, 0, 0)), (1, (-2, 0, 0))], "move": [(0, (0, 0, -2)), (1, (0, -1, -1.6))],
    "head": [(0, (4, 0, 0)), (1, (0, 0, 0))], "apron": still((4, 0, 0)),
    # It strikes a spark, and then aims.
    "lance": [(0, LOW), (0.35, (26, 0, 16)), (0.6, (22, 0, 14)), (1, AIMS)], **WIDE,
})
spray = posed(1.0, {
    "torso": [(0, (-5, 0, -4)), (0.5, (-4, 0, 4)), (1, (-5, 0, -4))], "move": [(0, (0, 0, -1.6)), (0.25, (0, -0.5, -1.4)), (0.5, (0, 0, -1.6)), (0.75, (0, -0.5, -1.4)), (1, (0, 0, -1.6))],
    "head": [(0, (2, 0, 4)), (0.5, (2, 0, -4)), (1, (2, 0, 4))], "apron": still((4, 0, 0)),
    "lance": [(0, (1, 0, 8)), (0.25, (3, 0, 6)), (0.5, (1, 0, 0)), (0.75, (3, 0, 6)), (1, (1, 0, 8))], **WIDE,
}, True)
swing = posed(1.0, {
    "torso": [(0, (-5, 0, -4)), (0.3, (2, 0, 0)), (1, (-8, 0, 0))], "move": [(0, (0, 0, -1.6)), (1, (0, 0, -2))],
    "head": [(0, (2, 0, 4)), (1, (4, 0, 0))], "apron": still((3, 0, 0)), "lance": [(0, AIMS), (0.3, (10, 0, 10)), (1, LOW)], **WIDE,
})
hurt = posed(0.14, {
    "torso": [(0, (8, -5, -14)), (1, (-2, 0, 0))], "move": [(0, (0, -1, -3)), (1, (0, 0, -1.6))], "head": [(0, (-12, 8, 6)), (1, (2, 0, 0))],
    "apron": [(0, (10, 0, 0)), (1, (2, 0, 0))], "lance": [(0, (16, 0, 30)), (1, LOW)], **FEET,
})


def dying():
    """To its knees, and then slowly on its face. The bottle stays up."""
    made = b.clip(1.7, {
        "torso": [(0, (4, 0, 0)), (0.3, (6, 0, 0)), (0.5, (2, 0, 0)), (0.78, (-78, 0, 4)), (0.84, (-74, 0, 4)), (1, (-80, 0, 5))],
        "head": [(0, (12, 0, 0)), (0.3, (-18, 0, 0)), (0.5, (-22, 8, 0)), (0.78, (18, 0, 0)), (1, (30, 0, 14))],
        "apron": [(0, (4, 0, 0)), (0.3, (26, 0, 0)), (0.5, (24, 0, 0)), (0.78, (4, 0, 0)), (1, (0, 0, 0))],
        "arm_left": [(0, (50, 0, 0)), (0.4, (6, 18, 0)), (0.78, (130, 30, 0)), (1, (168, 22, 0))], "forearm_left": [(0, (50, 0, 0)), (0.4, (14, 0, 0)), (1, (16, 0, 0))],
        "arm_right": [(0, (40, 0, 0)), (0.4, (4, -18, 0)), (0.78, (30, -34, 0)), (1, (6, -24, 0))], "forearm_right": [(0, (60, 0, 0)), (0.4, (12, 0, 0)), (1, (10, 0, 0))],
        "leg_left": [(0, (8, 0, 0)), (0.3, (44, 0, 0)), (0.5, (14, 0, 0)), (0.78, (4, 4, 0)), (1, (2, 6, 0))], "shin_left": [(0, (-14, 0, 0)), (0.3, (-96, 0, 0)), (0.5, (-104, 0, 0)), (0.78, (-40, 0, 0)), (1, (-14, 0, 0))],
        "leg_right": [(0, (0, 0, 0)), (0.3, (36, 0, 0)), (0.5, (6, 0, 0)), (0.78, (0, -4, 0)), (1, (0, -6, 0))], "shin_right": [(0, (-14, 0, 0)), (0.3, (-92, 0, 0)), (0.5, (-100, 0, 0)), (0.78, (-46, 0, 0)), (1, (-20, 0, 0))],
        "lance": [(0, LOW), (0.3, (-60, 0, 40)), (0.5, (-66, 0, 50)), (0.78, (50, 6, 0)), (1, (86, 14, 0))],
    }, {"torso": [(0, (0, 0, -1)), (0.3, (0, 0, -6)), (0.5, (0, 0, -6.5)), (0.78, (0, 1, -17.5)), (0.84, (0, 1, -16.5)), (1, (0, 1, -18.5))]})
    # The lance may stick in the floor, but not the body.
    made = posing.laid([p for p in parts if p.name != "lance"], made, "torso")
    return held(made, [(0, (0, 0, 0)), (0.3, (6, 2, -8)), (0.5, (8, 3, -4)), (0.78, (13, -1, -8)), (1, (14, -2, -10))])


clips = dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=wind_up, spray=spray, swing=swing, hurt=hurt, die=dying())

if __name__ == "__main__":
    posing.save(b, Path(sys.argv[1]) / "npcs/welder", "welder", "Welder", parts, clips)
    if len(sys.argv) > 2:
        posing.sheet.palette = list(b.PALETTE)
        views = [("stand", 0, v) for v in (0, 90, 180, 30)] + [("stand", 0, 215), ("startled", 0.3, 30)]
        views += [(c, i / 6, 90) for c in ("walk", "run") for i in range(6)]
        views += [("wind_up", 0.4, 90), ("wind_up", 0.9, 30), ("spray", 0.0, 90), ("spray", 0.5, 30), ("swing", 0.3, 90), ("hurt", 0.05, 90)]
        views += [("die", t, 60) for t in (0.3, 0.55, 0.85, 1.1, 1.35, 1.7)]
        posing.sheet(sys.argv[2], parts, clips, views, 4)
