"""make.py PACK: the player's own body, with everything on it that one can wear, as models with joints and clips.

It is built like the bandit, and stands as he does, or as the raider does with a gun in both hands. The gear comes
from their own files. What can look different is a part of its own: the head, the hair, and the shirt and the
trousers, which end at the top of the belt, so that any of one goes with any of the other.

Looks change colours for other colours (docs/CONTENT.md), so shirt, trousers and hands use few of them, and the same
ones as the arms that one sees in a raid."""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE))


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE.parent / name / "make.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


bandit, raider = load("bandit"), load("raider")
THEIRS = {"bandit": (bandit.parts, list(bandit.PALETTE)), "raider": (raider.parts, list(raider.b.PALETTE))}

# His body once more, with colours and chances of its own.
b = load("bandit")
b.PALETTE.clear()
b.rng = np.random.default_rng(23)
ink, pick, rounded, worn, Part = b.ink, b.pick, b.rounded, b.worn, b.Part


def of(text):
    return ink(*bytes.fromhex(text))


CLOTH = b.SUIT[:] = [of("3e4642"), of("363e3a"), of("464c46")]
SEAM = of("262824")
b.GRIME[:] = [SEAM, of("2e2a22")]
b.BOOT[:] = [ink(44, 38, 32), ink(52, 45, 38)]
b.SOLE = ink(22, 20, 18)
b.STRAP = ink(40, 38, 34)
b.PAD[:] = [ink(66, 60, 52), ink(54, 50, 44), ink(78, 70, 58)]
b.STEEL[:] = [ink(118, 120, 120), ink(96, 98, 100), ink(140, 142, 140)]
# As on the bare hands.
SKIN = [of("9a7658"), of("a07a5c")]
LIGHT, SHADOW, LIPS = of("a88468"), of("886648"), of("92604a")
WHITE, EYE = ink(172, 160, 144), ink(34, 30, 28)
HAIR = [of("4a3626"), of("3e2c1e"), of("56402e")]
BELT = 31                                                             # the shirt begins above it


def shirt(x, y, z):
    """With a collar, a row of buttons and a pocket."""
    side = abs(x + 0.5)
    solid = b.torso(x, y, z)
    if z < BELT or not solid:
        return 0
    if z >= 48 and y >= 0 and side < 4 - (z - 47):                    # open at the neck
        return SKIN[0] if y < 2 else 0
    if z == 47 and y >= 2 and side < 3:
        return SEAM
    if y >= 2 and x == 0:
        return SEAM if z % 4 == 2 else CLOTH[1]
    if y >= 2 and 1 < x < 5 and 40 <= z < 44:
        return SEAM if z == 43 else CLOTH[2]
    if z == BELT:
        return CLOTH[1]
    return worn(x, y, z, CLOTH, b.GRIME, 0.035)


def hips(x, y, z):
    """The top of the trousers, with the belt."""
    solid = b.torso(x, y, z)
    if z >= BELT or not solid:
        return 0
    if z >= 29:
        return b.STEEL[0] if abs(x + 0.5) < 1.5 and y > 0 else b.STRAP
    return SEAM if x == 0 and y > 0 else pick(CLOTH)


def head(x, y, z):
    side = abs(x + 0.5)
    if z < 50:
        return SHADOW if rounded(x, y, 0, -0.4, 2.2, 2.2, 2) else 0
    if y == 4:
        return LIGHT if side < 1 and z == 54 else SKIN[0] if side < 1 and z == 53 else 0    # the nose
    if 3.7 < side < 5 and -1 <= y < 1 and 53 <= z < 56:
        return SHADOW if z == 53 else SKIN[0]                         # the ears
    # The jaw is narrower.
    if not rounded(x, y, 0, 0, 3.7 - (0.7 if z == 50 else 0), 4.0, 2.6):
        return 0
    if y >= 3 or y == 2 and side > 2:
        if z == 55 and 1 < side < 3:
            return EYE if side < 2 else WHITE
        if z == 56 and 0.9 < side < 3.2:
            return HAIR[1]                                            # the brows
        if z == 51 and side < 2:
            return LIPS
        if z == 54 and 1 < side < 3 or z == 52 and side < 1:
            return SHADOW
        if z in (53, 54) and 2 < side:
            return LIGHT
    return pick(SKIN)


def scalp(x, y, z):
    """How far hair is from the skin: 0 in the head, 1 on it, or None further out."""
    if z < 60 and rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
        return 0
    return 1 if z < 61 and rounded(x, y, 0, 0, 4.7 - (0.8 if z == 60 else 0), 5.0 - (0.8 if z == 60 else 0), 2.6) else None


def strand(x, y, z):
    return HAIR[(x * 3 + y * 5 + (z // 3)) % 3] if b.rng.random() < 0.75 else pick(HAIR)


def short_hair(x, y, z):
    if scalp(x, y, z) != 1:
        return 0
    side = abs(x + 0.5)
    low = 58 if y >= 3 else 57 if y >= 1 else 56 if y >= -1 else 52
    if side > 3.7 and -1 <= y < 1 and z < 57:
        return 0                                                      # the ears
    return strand(x, y, z) if z >= low else 0


def long_hair(x, y, z):
    """Down to the shoulders at the back, with a parting."""
    side = abs(x + 0.5)
    if z < 50:
        return strand(x, y, z) if -5 <= y < -3 and side < 4.2 - (0.8 if z < 47 else 0) and z >= 45 else 0
    if scalp(x, y, z) != 1:
        return 0
    low = 59 if y >= 3 and side < 2 else 57 if y >= 3 else 53 if y >= 1 else 50
    if z == 60 and x == 1:
        return HAIR[1]
    return strand(x, y, z) if z >= low else 0


def small_vest(x, y, z):
    """The fisherman's vest: open down the front, cut out for neck and arms, with a pocket on each side."""
    cloth = [of("68624e"), of("615b48"), of("6f6954")]
    seam, dark, buckle = of("4e4834"), of("1a1c1c"), ink(176, 150, 84)
    side = abs(x + 0.5)
    if 46 <= z < 49 and 2.6 < side < 5 and -5 <= y < 5 and not (z < 48 and abs(y + 0.5) < 4):
        return seam if side > 4 else pick(cloth)                      # over the shoulders
    if y >= 5:                                                        # the pockets
        if not (35 <= z < 40 and 1.6 < side < 5.6 and y == 5):
            return 0
        return buckle if z == 38 and int(side) == 3 else seam if z == 39 else pick(cloth)
    if not 34 <= z < 47 or not rounded(x, y, 0, 0, 7.2, 5.0) or rounded(x, y, 0, 0, 6.1, 3.9):
        return 0
    if z > 41 and side > 5.4 or y > 0 and side < 1 + max(0, z - 42) * 0.5:
        return 0                                                      # the arms, and the front
    if y > 0 and side < 2 and z < 42:
        return dark if z % 3 == 0 else seam
    return seam if z in (34, 46) else pick(cloth)


def expedition_pack(x, y, z):
    """The largest: wider than his shoulders with its side pockets, and with the roll as high as his ears. The top
    slopes away from the head, which needs that room to look up."""
    canvas, lids = [of("9a7a36"), of("8c6e30"), of("a68642")], [of("4e4a3a"), of("46422f")]
    seam, dark = of("5e4a20"), of("1a1c1c")
    side = abs(x + 0.5)
    if z >= 54:                                                       # the roll, under two straps
        if side < 10.6 and np.hypot(y + 13.5, z + 0.5 - 56.6) < 2.7:
            return dark if 4.4 < side < 6 else of("6e7264") if side > 9.6 else pick([of("565c4e"), of("4c5246")])
        return 0
    if -16 <= y < (-5 if z > 43 else -4) and 28 <= z and z < 54 - max(0, y + 11) * 0.9:
        if (side / 8.8) ** 5 + (abs(y + 10.5) / 6.4) ** 6 <= 1:
            if z >= 46:                                               # the lid
                return seam if z == 46 or side > 7.6 else pick(lids)
            if y == -16 and 4.4 < side < 6 or z in (33, 41) and side > 6:
                return dark                                           # straps down the back and around the sides
            return b.worn(x, y, z, canvas, [seam], 0.05)
    if -19 <= y < -16 and 29 <= z < 43 and side < 6.6:                # two pockets, one over the other
        return seam if z in (35, 36, 42) or side > 5.6 or side < 0.6 and z > 36 else pick(canvas)
    if 8 <= side < 12 and -15 <= y < -6 and 29 <= z < 45:             # one on each side
        return dark if z == 40 else seam if z == 44 or side > 11 and y in (-15, -7) else pick(canvas)
    return 0


def theirs(whose, name):
    parts, colours = THEIRS[whose]
    part = next(p for p in parts if p.name == name)
    names = np.array([0] + [ink(*c) for c in colours])
    own = Part(name, part.low, part.high, part.joint, part.parent)
    own.cells = names[part.cells]
    return own


parts = [
    Part("torso", (-9, -4, 28), (9, 4, 50), (0, 0, 28), points={"feet": (0, 0, 0)}).fill(shirt),
    Part("hips", (-9, -4, 28), (9, 4, 31), (0, 0, 28), "torso").fill(hips),
    Part("head", (-5, -4, 48), (5, 5, 60), (0, 0, 49), "torso").fill(head),
    Part("short_hair", (-5, -5, 50), (5, 5, 61), (0, 0, 57), "head").fill(short_hair),
    Part("long_hair", (-5, -5, 45), (5, 5, 61), (0, 0, 57), "head").fill(long_hair),
    *b.arm(-1), *b.arm(1),
    *b.leg(-1), *b.leg(1),
    *(theirs("bandit", name) for name in ("helmet", "hard_hat", "vest", "soft_vest", "padded_jacket", "backpack")),
    *(theirs("raider", name) for name in ("combat_helmet", "heavy_helmet", "plate_carrier", "heavy_suit")),
]
parts = b.with_hands(parts, "loose")
parts.append(Part("small_vest", (-9, -5, 33), (9, 6, 49), (0, 0, 33), "torso").fill(small_vest))
# Last, so that the dirt on the others stays where it was.
parts.append(Part("expedition_pack", (-12, -19, 28), (12, -4, 60), (0, -4, 30), "torso").fill(expedition_pack))
# With a gun, the left hand is below it.
left = next(p for p in parts if p.name == "hand_left")
left.points["support"] = left.points["loose"]


def still(own, turns):
    """A clip in which the head keeps to the front, as whoever is looked at does."""
    tracks = [dict(t) for t in own["tracks"]]
    for track in tracks:
        if track["part"] == "head":
            track["keys"] = [[round(at * own["duration"], 4), list(turn)] for at, turn in turns]
    return {**own, "tracks": tracks}


stand = still(b.stand, [(0, (2, 0, 0)), (0.4, (0, 0, 3)), (0.6, (0, 0, 3)), (1, (2, 0, 0))])
hold = still(raider.stand, [(0, (4, 0, 0)), (0.5, (3, 0, 4)), (1, (4, 0, 0))])

# As others see them in a raid.
moves = importlib.import_module("moves").clips(b, raider)

if __name__ == "__main__":
    out = Path(sys.argv[1]) / "player"
    out.mkdir(parents=True, exist_ok=True)
    b.vox(out / "player.vox", [p.cells for p in parts])
    rig = b.rig(parts)
    for one in rig:
        one["model"] = one["model"].replace("bandit.vox", "player.vox")
    whole = {"name": "Player", "parts": rig, "clips": dict(stand=stand, hold=hold, **moves)}
    (out / "player.rig.json").write_text(json.dumps(whole, default=float))
    print({p.name: int((p.cells > 0).sum()) for p in parts}, len(b.PALETTE), "colours")
