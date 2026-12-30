"""The arms that hold the guns: hands in several poses, sleeves, and gloves to be worn. Run from this folder: make.py ../../../packs/core

Everything is measured in the voxels of the guns, 2.5 mm: x to the right, y towards the muzzle, z up. But
the arms' own voxels are twice as big, and their limbs square, as they belong to the same people as the
bandits do, with the same gloves and overalls. Each pose has 0 where it holds: at the grip of a gun, under
a magazine, or on top of the rear end of a slide. A hand is made of rods, one for each bone, so that
fingers bend around what they hold."""
import json
import struct
import sys
from pathlib import Path

import numpy as np

rng = np.random.default_rng(11)
PALETTE = {}


def ink(text):
    return PALETTE.setdefault(text, len(PALETTE) + 1)


CELL = 2                                                # the edge of a voxel of the arms, in those of the guns


class Look:
    """The colours of a hand: its back, the knuckles, what faces the thing it holds, the lines between the
    fingers, and the wrist."""

    def __init__(self, back, knuckles, palm, seam, wrist):
        self.back, self.knuckles, self.palm = ([ink(c) for c in colours] for colours in (back, knuckles, palm))
        self.seam, self.wrist = ink(seam), [ink(c) for c in wrist]


LOOKS = {
    # Nothing on them: dirty nails and a scraped knuckle.
    "bare_hands": Look(("#9a7658", "#8c6a4e"), ("#a87e62", "#92604a"), ("#a88468", "#9c7a5e"), "#50382a", ("#947054", "#886648")),
    # The bandits' gloves.
    "work_gloves": Look(("#604a2c", "#523e26"), ("#745a38", "#6a5232"), ("#3a2e1e", "#33281a"), "#241c12", ("#2c2822", "#34302a")),
    # What the raiders wear.
    "dark_gloves": Look(("#2a2c30", "#24262a"), ("#3c4046", "#34383e"), ("#1e2022", "#1a1c1e"), "#101214", ("#3a3e44", "#30343a")),
}
CLOTH = [ink("#3e4642"), ink("#363e3a"), ink("#464c46")]  # their overalls
GRIME = [ink("#262824"), ink("#2e2a22")]
HEM = ink("#262824")


def thick(away):
    """Nearly square, and not round."""
    return (np.abs(away) ** 6).sum(-1) ** (1 / 6)


def cells(low, high):
    """The middle of every voxel between two corners, and the lowest corner."""
    low = np.floor(np.array(low, float) / CELL).astype(int)
    size = np.ceil(np.array(high, float) / CELL).astype(int) - low
    axes = [(np.arange(n) + 0.5 + l) * CELL for n, l in zip(size, low)]
    return np.stack(np.meshgrid(*axes, indexing="ij"), -1), low


def patches(size, big=2):
    """From 0 to 1, the same for a few voxels side by side, as dirt is."""
    size = np.array(size)
    few = rng.random(tuple(size // big + 1))
    return few[tuple(np.indices(tuple(size)) // big)]


def rod(at, a, b, ra, rb):
    """How far each place is from a rod with round ends, less than 0 inside of it."""
    a, b = np.array(a, float), np.array(b, float)
    way = b - a
    along = np.clip(((at - a) @ way) / max(way @ way, 1e-9), 0, 1)
    return thick(at - a - along[..., None] * way) - (ra + (rb - ra) * along)


class Hand:
    """Groups of rods. Where two groups meet there is a seam."""

    def __init__(self, wrist):
        self.wrist, self.groups, self.knuckles = np.array(wrist, float), [], []

    def add(self, *points, r, smooth=0.0):
        """A finger through these points, thinner towards its tip."""
        radii = np.linspace(r, r * 0.86, len(points))
        self.groups.append(([(a, b, ra, rb) for a, b, ra, rb in zip(points, points[1:], radii, radii[1:])], len(points) > 2 and smooth == 0))
        if smooth == 0:
            self.knuckles += [np.array(p, float) for p in points[:-1]]
        return self

    def palm(self, *rods):
        self.groups.append(([(a, b, r, r) for a, b, r in rods], False))
        return self

    def cells(self, inner, look):
        """`inner` tells which side of a place faces what is held."""
        ends = np.array([p for rods, _ in self.groups for a, b, _, _ in rods for p in (a, b)] + [self.wrist])
        at, low = cells(ends.min(0) - 12, ends.max(0) + 12)
        far = np.stack([np.min([rod(at, *r) for r in rods], 0) for rods, _ in self.groups])
        order = np.sort(far, 0)
        solid = order[0] < 0
        v = np.zeros(solid.shape, np.uint8)
        noise = patches(solid.shape)
        v[solid] = np.choose((noise * 2).astype(int), look.back)[solid]
        dark = solid & inner(at)
        v[dark] = np.choose((noise * 2).astype(int), look.palm)[dark]
        for p in self.knuckles:
            near = solid & ~dark & (thick(at - p) < 4.6) & (order[0] > -2.2)
            v[near] = np.choose((noise * 2).astype(int), look.knuckles)[near]
        fingers = np.array([is_finger for _, is_finger in self.groups])
        first = np.argmin(far, 0)
        seam = solid & (order[1] - order[0] < 1.3) & (order[0] > -2.4) & fingers[first]
        v[seam] = look.seam
        # Behind the wrist is where a glove ends.
        band = thick(at - self.wrist) < 8.4
        v[band] = np.choose((noise * 2).astype(int), look.wrist)[band]
        return v, low


def front(z):
    """Where the front of every gun's grip is at this height, and its back."""
    return 13 + 0.23 * z


def back(z):
    return -6.5 + 0.37 * min(z, 2)


# The right hand on the grip. Three fingers go around the front, and one is at the trigger.
grip = Hand((5, -33, -10))
for z in (1.5, -6, -13.5):
    f, b = front(z), back(z)
    grip.add((10.5, b + 3, z + 1), (10.5, f + 1, z), (3, f + 5, z - 0.5), (-7.5, f + 2, z - 1), (-10, f - 6, z - 1), r=4.1)
grip.add((10.5, -3, 10), (11, 13, 13.5), (9.5, 24, 14), (3, 30, 12.5), r=4.0)
grip.add((-3, -12, 9), (-9.5, 0, 14.5), (-10.5, 12, 15.5), r=4.6)
heel = (4, -22, -7)
grip.palm(((9, -5, 8), heel, 7.5), ((9, -8, -4), heel, 7.5), ((8, -9, -11), heel, 7.0), ((-2, -13, 7), heel, 7.0), (heel, (5, -33, -10), 7.6))

# The same with the thumb up, at the lever on the side of the gun.
switch = Hand(grip.wrist)
switch.groups = [group for i, group in enumerate(grip.groups) if i != 4]
switch.knuckles = [p for p in grip.knuckles if p[0] > -9 or p[1] < -5]
switch.add((-4, -13, 10), (-11, -4, 18), (-11.5, 6, 23), r=4.6)

# The left hand of a pistol: around the fingers of the right one.
cup = Hand((-17, -28, -18))
for z in (0, -7, -14, -20.5):
    f = front(z)
    cup.add((-17, f - 8, z), (-14.5, f + 7, z), (-3, f + 13.5, z), (10, f + 11.5, z), (16, f + 4, z), r=3.9)
cup.add((-15, -8, 5), (-15, 6, 10), (-11.5, 20, 13.5), (-10, 32, 14.5), r=4.4)
heel = (-17, -14, -9)
cup.palm(((-18, 4, -1), heel, 6.2), ((-18, 2, -9), heel, 6.4), ((-18, 0, -17), heel, 6.2), ((-15, -8, 3), heel, 6.5), (heel, (-17, -28, -18), 7.4))

# The left hand under a magazine, or on whatever else is that wide.
def under(half, wrist, up=11):
    hand = Hand(wrist)
    out = half + 3.9
    for y in (-10.5, -3, 4.5, 12):
        hand.add((half - 2, y, -8), (out, y, -3), (out + 0.4, y + 0.5, up - (0 if abs(y - 1) < 6 else 2.5)), r=3.9)
    hand.add((-half + 1, -9, -8), (-out - 0.8, -5, -2), (-out - 0.6, 3, up), r=4.4)
    heel = (-7, -14, -11)
    return hand.palm(((3, -9, -8), heel, 5.6), ((3, -2, -8), heel, 6), ((3, 5, -8), heel, 6), ((3, 11, -8), heel, 5.6), ((-6, -9, -8), heel, 6), (heel, wrist, 7.4))


hold = under(6.5, (-17, -28, -20))
guard = under(8.5, (-16, -31, -22), 9)

# The left hand over the top of a slide, thumb towards the shooter.
rack = Hand((-27, -13, 6))
for y in (-7, 0.5, 8, 15):
    rack.add((-3, y, 7), (7, y, 6), (10, y, -1), (9.4, y - 0.5, -9), r=3.9)
rack.add((-10, -8, 4), (-10.5, -10, -2), (-9.6, -4, -7), r=4.4)
heel = (-15, -7, 7)
rack.palm(((-2, -6, 7), heel, 5.6), ((-2, 1, 7), heel, 6), ((-2, 8, 7), heel, 6), ((-3, 14, 7), heel, 5.4), (heel, (-27, -13, 6), 7.4))


# The left hand with a finger through a ring, straight on from its arm.
pull = Hand((-10, -56, 1))
pull.add((0, -22, 8), (1, -6, 9), (1.5, 3, 4), (0.5, 2, -5), r=4.1)
for x, y, z in ((-8, 0, 8), (-15.5, -1.5, 7), (-22.5, -4, 5)):
    pull.add((x, y - 21, z), (x, y - 7, z), (x, y - 3, z - 9), (x, y - 11, z - 13), r=3.9)
pull.add((4, -34, 1), (9, -22, -2), (6, -9, -5), r=4.6)
heel = (-9, -42, 3)
pull.palm(((0, -23, 6), heel, 5.8), ((-8, -22, 6), heel, 6.2), ((-15, -23, 5), heel, 6.2), ((-21.5, -25, 4), heel, 5.6), ((4, -33, 1), heel, 6), (heel, pull.wrist, 7.4))

# The right hand around a haft as thick as a wrist, which goes up through it. The thumb is on the side of what is at its end.
fist = Hand((4, -31, -16))
for z, short in ((11.5, 0), (4, 0), (-3.5, 0.5), (-11, 1.5)):
    fist.add((10.5, -7, z + 1), (12, 5, z), (5, 12.2, z - 0.5), (-6, 11.6, z - 1), (-12 + short, 3, z - 1.5), (-9.5 + short, -5, z - 1.5), r=3.9)
fist.add((-4, -14, 11), (-11.5, -4, 18.5), (-9.5, 8, 20), (-1, 12.5, 19.5), r=4.3)
heel = (3, -20, -9)
fist.palm(((8, -13.5, 11), heel, 6.6), ((8, -14, 3), heel, 6.8), ((7, -14.5, -5), heel, 6.8), ((6, -15, -12), heel, 6.2), ((-3, -15, 9), heel, 6.6), (heel, fist.wrist, 7.4))


def sleeve():
    """From the wrist, at 0, back to the elbow."""
    long = 118
    at, low = cells((-20, -long, -20), (20, 6, 20))
    x, back, z = at[..., 0], -at[..., 1], at[..., 2]
    # Cloth hangs in a few deep folds.
    fold = np.where((back > 20) & ((back + x * 0.35) % 26 < 5), 1.2, 0)
    r = np.interp(back, [-6, 6, 12, 60, long], [7.2, 7.6, 10.6, 13.2, 15.5]) - fold
    solid = thick(np.stack([x, 0 * x, z * 1.05], -1)) < r
    noise = patches(solid.shape, 3)
    v = np.zeros(solid.shape, np.uint8)
    v[solid] = np.choose((noise * 3).astype(int), CLOTH)[solid]
    dirt = solid & (patches(solid.shape, 2) < 0.16)
    v[dirt] = np.choose((noise * 2).astype(int), GRIME)[dirt]
    v[solid & (fold > 0)] = GRIME[0]
    v[solid & (back > 9) & (back < 13)] = HEM
    cuff = solid & (back <= 9)
    v[cuff] = np.choose((noise * 2).astype(int), GRIME)[cuff]
    return v, low


def upper_sleeve():
    """From the elbow, at 0, back to the shoulder."""
    long = 132
    at, low = cells((-24, -long, -24), (24, 16, 24))
    x, back, z = at[..., 0], -at[..., 1], at[..., 2]
    fold = np.where((back > 14) & ((back - x * 0.3) % 30 < 5), 1.2, 0)
    # Its end is round, so that an elbow has no gap however it is bent.
    r = np.interp(back, [-15, -11, -5, 4, 60, long], [4.0, 11.0, 15.0, 16.2, 17.5, 20.0]) - fold
    solid = thick(np.stack([x, 0 * x, z * 1.05], -1)) < r
    noise = patches(solid.shape, 3)
    v = np.zeros(solid.shape, np.uint8)
    v[solid] = np.choose((noise * 3).astype(int), CLOTH)[solid]
    dirt = solid & (patches(solid.shape, 2) < 0.16)
    v[dirt] = np.choose((noise * 2).astype(int), GRIME)[dirt]
    v[solid & (fold > 0)] = GRIME[0]
    return v, low


# What a glove looks like that lies flat, from the wrist up: across, from and to, half as wide.
FLAT = [((0, 0), (0, 14), 9), ((0, 14), (0, 28), 11), ((-8, 28), (-10, 46), 3), ((-2.5, 30), (-3, 51), 3),
        ((3, 30), (4, 50), 3), ((8, 28), (10, 43), 2.8), ((9, 14), (19, 28), 3.6)]


def pair(look):
    """Both gloves, one half over the other, to be seen from the side."""
    at, low = cells((-8, -30, -4), (8, 34, 66))
    x, y, z = at[..., 0], at[..., 1], at[..., 2]
    v = np.zeros(x.shape, np.uint8)
    for deep, across, up, side in ((-4, 12, 8, -1), (3, -8, 0, 1)):
        there = np.stack([(y - across) * side, z - up], -1)
        far, seams = np.full(x.shape, 99.0), np.full(x.shape, 99.0)
        for i, (a, b, r) in enumerate(FLAT):
            this = rod(there, a, b, r, r)
            if i > 1:
                seams = np.where(this < 0, np.minimum(seams, -this), seams)
            far = np.minimum(far, this)
        solid = (far < 0) & (np.abs(x - deep) < 3.2)
        noise = patches(x.shape, 3)
        v[solid] = np.choose((noise * 2).astype(int), look.back)[solid]
        up = there[..., 1]
        v[solid & (up > 24) & (up < 29)] = look.knuckles[0]
        v[solid & (up > 29) & (seams < 1.1)] = look.seam
        v[solid & (up < 5)] = look.wrist[0]
    return v, low


def cut(v, low):
    at = np.argwhere(v > 0)
    a, b = at.min(0), at.max(0) + 1
    return v[tuple(slice(i, j) for i, j in zip(a, b))], low + a


def chunk(name, data):
    return name + struct.pack("<II", len(data), 0) + data


def write_vox(path, models):
    body = b""
    for cells in models:
        assert max(cells.shape) <= 256, f"{path}: {cells.shape}"
        at = np.argwhere(cells > 0)
        voxels = np.c_[at, cells[tuple(at.T)]].astype(np.uint8)
        body += chunk(b"SIZE", struct.pack("<III", *map(int, cells.shape)))
        body += chunk(b"XYZI", struct.pack("<I", len(voxels)) + voxels.tobytes())
    colors = bytearray(1024)
    for text, i in PALETTE.items():
        colors[4 * (i - 1):4 * i] = bytes.fromhex(text[1:]) + b"\xff"
    body += chunk(b"RGBA", bytes(colors))
    path.write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)


def save(folder, name, cells, low, **points):
    folder.mkdir(parents=True, exist_ok=True)
    cells, low = cut(cells, low)
    write_vox(folder / f"{name}.vox", [cells])
    whole = {"model": f"{name}.vox", "size": [int(n) for n in cells.shape],
             "points": {point: [float(n) for n in np.array(at) / CELL - low] for point, at in points.items()}}
    (folder / f"{name}.points.json").write_text(json.dumps(whole, indent=2) + "\n")


# The left hand of somebody else, hanging from its wrist at 0. The palm is towards the body, or, to hold
# something up when the arm is bent, ahead. Their arms are thick, so it is bigger than a hand should be.
def hanging(palm_ahead, big=1.4):
    def at(x, y, z):
        return tuple(big * n for n in ((-y, x, z) if palm_ahead else (x, y, z)))
    hand = Hand((0, 0, 0))
    for y, long in ((-10, 0), (-3, 2), (4, 3), (11, 1)):
        hand.add(at(-1, y, -20), at(1, y, -30 - long), at(7, y, -37 - long), r=4.2 * big)
    hand.add(at(1, 7, -7), at(4, 16, -16), at(7, 15, -26), r=4.6 * big)
    heel = at(0, 0, -7)
    return hand.palm(*((at(-1, y, -19), heel, r * big) for y, r in ((-9, 5.6), (-2, 6), (4, 6), (10, 5.6))), (heel, (0, 0, 2), 7.6 * big))


HANDS = {
    # What faces the thing that is held is darker.
    "grip": (grip, lambda at: (abs(at[..., 0]) < 8) & (at[..., 1] < 12) & (at[..., 1] > -9)),
    "switch": (switch, lambda at: (abs(at[..., 0]) < 8) & (at[..., 1] < 12) & (at[..., 1] > -9)),
    "cup": (cup, lambda at: (at[..., 0] > -14) & (at[..., 0] < 13) & (at[..., 1] < 20)),
    "hold": (hold, lambda at: (abs(at[..., 0]) < 8.6) & (at[..., 2] > -5)),
    "guard": (guard, lambda at: (abs(at[..., 0]) < 10.6) & (at[..., 2] > -5)),
    "rack": (rack, lambda at: (abs(at[..., 0]) < 8) & (at[..., 2] < 4)),
    "loose": (hanging(False), lambda at: (at[..., 0] > 2) & (at[..., 2] < -8)),
    "support": (hanging(True), lambda at: (at[..., 1] > 2) & (at[..., 2] < -8)),
}
# Made after everything else, whose patches stay as they were that way.
LATER = {"pull": (pull, lambda at: (at[..., 2] < 1) & (at[..., 1] > -34))}
LAST = {"fist": (fist, lambda at: at[..., 0] ** 2 + at[..., 1] ** 2 < 12 ** 2)}

if __name__ == "__main__":
    pack = Path(sys.argv[1]) / "arms"
    for look, colours in LOOKS.items():
        for name, (hand, inner) in HANDS.items():
            save(pack / look / name, name, *hand.cells(inner, colours), hold=(0, 0, 0), wrist=hand.wrist)
    for look in ("work_gloves", "dark_gloves"):
        save(pack.parent / "items" / look, look, *pair(LOOKS[look]))
    save(pack / "sleeve", "sleeve", *sleeve(), wrist=(0, 0, 0))
    save(pack / "upper_sleeve", "upper_sleeve", *upper_sleeve(), elbow=(0, 0, 0))
    for later in (LATER, LAST):
        for look, colours in LOOKS.items():
            for name, (hand, inner) in later.items():
                save(pack / look / name, name, *hand.cells(inner, colours), hold=(0, 0, 0), wrist=hand.wrist)
