"""Round metal grips below a barrel that lean over to the left, where the hand comes from. Usage: make.py PACK

They have a clamp on the rail, a neck, eight sides that are rough between smooth rings, and a cap to screw off.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ar15"))
import voxels

# Wider than an AR is: these stand out to the side.
voxels.LOW, voxels.SIZE = voxels.LOW - [16, 0, 0], voxels.SIZE + [32, 0, 0]
voxels.X = voxels.np.arange(voxels.SIZE[0]).reshape(-1, 1, 1) + voxels.LOW[0] + 0.5
from voxels import *

BLACK, BLACK_EDGE, BLACK_DARK = ink("#2a2b2d"), ink("#3f4144"), ink("#1b1c1d")
CLAY, CLAY_EDGE, CLAY_DARK = ink("#6a5a4a"), ink("#84725e"), ink("#4b3f34")

# Where the rail below a barrel ends, and how far they lean.
UNDER, LEANS = 68, np.radians(45)
TOP = UNDER - 3
SIN, COS = np.sin(LEANS), np.cos(LEANS)
# Down along the grip from its top, and across it.
DOWN = -X * SIN - (Z - TOP) * COS
OVER = X * COS - (Z - TOP) * SIN


def body(radius, down):
    """With eight sides."""
    across, along = abs(OVER), abs(Y)
    sides = (across < radius) & (along < radius) & (across + along < radius * 1.42)
    return sides & (DOWN > down[0]) & (DOWN < down[1])


def grip(long, colors, seed):
    """So long from its neck to its cap."""
    plain, edge, dark = colors
    neck, end = 5, 5 + long
    s = Solid()
    s.put(box(5, (-12, 12), (UNDER - 3, UNDER + 2)), plain).put(box(4, (-12, 12), (UNDER, UNDER + 2)), 0)
    s.put(block((-7, -4), (-9, -3), (UNDER - 3, UNDER + 1)), STEEL)
    s.put(body(8, (-1, neck)) & (Z < UNDER), plain)
    s.put(body(7.4, (neck, end)), plain)
    s.paint(body(10, (neck + 1, end - 1)) & ((Y + DOWN) % 2 < 1), dark)
    for ring in (neck + 2, neck + 5, end - 6, end - 3):
        s.paint(body(10, (ring, ring + 1.4)), edge)
    s.put(body(6.4, (end, end + 1)), GROOVE)
    s.put((OVER ** 2 + Y ** 2 < 7.4 ** 2) & (DOWN > end + 1) & (DOWN < end + 4), dark)
    s.wear([plain], edge, 0.2, seed)
    middle = neck + long / 2
    return s, dict(under=(0, 0, UNDER), fore=(-middle * SIN, 0, TOP - middle * COS))


def main(pack):
    items = Path(pack) / "items"
    write_part(items / "leaning_tower", "leaning_tower", *grip(30, (BLACK, BLACK_EDGE, BLACK_DARK), 94))
    write_part(items / "crooked_stub", "crooked_stub", *grip(17, (CLAY, CLAY_EDGE, CLAY_DARK), 95))


if __name__ == "__main__":
    main(sys.argv[1])
