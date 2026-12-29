"""Sights that sit at an angle beside the first one, and grips that lean. Usage: make.py PACK

The sights are drawn upright around their own middle, and put on a rail rolled over by 45 degrees to the
right, as far out as the first sight of an AR is above its barrel. Rolled back by as much, they are where
that one was. The game cuts the glass out.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ar15"))
import voxels

# Wider than an AR is: these stand out to the side.
voxels.LOW, voxels.SIZE = voxels.LOW - [8, 0, 0], voxels.SIZE + [16, 0, 0]
voxels.X = voxels.np.arange(voxels.SIZE[0]).reshape(-1, 1, 1) + voxels.LOW[0] + 0.5
from voxels import *

BLACK, BLACK_EDGE, BLACK_DARK = ink("#2a2b2d"), ink("#3f4144"), ink("#1b1c1d")
GLASS, RED, WHITE = ink("#c8863a"), ink("#a8322a"), ink("#c9c9c0")
RUBBER, RUBBER_EDGE, RUBBER_DARK = ink("#33352f"), ink("#4b4e45"), ink("#23241f")
CLAY, CLAY_EDGE, CLAY_DARK = ink("#6a5a4a"), ink("#84725e"), ink("#4b3f34")

# From the middle of the barrel to where one looks along, over to the side.
OUT = (LINE - BORE) / 2 ** 0.5
AIM = (OUT, BORE + OUT)
# To the right of that line and up from it, as seen with the gun rolled over.
U = ((X - AIM[0]) - (Z - AIM[1])) / 2 ** 0.5
V = ((X - AIM[0]) + (Z - AIM[1])) / 2 ** 0.5


def rolled(u, y, v):
    return (U > u[0]) & (U < u[1]) & (Y > y[0]) & (Y < y[1]) & (V > v[0]) & (V < v[1])


def clamp(s, y, half):
    """Around the rail, with an arm out to the right."""
    along = (y - half, y + half)
    s.put(box(6, along, (RAIL - 2, RAIL + 3)), BLACK).put(box(4, along, (RAIL - 3, RAIL)), 0)
    s.put(block((4, 14), along, (RAIL, RAIL + 3)), BLACK)
    s.put(cross(1.7, (-8, -5), y, RAIL + 0.5), STEEL_EDGE)
    return s.paint(block((-7, 6), along, (RAIL + 2, RAIL + 3)) & every(4, 1), BLACK_DARK)


def side_eye():
    s = clamp(Solid(), 0, 6)
    s.put(rolled((-6, 6), (-9, 9), (-9.5, -5.2)), BLACK)                              # what is in it, and below the window
    s.put(rolled((-7.2, 7.2), (3, 9), (-6, 7.2)) & (abs(U) + V < 12.6), BLACK)          # the hood
    s.put(rolled((-4.9, 4.9), (2, 10), (-5, 5)) & (abs(U) + V < 8.6), 0)
    s.put(rolled((-4.9, 4.9), (6, 7), (-5, 5)) & (abs(U) + V < 8.6), GLASS)
    s.put(rolled((6, 7.4), (-4, 0), (-8.6, -6)), GROOVE).paint(rolled((-2, 2), (-8, -5), (-6.5, -5)), RED).paint((Y > 3) & (Y < 4) & (V > 5), BLACK_EDGE)
    s.wear([BLACK], BLACK_EDGE, 0.25, 91)
    return s, dict(canted=(0, 0, RAIL), aim_canted=(AIM[0], 6, AIM[1]))


# How far the front one is from the rear one in a hand. On a gun it is where that has its place for it.
NEAR = 14


def plan_b_irons():
    rear, front = clamp(Solid(), 0, 4), clamp(Solid(), NEAR, 4)
    ring = U ** 2 + V ** 2
    rear.put(rolled((-3, 3), (-3, 3), (-9.5, -4)), BLACK)
    rear.put((ring < 24) & (Y > -1) & (Y < 1), BLACK).put((ring < 8) & (Y > -2) & (Y < 2), 0)
    front.put(rolled((-4.6, 4.6), (NEAR - 2, NEAR + 2), (-9.5, -5)), BLACK)
    front.put(rolled((-4.8, 4.8), (NEAR - 1, NEAR + 1), (-6, 3)) & (abs(U) > 3.1), BLACK)
    front.put(rolled((-0.8, 0.8), (NEAR - 1, NEAR + 1), (-6, 0.3)), BLACK_EDGE).paint(rolled((-0.8, 0.8), (NEAR - 1, NEAR), (-1.4, 0.3)), WHITE)
    for number, s in enumerate((rear, front)):
        s.wear([BLACK], BLACK_EDGE, 0.2, 92 + number)
    return {"rear": (rear, (0, 0, RAIL), dict(canted=(0, 0, RAIL), aim_canted=(AIM[0], 0, AIM[1]))),
            "front": (front, (0, NEAR, RAIL), dict(front=(0, NEAR, RAIL)))}


# Where the rail below a barrel ends.
UNDER = 68


def shoe(s, y, color):
    s.put(box(5, y, (UNDER - 3, UNDER + 2)), color).put(box(4, y, (UNDER, UNDER + 2)), 0)
    for at in (y[0] + 4, y[1] - 4):
        s.put(cross(1.5, (-6, 6), at, UNDER - 0.5), STEEL)


def leaning_tower():
    """Upright, but its foot is ahead of its top, with a stop for the hand in front."""
    s = Solid()
    s.put(side(4.5, (-9, 66), (8, 66), (17, 40), (15, 38), (3, 38), (1, 40)), RUBBER)
    s.put(side(3, (8, 66), (15, 66), (16, 60), (13, 58), (10, 60)), RUBBER)
    s.paint((abs(X) > 3.4) & ((Z - 0.5) % 4 < 1) & (Z > 42) & (Z < 62), RUBBER_DARK)
    s.paint((Z < 40), GREY)
    shoe(s, (-11, 15), RUBBER)
    s.wear([RUBBER], RUBBER_EDGE, 0.25, 94)
    return s, dict(under=(0, 0, UNDER))


def crooked_stub():
    """Short, and leans much further. The hand is half beside it."""
    s = Solid()
    s.put(side(4, (-11, 66), (4, 66), (16, 53), (15, 49), (9, 49)), CLAY)
    s.paint((abs(X) > 3) & ((Y + Z - 0.5) % 4 < 1) & (Z < 63), CLAY_DARK)
    shoe(s, (-13, 11), CLAY)
    s.wear([CLAY], CLAY_EDGE, 0.25, 95)
    return s, dict(under=(0, 0, UNDER))


def main(pack):
    items = Path(pack) / "items"
    for make in (side_eye, leaning_tower, crooked_stub):
        write_part(items / make.__name__, make.__name__, *make())
    write_rig(items / "plan_b_irons", "plan_b_irons", "Plan B irons", plan_b_irons(), {})


if __name__ == "__main__":
    main(sys.argv[1])
