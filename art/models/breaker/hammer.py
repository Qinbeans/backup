"""hammer.py PACK [PICTURE]: the Breaker's hammer, as it lies around, is carried, and is in his own hands (see make.py).

A block of iron with its edges knocked round, two rings that hold it, and a haft of ash with cloth around it where
hands go. One voxel is 2.5 mm, y goes along the haft to the head, z the way it strikes. 0 is where the right fist is."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).parent.parent / "ar15"))
import voxels

np = voxels.np
voxels.LOW, voxels.SIZE = np.array([-30, -64, -56]), np.array([60, 400, 112])
voxels.X, voxels.Y, voxels.Z = np.ogrid[tuple(slice(l + 0.5, l + s + 0.5) for l, s in zip(voxels.LOW, voxels.SIZE))]
from voxels import *

IRON = [ink(c) for c in ("#46484c", "#505256", "#5c5e62")]
FACE, WORN, DARK, RUST, RUST_DARK = ink("#74767a"), ink("#8b8d90"), ink("#34363a"), ink("#6e4630"), ink("#58402f")
WOOD = [ink(c) for c in ("#62462a", "#6c4e30", "#755636")]
CLOTH, SEAM, DIRT = ink("#8c826a"), ink("#6f664f"), ink("#5c5443")
BUTT, TOP = -56, 318                                                  # of the haft
HEAD, WIDE, LONG = (236, 300), 24, 48                                 # the block along the haft, and half of what it is across
LEFT = 95                                                             # where the left hand has it
WRAPS = (-46, 26), (72, 118)
dice = np.random.default_rng(7)


def cloudy(cell, seed):
    """Patches of a few voxels, from 0 to 1."""
    size = [n // cell + 2 for n in SIZE]
    patches = np.random.default_rng(seed).random(size)
    for axis in range(3):
        patches = patches.repeat(cell, axis)
    return patches[tuple(slice(0, n) for n in SIZE)]


def haft():
    s = Solid()
    # Oval, as an axe's is, so that a hand feels which way the head looks. Thicker at its end.
    flare = np.clip((BUTT + 14 - Y) / 14, 0, 1) * 1.6
    round_, grain = (X / (6.2 + flare)) ** 2 + (Z / (7.4 + flare)) ** 2, cloudy(1, 3)
    s.put((round_ < 1) & (Y > BUTT) & (Y < TOP), WOOD[1])
    lines = np.random.default_rng(5).random((SIZE[0], SIZE[1] // 24 + 1, SIZE[2])).repeat(24, 1)[:, :SIZE[1]]
    s.paint(lines < 0.24, WOOD[0]).paint(lines > 0.8, WOOD[2])
    for low, high in WRAPS:
        around_ = (X / 7.4) ** 2 + (Z / 8.6) ** 2 < 1
        s.put(around_ & (Y > low) & (Y < high), CLOTH)
        slant = (Y - low + (Z + X) * 0.5) % 9
        s.paint((Y > low) & (Y < high) & (slant < 1.4), SEAM).paint((Y > low) & (Y < high) & (grain < 0.12), DIRT)
    for at in (HEAD[0] - 12, HEAD[1]):                                # rings of iron, below and above
        s.put(((X / 10) ** 2 + (Z / 11) ** 2 < 1) & (Y > at) & (Y < at + 12), DARK)
        s.paint((Y > at + 1) & (Y < at + 2) | (Y > at + 10) & (Y < at + 11), IRON[2])
    s.paint((Y > TOP - 1) & (abs(X) < 1.2), DARK)                     # the wedge
    return s


def head():
    s, middle = Solid(), (HEAD[0] + HEAD[1]) / 2
    long, high = abs(Y - middle), abs(Z)
    half = (HEAD[1] - HEAD[0]) / 2
    edge = np.clip(high - (LONG - 7), 0, 7) * 0.8                     # its two faces are smaller than its middle
    s.put((abs(X) < WIDE - edge) & (long < half - edge) & (high < LONG) & (abs(X) + long < WIDE + half - 6 - edge), IRON[1])
    s.paint((cloudy(5, 11) < 0.3), IRON[0]).paint((cloudy(4, 12) > 0.78), IRON[2])
    for at in (30, 36):                                               # turned lines before each face
        s.paint(abs(high - at) < 1, DARK)
    s.paint((cloudy(6, 13) < 0.14) & (high < 30), RUST).paint((cloudy(3, 14) < 0.12) & (high < 34), RUST_DARK)
    s.paint(high > LONG - 1, FACE).paint((high > LONG - 1) & (cloudy(3, 15) < 0.25), IRON[2])
    s.wear([*IRON, FACE], WORN, 0.3, 9)
    s.put((round(6.2) > abs(X)) & (abs(Z) < 7.4) & (Y > HEAD[0]) & (Y < HEAD[1]), 0)  # the haft goes through
    return s


if __name__ == "__main__":
    middle = (HEAD[0] + HEAD[1]) / 2
    points = {"grip": (0, 0, 0), "support": (0, LEFT, 0), "butt": (0, BUTT, 0), "muzzle": (0, TOP, 0), "face": (0, middle, -LONG)}
    pieces = {"haft": (haft(), (0, 0, 0), points), "head": (head(), (0, middle, 0), None)}
    # The haft is longer than one model may be.
    low = Solid(); low.v = np.where(Y < 128, pieces["haft"][0].v, 0).astype(np.uint8)
    high = Solid(); high.v = np.where(Y >= 128, pieces["haft"][0].v, 0).astype(np.uint8)
    pieces = {"haft": (low, (0, 0, 0), {k: v for k, v in points.items() if k in ("grip", "support", "butt")}),
              "neck": (high, (0, 128, 0), {"muzzle": points["muzzle"]}), "head": (pieces["head"][0], (0, middle, 0), {"face": points["face"]})}
    write_rig(Path(sys.argv[1]) / "weapons/breakers_hammer", "breakers_hammer", "Breaker's hammer", pieces, {"neck": "haft", "head": "neck"})
