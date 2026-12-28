"""What the Mk7 and the HUNTX are made of. Both are in the coordinates of the AR-15s, so that grips, triggers and sights
of those are where they belong. The rail is as high as that of the HYNA and the Canis."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).parent.parent / "ar15"))
from voxels import *

TOP, SEEN = 96, 110
START = (0, 86, BORE)                                                                # where a barrel begins
GRIP, TRIGGER = (0, 9, 41), (0, 35, 59)

COYOTE, COYOTE_EDGE, COYOTE_DARK = ink("#77634a"), ink("#a08a6b"), ink("#57472f")
OLIVE, OLIVE_EDGE, OLIVE_DARK = ink("#53583f"), ink("#7d8462"), ink("#3a3e2c")
BLACK, BLACK_EDGE, BLACK_DARK = ink("#232528"), ink("#3f4247"), ink("#17181a")
POLY, POLY_DARK, POLY_LIGHT = ink("#26282b"), ink("#1b1c1e"), ink("#35383c")
RUBBER, RUBBER_EDGE = ink("#1c1d1e"), ink("#2e3032")
SPICY = ink("#a83020")                                                               # a ring in this says 6.8, and copper 7.62
NICKEL, NICKEL_DARK = ink("#8d9094"), ink("#6a6d71")


def rail(s, y, color, dark):
    slots = box(4, y, (TOP - 2, TOP)) & every(4, 2, y[0] + 1)
    s.put(box(3, y, (TOP - 4, TOP - 2)), color).put(box(4, y, (TOP - 2, TOP)), color)
    return s.put(slots & (Z > TOP - 1), 0).paint(slots, dark)


def pin(s, y, z, main, w=6, r=2.4):
    s.put(cross(r, (-w, w), y, z), main).paint(cross(r - 1, (-w, w), y, z) & (abs(X) > w - 1), STEEL_EDGE)


def ball(r, x, y, z):
    return (X - x) ** 2 + (Y - y) ** 2 + (Z - z) ** 2 < r * r


def clamp(s, color, dark, hinge=-5):
    """What holds a stock to the short upright rail at the back of a gun, and the hinge on its left."""
    s.put(box(5.6, (-26, -18), (70, 91)), color).put(box(4, (-21, -17), (60, 95)), 0)
    for z in (75, 86):
        s.put(cross(1.7, (5, 7), -21, z), dark)
    return s.put(((X - hinge) ** 2 + (Y + 27) ** 2 < 9) & (Z > 69) & (Z < 92), dark)


def butt(s, y, z, w=5):
    s.put(box(w, (y - 4, y), z), RUBBER)
    return s.paint(box(w, (y - 4, y - 3), z) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)
