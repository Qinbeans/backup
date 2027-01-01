"""What both rifles are made of. The upper half is the same: a tall tube with flat sides, in one piece with the
handguard, with a rail along all of its top. What goes on the AR-15s too is in the coordinates of those, so the
lower half has the same heights as theirs."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).parent.parent / "ar15"))
from voxels import *
from slots import slots

# The top of the rail is higher than on the others, for the piston under it. One looks as high over it as there.
TOP, SEEN = 96, 110
REAR = -14                                                                           # where the upper ends
HANDLE_Y = 96                                                                        # and where its handle is

BROWN, BROWN_EDGE, BROWN_DARK = ink("#5c5040"), ink("#8a7a60"), ink("#40372b")
WOLF, WOLF_EDGE, WOLF_DARK = ink("#4a4f57"), ink("#737981"), ink("#33373d")
BLACK, BLACK_EDGE, BLACK_DARK = ink("#232528"), ink("#3f4247"), ink("#17181a")
POLY, POLY_DARK, POLY_LIGHT = ink("#26282b"), ink("#1b1c1e"), ink("#35383c")
RUBBER, RUBBER_EDGE = ink("#1c1d1e"), ink("#2e3032")


def rail(s, y, color, dark):
    slots = box(4, y, (TOP - 2, TOP)) & every(4, 2, y[0] + 1)
    s.put(box(3, y, (TOP - 4, TOP - 2)), color).put(box(4, y, (TOP - 2, TOP)), color)
    return s.put(slots & (Z > TOP - 1), 0).paint(slots, dark)


def upper(s, end, sides, below, main, edge, dark):
    """Where the slots of its handguard begin at the sides and below, and how many there are in a row."""
    flat = box(7, (REAR, end), (74, 92)) & (abs(X) + (Z - 80) < 17.6)
    s.put(flat, main).put(box(7, (79, end), (72, 74)) & (abs(X) < 6), main)
    rail(s, (REAR, end), main, GROOVE)
    s.paint((abs(X) > 6) & box(7, (REAR, 79), (75, 76)), dark)
    # The slots of the handle. It can be on either side.
    s.paint((abs(X) > 5) & box(7.1, (60, 101), (87, 89)), GROOVE)
    # The port on the right, its lid, and what throws the brass clear.
    s.put(block((4, 9), (42, 67), (77, 86)), 0).paint(block((3, 4), (41, 68), (76, 87)), GROOVE)
    s.put(block((6, 8.6), (42, 67), (74, 77)), BLACK).paint(block((7, 8.6), (52, 57), (74, 76)), BLACK_EDGE)
    s.put(block((6, 10), (33, 41), (76, 86)) & (X < 6 + (Y - 32) * 0.5), main).paint(block((7, 10), (39, 41), (76, 86)), edge)
    # The handguard: hollow, with slots at its sides and below, and cuts over the piston.
    s.put(tube(5.6, (79, end + 1)), 0).put(box(3.6, (79, end + 1), (80, 91)), 0).paint(tube(6.4, (81, end - 1)), GROOVE)
    s.put(slots("em_lock", *sides, Z - 79) & (abs(X) > 5), 0).put(slots("em_lock", *below, X) & (Z < 75), 0)
    lean = (Y - 106 - (Z - 87)) % 12 < 6
    s.put((abs(X) > 4) & (Y > 107) & (Y < end - 5) & (Z > 84.9) & (Z < 90) & lean, 0)
    s.paint(tube(6.4, (104, end - 1)), GROOVE)
    s.paint(box(9, (end - 1, end), (60, 94)), edge)
    for y in (84, 92):
        s.paint(cross(1.4, (-9, 9), y, 78) & (abs(X) > 6), STEEL_EDGE)               # what holds the barrel
    return s


def pin(s, y, z, main, w=6):
    s.put(cross(2.4, (-w, w), y, z), main).paint(cross(1.5, (-w, w), y, z) & (abs(X) > w - 1), STEEL_EDGE)


def points(end, grip, trigger, sight, side_y, under_y, **others):
    return dict(
        grip=grip, trigger=trigger, sight=(0, sight, TOP), aim=(0, sight, SEEN), magazine=(0, 62, 50), barrel=(0, 79, BORE),
        bolt=(4, 54, 81), charging_handle=(-7, HANDLE_Y, 88), port=(9, 54, 81), left=(-7, side_y, 79), right=(7, side_y, 79),
        under=(0, under_y, 72), support=(0, under_y, 72), front_on_handguard=(0, end - 8, TOP),
        canted=(0, sight - 32, TOP), magnifier=(0, sight - 28, TOP), canted_front=(0, end - 21, TOP), **others)
