"""make.py PACK: a raider, with what one can wear of his: a plate carrier and a combat helmet, or a
heavy suit and a helmet with a face shield.

He is built like the bandit and walks like him, but has better things, and holds a gun with both
hands. What is the same comes from the bandit's own file."""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

spec = importlib.util.spec_from_file_location("bandit", Path(__file__).parent.parent / "bandit/make.py")
b = importlib.util.module_from_spec(spec)
spec.loader.exec_module(b)
b.PALETTE.clear()
b.rng = np.random.default_rng(11)
ink, pick, rounded, worn, Part, clip = b.ink, b.pick, b.rounded, b.worn, b.Part, b.clip

# The same clothes in other colours: dark trousers and shirt, tan gear.
b.SUIT[:] = [ink(56, 60, 50), ink(48, 52, 44), ink(66, 68, 54), ink(40, 42, 36)]
b.GRIME[:] = [ink(34, 34, 30), ink(72, 66, 48)]
b.BOOT[:] = [ink(96, 78, 54), ink(84, 68, 46)]
b.SOLE = ink(34, 28, 22)
b.GLOVE[:] = [ink(30, 32, 32), ink(38, 40, 38)]
b.STRAP = ink(30, 30, 26)
b.PAD[:] = [ink(36, 38, 36), ink(28, 30, 28)]
b.STEEL[:] = [ink(86, 88, 86), ink(70, 72, 72), ink(104, 106, 104)]
b.BLOOD = ink(62, 26, 20)
CARRIER = [ink(112, 100, 70), ink(102, 90, 62), ink(122, 110, 78)]
WEB = [ink(86, 76, 52), ink(78, 70, 48)]
POUCH = [ink(94, 84, 58), ink(104, 92, 64)]
MAG = ink(28, 28, 30)
SHELL = [ink(108, 100, 74), ink(98, 90, 66), ink(118, 110, 82)]
RAIL = ink(38, 38, 36)
CUP = [ink(48, 52, 44), ink(40, 44, 38)]
MASK = [ink(26, 28, 28), ink(34, 36, 36)]
FRAME = ink(20, 20, 20)
LENS = [ink(66, 104, 112), ink(120, 164, 168)]
SKIN = [ink(158, 124, 98), ink(146, 112, 88)]


def head(x, y, z):
    """A balaclava with goggles, which catch the light."""
    if z < 50:
        return pick(MASK) if rounded(x, y, 0, -0.4, 2.4, 2.4, 2) else 0
    if not rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
        return FRAME if 4 <= y < 5 and 54 <= z < 57 and abs(x + 0.5) < 3.4 else 0
    if 54 <= z < 57 and y >= 3:
        if abs(x + 0.5) > 3.2:
            return FRAME
        return LENS[1] if z == 56 and x < 0 else LENS[0]
    if z in (54, 55, 56):
        return FRAME                                                  # their strap
    if z == 53 and y >= 3 and abs(x + 0.5) < 2.5:
        return pick(SKIN)
    return pick(MASK)


def combat_helmet(x, y, z):
    """High over the ears, with rails, a mount in front, and a headset below."""
    side = abs(x + 0.5)
    if 53 <= z < 57 and 3.9 < side < 5.6 and -2 <= y < 2:
        return pick(CUP)
    if rounded(x, y, 0, 0, 3.8, 4.1, 2.6) and z < 60:
        return 0
    low = 57 if y > -2 else 55
    r = 4.9 - max(0, z - 59) * 0.7
    if z < low or not rounded(x, y, 0, 0, r, r + 0.4, 2.4):
        return 0
    if z in (58, 59) and side > 4 and -4 <= y < 3:
        return RAIL
    if z in (59, 60, 61) and y >= 3 and side < 1.6:
        return RAIL
    if z == 57 or z == 55:
        return pick(WEB)
    return worn(x, y, z, SHELL, WEB, 0.12)


def plate_carrier(x, y, z):
    """Plates before and behind, magazines in front, and a radio."""
    side = abs(x + 0.5)
    if not rounded(x, y, 0, 0, 6.2, 3.95):
        plate = side < 5.2 - max(0, z - 43) * 0.45 and 32 <= z < 47
        if plate and (4 <= y < 5 or -5 <= y < -4):
            if z in (34, 37, 40) and side < 4.6:
                return pick(WEB)
            return worn(x, y, z, CARRIER, b.GRIME, 0.06)
        if 31 <= z < 38 and 5 <= y < 7 and side < 4.8:
            if side < 0.6 or 1.6 < side < 2.0 or 3.0 < side < 3.6:
                return 0
            return MAG if z >= 36 else pick(POUCH)
        if 40 <= z < 46 and 5 <= y < 7 and -5 <= x < -2:
            return MAG if z < 45 or x == -4 else 0
        if 33 <= z < 38 and 5.2 <= side < 7.8 and -3 <= y < 3:
            return pick(CARRIER)                                      # round the sides
    if 46 <= z < 49 and 2.4 < side < 5 and -5 <= y < 5 and not (z < 48 and abs(y + 0.5) < 4):
        return pick(WEB)                                              # over the shoulders
    return 0


def heavy_helmet(x, y, z):
    """A great steel pot with a shield before the whole face, and a slit to look through."""
    steel = [ink(94, 102, 98), ink(84, 92, 88), ink(104, 112, 106)]
    plate = [ink(62, 68, 66), ink(54, 60, 58)]
    bolt = ink(150, 150, 140)
    side = abs(x + 0.5)
    if 5 <= y < 7 and side < 4.6 and 49 <= z < 59 and not (side > 3.6 and y == 6):   # the shield
        if 54 <= z < 56 and side < 3.2:
            return LENS[1] if z == 55 and x < 0 else LENS[0]
        if z in (53, 56) and side < 3.8:
            return FRAME
        return pick(plate)
    if 4.6 < side < 6.2 and 0 <= y < 5 and 56 <= z < 59:
        return bolt if z == 57 and y == 2 else pick(plate)            # where it hinges
    r = 5.8 - max(0, z - 60) ** 2 * 0.35
    low = 57 if y > 1 else 52
    if rounded(x, y, 0, 0, 3.8, 4.1, 2.6) and z < 60 or z < low or not rounded(x, y, 0, 0, r, r + 0.2, 2.4):
        return 0
    if side < 1 and z >= 62:
        return pick(plate)
    return pick(steel)


def goggles(colours, deep):
    """Two tubes before the eyes, whose front lenses give them away, and an arm up to the mount."""
    tube, arm, lens = ([ink(*one) for one in some] for some in colours)

    def fill(x, y, z):
        side = abs(x + 0.5)
        if 5 <= y < 9 and 54 <= z < 57 and 0.6 < side < 4:
            if y == 8:
                return lens[int(z == 55)] if 1 < side < 3 and z < 57 else tube[1]
            return pick(tube)
        if side < 1 and (5 <= y < 5 + deep and 56 <= z < 60 or 4 <= y < 7 and 59 <= z < 61):
            return pick(arm)
        return 0
    return fill


def single(colours):
    """One tube, before the left eye."""
    both = goggles(colours, 2)
    return lambda x, y, z: both(x, y, z) if x < 0 or abs(x + 0.5) < 1 else 0


def wide(colours):
    """Four tubes in a row, the outer ones shorter and turned to the sides, on a bridge above."""
    tube, arm, lens = ([ink(*one) for one in some] for some in colours)

    def fill(x, y, z):
        side = abs(x + 0.5)
        inner, front = side < 3, 8 if side < 3 else 7
        if 54 <= z < 57 and 0.6 < side < 6 and 5 <= y <= front and side not in (3.5,):
            if y == front:
                return lens[int(z == 55)] if side in (1.5, 2.5, 4.5, 5.5) else tube[1]
            return pick(tube)
        if z == 57 and 5 <= y < 7 and side < 5 or side == 3.5 and 5 <= y < 7 and 55 <= z < 57:
            return arm[1]
        if side < 1 and (5 <= y < 7 and 56 <= z < 60 or 4 <= y < 7 and 59 <= z < 61):
            return pick(arm)
        return 0
    return fill


HOOT_14 = [(52, 54, 50), (38, 40, 37)], [(38, 38, 36), (30, 30, 28)], [(60, 150, 74), (126, 240, 140)]
HOOT_18 = [(44, 45, 48), (31, 32, 35)], [(74, 76, 80), (56, 58, 62)], [(120, 150, 164), (214, 240, 250)]
HOOT_15 = [(47, 58, 44), (33, 42, 32)], [(38, 38, 36), (30, 30, 28)], [(60, 150, 74), (126, 240, 140)]
HOOT_31 = [(41, 42, 46), (30, 31, 34)], [(138, 115, 80), (108, 89, 64)], [(120, 150, 164), (214, 240, 250)]


def heavy_suit(x, y, z):
    """Thick all round, with a high collar, caps on the shoulders and a flap below."""
    cloth = [ink(72, 82, 54), ink(64, 74, 48), ink(80, 90, 60)]
    plate = [ink(96, 104, 76), ink(86, 94, 68)]
    seam = ink(34, 38, 28)
    side = abs(x + 0.5)
    if 47 <= z < 52:                                                  # the collar
        ring = rounded(x, y, 0, 0, 4.6, 5.0, 3) and not rounded(x, y, 0, 0, 3.0, 3.4, 3)
        if ring and not (y > 2 and z > 49):
            return seam if z == 49 else pick(plate)
    if 24 <= z < 31:                                                  # the flap before the groin
        return (seam if z == 27 else pick(plate)) if side < 4.2 - (30 - z) * 0.3 and 4 <= y < 6 else 0
    if 42 <= z < 48 and 6.4 <= side < 10.6 - max(0, z - 45) and -4 <= y < 4:
        return seam if z == 44 else pick(plate)                       # the caps
    wide = 7.8 + max(0, z - 34) * 0.08 - max(0, z - 46) * 0.8
    if not 30 <= z < 48 or not rounded(x, y, 0, 0, wide, 6.0, 3.5) or rounded(x, y, 0, 0, wide - 2.0, 3.9):
        return 0
    if y > 4 and side < 4.8 and 34 <= z < 45:
        return seam if z in (37, 41) else pick(plate)                 # the plate in front
    if z in (31, 32) or side < 0.6 and y > 0:
        return seam
    return worn(x, y, z, cloth, b.GRIME, 0.06)


parts = [
    Part("torso", (-9, -4, 28), (9, 4, 50), (0, 0, 28), points={"feet": (0, 0, 0)}).fill(b.torso),
    Part("plate_carrier", (-9, -5, 31), (9, 7, 49), (0, 0, 31), "torso").fill(plate_carrier),
    Part("head", (-4, -4, 48), (4, 6, 60), (0, 0, 49), "torso").fill(head),
    Part("combat_helmet", (-6, -6, 53), (6, 7, 64), (0, 0, 57), "head").fill(combat_helmet),
    *b.arm(-1), *b.arm(1),
    *b.leg(-1), *b.leg(1),
    # Added later, and filled last, so that the dirt on the others stays where it was.
    Part("soft_vest", (-9, -5, 31), (9, 5, 49), (0, 0, 31), "torso").fill(b.soft_vest),
    Part("heavy_suit", (-11, -7, 24), (11, 7, 52), (0, 0, 31), "torso").fill(heavy_suit),
    Part("heavy_helmet", (-7, -7, 49), (7, 7, 65), (0, 0, 57), "head").fill(heavy_helmet),
    # They turn up around the mount on the front of the combat helmet.
    Part("hoot_15", (-5, 3, 53), (5, 10, 62), (0, 6, 60), "head").fill(goggles(HOOT_15, 2)),
    Part("hoot_31", (-5, 3, 53), (5, 10, 62), (0, 6, 60), "head").fill(goggles(HOOT_31, 1)),
    Part("hoot_14", (-5, 3, 53), (5, 10, 62), (0, 6, 60), "head").fill(single(HOOT_14)),
    Part("hoot_18", (-7, 3, 53), (7, 10, 62), (0, 6, 60), "head").fill(wide(HOOT_18)),
]


WRIST, HAND = b.WRIST, 24
parts = b.with_hands(parts, "support")

# Both hands on the gun, which the right one holds by its grip and the left one from below. Where
# the gun is says where the arms are: the grip, beside the right shoulder and ahead of it, in voxels
# of the whole; then how far the muzzle is up and to the left, in degrees. All of it is as seen
# from the torso.
SHOULDER, UPPER, FORE = 47.0, 12.0, 35.0 - WRIST
SUPPORT = np.array([0, 6.6, 0.4])                                     # of the left hand, from the grip
ELBOWS = {"right": np.array([0.8, -0.5, -1.0]), "left": np.array([-0.5, 0.1, -1.0])}
READY = (2.0, 8.0, 38.0, -28.0, 34.0)


def about(axis, degrees):
    a = np.radians(degrees)
    out = np.eye(3)
    u, v = (axis + 1) % 3, (axis + 2) % 3
    out[u, u], out[u, v], out[v, u], out[v, v] = np.cos(a), -np.sin(a), np.sin(a), np.cos(a)
    return out


def turned(x, y, z):
    """As the game does it: x, then y, then z."""
    return about(2, z) @ about(1, y) @ about(0, x)


def angles(m):
    return np.degrees([np.arctan2(m[2, 1], m[2, 2]), np.arcsin(np.clip(-m[2, 0], -1, 1)), np.arctan2(m[1, 0], m[0, 0])])


def reach(side, wrist, hand):
    """The turns of an arm whose wrist is there, with the hand turned like that, or like the
    forearm if it is None."""
    shoulder = np.array([10.0 if side == "right" else -10.0, 0, SHOULDER])
    way = wrist - shoulder
    far = np.linalg.norm(way)
    # The search for the left wrist begins too far away.
    way, far = way / far, np.clip(far, UPPER - FORE + 0.1, UPPER + FORE - 0.05)
    along = (UPPER ** 2 - FORE ** 2 + far ** 2) / (2 * far)
    out = ELBOWS[side] - way * (ELBOWS[side] @ way)
    elbow = shoulder + way * along + out / np.linalg.norm(out) * np.sqrt(UPPER ** 2 - along ** 2)
    down, on = (elbow - shoulder) / UPPER, (wrist - elbow) / FORE
    ahead = on - down * (on @ down)
    ahead = ahead / np.linalg.norm(ahead)
    upper = np.stack([np.cross(ahead, -down), ahead, -down], 1)
    bend = np.degrees(np.arccos(np.clip(down @ on, -1, 1)))
    fore = upper @ about(0, bend)
    own = np.zeros(3) if hand is None else angles(fore.T @ hand)
    return {f"arm_{side}": angles(upper), f"forearm_{side}": np.array([bend, 0, 0]), f"hand_{side}": own}


def holding(gun):
    """The turns of both arms, if the gun is there."""
    grip, way = np.array(gun[:3]), turned(gun[3], 0, gun[4])
    fist = way @ about(0, 90)                                         # at rest it points down
    right = reach("right", grip + fist @ [0, 0, WRIST - HAND], fist)
    # The left hand goes on as its forearm does, so the wrist is as far before it as that is long.
    below = grip + way @ SUPPORT
    wrist = below
    for _ in range(30):
        left = reach("left", wrist, None)
        fore = turned(*left["arm_left"]) @ turned(*left["forearm_left"])
        wrist = below + fore @ [0, 0, WRIST - HAND]
    far = np.linalg.norm(wrist - [-10, 0, SHOULDER])
    assert far < UPPER + FORE, ("the left arm is too short", gun, far)
    return {**right, **left}


def seen_from(torso, grip):
    """The gun level and straight ahead of him, however the torso is turned."""
    back = turned(*torso).T
    way = back @ [0, 1, 0]
    foot = np.array([0, 0, 28.0])
    at = back @ (np.array(grip) - foot) + foot
    return (*at, np.degrees(np.arcsin(way[2])), np.degrees(np.arctan2(-way[0], way[1])))


def arms(keys, steps=1):
    """Tracks for both arms from (part of the time, gun). In between they are worked out too, so
    that no hand leaves the gun."""
    tracks, last = {}, {}
    for i, (at, gun) in enumerate(keys):
        before = keys[i - 1] if i else (at, gun)
        for step in range(1 if i else steps, steps + 1):
            part = step / steps
            mixed = [a + (c - a) * b.smooth(part) for a, c in zip(before[1], gun)]
            for name, turns in holding(mixed).items():
                if name in last:                                      # the short way round
                    turns = turns + 360 * np.round((last[name] - turns) / 360)
                last[name] = turns
                tracks.setdefault(name, []).append((before[0] + (at - before[0]) * part, tuple(np.round(turns, 2))))
    return tracks


def carried(own, swing):
    """The bandit's legs and body, with the gun held still but for a little sway."""
    tracks = []
    for track in own["tracks"]:
        name = track["part"]
        if "arm" in name:
            continue
        tracks.append(track)
    x, y, z, up, left = READY
    keys = []
    for i in range(13):
        by = np.sin(4 * np.pi * i / 12)
        keys.append((i / 12, (x, y + swing * 0.12 * by, z - swing * 0.1 * by, up + swing * by, left)))
    for name, turns in arms(keys).items():
        tracks.append({"part": name, "keys": [[round(at * own["duration"], 4), list(v)] for at, v in turns]})
    return {**own, "tracks": sorted(tracks, key=lambda t: t["part"])}


walk = carried(b.walk, 1.5)
run = carried(b.run, 4)
# Aiming, the left shoulder comes ahead, and the head and feet stay where they were.
LEANS = (-7, 0, -22)
AIM = seen_from(LEANS, (5.0, 9.5, 44.5))
KICKED = seen_from((-4, 0, -21), (5.0, 8.3, 45.2))
KICKED = (*KICKED[:3], KICKED[3] + 5, KICKED[4])
HALF = tuple((a + c) / 2 for a, c in zip(READY, AIM))
stand = clip(3.2, {
    "leg_left": [(0, (12, 4, 0)), (0.5, (10, 4, 0)), (1, (12, 4, 0))], "leg_right": [(0, (0, -5, 0)), (0.5, (2, -5, 0)), (1, (0, -5, 0))],
    "shin_left": [(0, (-20, 0, 0)), (0.5, (-17, 0, 0)), (1, (-20, 0, 0))], "shin_right": [(0, (-10, 0, 0)), (0.5, (-13, 0, 0)), (1, (-10, 0, 0))],
    "torso": [(0, (-6, 0, 0)), (0.5, (-4, 0, 0)), (1, (-6, 0, 0))],
    "head": [(0, (2, 0, 0)), (0.3, (2, 0, 22)), (0.5, (2, 0, 22)), (0.8, (2, 0, -20)), (1, (2, 0, 0))],
    **arms([(0, READY), (0.5, (*READY[:2], READY[2] + 0.5, *READY[3:])), (1, READY)], 3),
}, None, True)
startled = clip(0.35, {
    "torso": [(0, (-5, 0, 0)), (0.4, (3, 0, -4)), (1, (-6, 0, -10))],
    "head": [(0, (2, 0, 0)), (1, (4, 0, 10))],
    "leg_left": [(0, (12, 4, 0)), (1, (24, 4, 10))], "leg_right": [(0, (0, -5, 0)), (1, (-10, -5, 10))],
    "shin_left": [(0, (-20, 0, 0)), (1, (-30, 0, 0))], "shin_right": [(0, (-10, 0, 0)), (1, (-22, 0, 0))],
    **arms([(0, READY), (0.3, READY), (1, HALF)], 6),
}, {"torso": [(0, (0, 0, 0)), (1, (0, 0, -1))]})
LEGS = {
    "leg_left": [(0, (28, 5, 22))], "leg_right": [(0, (-6, -7, 22))],
    "shin_left": [(0, (-32, 0, 0))], "shin_right": [(0, (-28, 0, 0))],
}
HEAD = (6, 7, 22)
DOWN = {"torso": [(0, (0, 0, -1.8))]}
aim = clip(0.7, {
    "torso": [(0, (-6, 0, -10)), (0.35, LEANS), (1, LEANS)], "head": [(0, (4, 0, 10)), (0.35, HEAD), (1, HEAD)],
    **arms([(0, HALF), (0.35, AIM), (1, AIM)], 6), **LEGS,
}, DOWN)
swing = clip(0.6, {"torso": [(0, LEANS)], "head": [(0, HEAD)], **arms([(0, AIM)]), **LEGS}, DOWN)
shoot = clip(0.8, {
    "torso": [(0, (-4, 0, -21)), (0.12, LEANS), (1, LEANS)],
    "head": [(0, (4, 7, 21)), (0.12, HEAD), (1, HEAD)],
    **arms([(0, KICKED), (0.12, AIM), (1, AIM)], 4), **LEGS,
}, DOWN)
hurt = clip(0.14, {
    "torso": [(0, (9, 0, 10)), (1, (-4, 0, 0))], "head": [(0, (-12, 0, 8)), (1, (2, 0, 0))],
    **arms([(0, (*READY[:3], READY[3] - 14, READY[4] + 8)), (1, READY)], 3),
    "leg_left": [(0, (24, 4, 0)), (1, (12, 4, 0))], "shin_left": [(0, (-40, 0, 0)), (1, (-20, 0, 0))],
    "leg_right": [(0, (8, -5, 0)), (1, (0, -5, 0))], "shin_right": [(0, (-28, 0, 0)), (1, (-10, 0, 0))],
})

if __name__ == "__main__":
    pack = Path(sys.argv[1])
    out = pack / "npcs/raider"
    out.mkdir(parents=True, exist_ok=True)
    b.vox(out / "raider.vox", [p.cells for p in parts])
    rig = b.rig(parts)
    for one in rig:
        one["model"] = one["model"].replace("bandit.vox", "raider.vox")
    clips = dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=aim, swing=swing, aim=aim, shoot=shoot, hurt=hurt, die=b.die)
    (out / "raider.rig.json").write_text(json.dumps({"name": "Raider", "parts": rig, "clips": clips}, default=float))
    for name in ("plate_carrier", "combat_helmet", "heavy_suit", "heavy_helmet"):
        part = next(p for p in parts if p.name == name)
        folder = pack / "items" / name
        folder.mkdir(parents=True, exist_ok=True)
        # The stash shows things from the right, and this one is only something from the front.
        cells = np.rot90(part.cells, -1) if name in ("plate_carrier", "heavy_suit", "heavy_helmet") else part.cells
        b.vox(folder / f"{name}.vox", [cells])
        (folder / f"{name}.points.json").write_text(json.dumps({"size": list(cells.shape), "points": {}}))
    print({p.name: int((p.cells > 0).sum()) for p in parts}, len(b.PALETTE), "colours")
