"""Sights that sit at an angle beside the first one. Usage: make.py PACK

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

sys.path.append(str(Path(__file__).resolve().parents[1]))
from joints import turning

BLACK, BLACK_EDGE, BLACK_DARK = ink("#2a2b2d"), ink("#3f4144"), ink("#1b1c1d")
GLASS, RED, WHITE = ink("#c8863a"), ink("#a8322a"), ink("#c9c9c0")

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


# How far below their line of sight the leaves of those turn.
HINGE = -5.5


def down(degrees, steps=9):
    """Around an axis across the sight, which is rolled over: as turns around x, y and z, one after the other."""
    found = []
    for turn in np.radians(np.linspace(0, degrees, steps)):
        x, y, z = axis = np.array([1, 0, -1]) / 2 ** 0.5
        across = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
        m = np.eye(3) + np.sin(turn) * across + (1 - np.cos(turn)) * across @ across
        angles = np.arctan2(m[2, 1], m[2, 2]), np.arcsin(-m[2, 0]), np.arctan2(m[1, 0], m[0, 0])
        found.append([round(float(a), 3) + 0.0 for a in np.degrees(angles)])
    return found


def plan_b_irons():
    rear, front = clamp(Solid(), 0, 4), clamp(Solid(), NEAR, 4)
    ring = U ** 2 + V ** 2
    rear.put(rolled((-3, 3), (-3, 3), (-9.5, -4)), BLACK)
    rear.put((ring < 24) & (Y > -1) & (Y < 1), BLACK).put((ring < 8) & (Y > -2) & (Y < 2), 0)
    # Room for the low notch on the hind leg cover, which ends where this one is held.
    front.put(box(4, (NEAR, NEAR + 3), (RAIL, RAIL + 3)), 0)
    front.put(rolled((-4.6, 4.6), (NEAR - 2, NEAR + 2), (-9.5, -5)), BLACK)
    front.put(rolled((-4.8, 4.8), (NEAR - 1, NEAR + 1), (-6, 3)) & (abs(U) > 3.1), BLACK)
    front.put(rolled((-0.8, 0.8), (NEAR - 1, NEAR + 1), (-6, 0.3)), BLACK_EDGE).paint(rolled((-0.8, 0.8), (NEAR - 1, NEAR), (-1.4, 0.3)), WHITE)
    for number, s in enumerate((rear, front)):
        s.wear([BLACK], BLACK_EDGE, 0.2, 92 + number)
    leaves = [cut_off(s, V > HINGE) for s in (rear, front)]
    low = HINGE / 2 ** 0.5
    return ({"rear": (rear, (0, 0, RAIL), dict(canted=(0, 0, RAIL))), "front": (front, (0, NEAR, RAIL), dict(front=(0, NEAR, RAIL))),
             "rear_leaf": (leaves[0], (AIM[0] + low, 0, AIM[1] + low), dict(aim_canted=(AIM[0], 0, AIM[1]))),
             "front_leaf": (leaves[1], (AIM[0] + low, NEAR, AIM[1] + low), {})},
            {"rear_leaf": "rear", "front_leaf": "front"}, {"flip": turning(1, rear_leaf=down(-90), front_leaf=down(90))})


def main(pack):
    items = Path(pack) / "items"
    for make in (side_eye,):
        write_part(items / make.__name__, make.__name__, *make())
    write_rig(items / "plan_b_irons", "plan_b_irons", "Plan B irons", *plan_b_irons())


if __name__ == "__main__":
    main(sys.argv[1])
