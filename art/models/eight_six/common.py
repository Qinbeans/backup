"""What the Jukebox and the XRC are made of. They take the magazines of the Mk7, so both are in its coordinates and
use what it is drawn with."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).parent.parent / "long_rifles"))
from shared import *

SILVER, SILVER_EDGE, SILVER_DARK = ink("#75787b"), ink("#9b9ea0"), ink("#575a5d")
STAINLESS, STAINLESS_EDGE, STAINLESS_DARK = ink("#9a9893"), ink("#c2c0ba"), ink("#73716d")
GREEN, GREEN_EDGE, GREEN_DARK = ink("#46543c"), ink("#6e7f5e"), ink("#333e2c")
VIOLET = ink("#6a4c9a")                                                              # a ring in this says 8.6, and copper 7.62
MAGAZINE, ROUND, BOLT = (0, 64, 50), (0, 50, 71), (4, 56, 81)


def port(s, main, edge):
    """On the right, with its lid, and what throws the brass clear."""
    s.put(block((4, 9), (42, 71), (77, 87)), 0).paint(block((3, 4), (41, 72), (76, 88)), GROOVE)
    s.put(block((6, 8.6), (42, 71), (74, 77)), BLACK).paint(block((7, 8.6), (53, 59), (74, 76)), BLACK_EDGE)
    return s.put(block((6, 10.6), (38, 42), (76, 87)) & (X < 7 + (Y - 37)), main).paint(block((7, 11), (41, 42), (76, 87)), edge)


def well(s, main, edge, dark):
    """The lower, wide around the magazine, and the guard of the trigger."""
    s.put(side(5, (-4, 74), (50, 74), (50, 59), (6, 59), (-2, 66)), main)
    s.put(side(6.8, (45, 74), (84, 74), (84, 47), (45, 47)), main).put(box(5.2, (48, 80), (40, 73)), 0).put(box(5.2, (48, 80), (70, 73)), dark)
    s.paint(box(8, (44, 85), (47, 48)), edge)
    for y, z in (((21, 48), (47, 49)), ((21, 23), (47, 60)), ((45, 47), (47, 60))):
        s.put(box(2.4, y, z), main)
    for y in (28, 37):
        s.paint(cross(1.1, (-6, 6), y, 66) & (abs(X) > 4), STEEL_EDGE)
    for way in (-1, 1):                                                             # the magazine's button
        s.put(cross(2.8, beside(way, 6, 8), 47.5, 57), BLACK).put(cross(1.8, beside(way, 6, 8.8), 47.5, 57), STEEL_EDGE)
    return s


def bolt(main, edge, dark):
    s = Solid().put(block((4, 6), (42, 71), (77, 87)), main)
    s.paint(block((5, 6), (42, 71), (86, 87)) | block((5, 6), (42, 71), (77, 78)), edge).paint(block((4, 6), (62, 63), (77, 87)), dark)
    return s.paint(block((5, 6), (64, 70), (80, 84)), dark)


def selector(y, z, w):
    """Drawn on safe, where it points ahead. On both sides."""
    s = Solid()
    for way in (-1, 1):
        s.put(cross(2.4, beside(way, w - 1, w + 1.4), y, z), BLACK_EDGE).put(block(beside(way, w, w + 1.8), (y, y + (10 if way < 0 else 7)), (z - 1, z + 2)), BLACK_EDGE)
        s.paint(block(beside(way, w + 1, w + 2), (y + 5, y + 10), (z - 1, z + 2)) & every(2, 1), STEEL_EDGE)
    return s


def cartridge():
    """The bullet is wider and longer than that of 7.62, in a shorter case."""
    s = Solid().put(tube(2.4, (50, 63), 71), BRASS).put(tube(1.9, (62, 67), 71), BRASS).put(tube(1.6, (67, 72), 71), COPPER)
    return s.put(tube(1, (72, 75), 71), COPPER)
