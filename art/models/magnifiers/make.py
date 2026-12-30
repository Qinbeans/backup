"""Magnifiers that stand on a rail behind a sight and swing to the left. Usage: make.py PACK

Drawn as they stand behind the sight. The middle of the foot is at 0, the sight is ahead of it, and what one looks
through is as high above the rail as the window of a holo.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ar15"))
import voxels

# They reach higher than an AR does.
voxels.SIZE = voxels.SIZE + [0, 0, 16]
voxels.Z = voxels.np.arange(voxels.SIZE[2]).reshape(1, 1, -1) + voxels.LOW[2] + 0.5
from voxels import *

BLACK, BLACK_EDGE, BLACK_DARK = ink("#2a2b2d"), ink("#3f4144"), ink("#1b1c1d")
RUBBER, RUBBER_EDGE, RUBBER_DARK = ink("#303234"), ink("#46494c"), ink("#222426")
PURPLE, GREENISH, WHITE = ink("#5a3f7c"), ink("#4c6a5e"), ink("#b9bab4")
# Where one looks along, half of the foot, and what it swings around.
AXIS = RAIL + 20
FOOT = 8
HINGE = (-9.5, 0, RAIL + 5)
UP = Z - AXIS
AWAY = np.sqrt(X ** 2 + UP ** 2)
ANGLE = np.degrees(np.arctan2(UP, X + 0.0)) % 360


def pipe(r, y):
    return tube(r, y, AXIS)


def ribs(count, share):
    return (ANGLE / 360 * count) % 1 < share


def lens(s, y, r, glass, way):
    """Glass that is set back in an end. `way` is where it looks: 1 ahead, -1 back."""
    s.put(pipe(r, (y - 3, y + 3)), 0)
    return s.put(pipe(r + 0.5, (y - 3 * way, y - 2 * way) if way > 0 else (y + 2, y + 3)), glass)


def foot(color):
    s = Solid()
    along = (-FOOT, FOOT)
    s.put(box(7, along, (RAIL - 3, RAIL + 3)), color).put(box(4, along, (RAIL - 3, RAIL)), 0).put(box(5, along, (RAIL - 3, RAIL - 1)), 0)
    return s.paint(box(4, along, (RAIL + 2, RAIL + 3)) & every(4, 1), BLACK_DARK)


def eyeotek_g30():
    """A long rubber body, a slim bare tube ahead of it, a dial on top, and a lever that lets go of the rail."""
    base = foot(BLACK)
    base.put(block((-12, -7), (-FOOT, FOOT), (RAIL - 1, RAIL + 7)), BLACK)
    base.put(block((-13, -9), (-5, 5), (RAIL + 1, RAIL + 8)), 0)
    base.put(tube(1.5, (-FOOT, FOOT), HINGE[2], HINGE[0]), STEEL_EDGE)
    lever = [(-18, 6), (-12, 3), (-4, 0), (4, 0), (7, 1), (7, -3), (-5, -3), (-11, 1), (-18, 4)]
    base.put(block((7, 10), (-18, 7), (RAIL - 3, RAIL + 6)) & outline(*[(y, RAIL + z) for y, z in lever]), BLACK)
    base.put(block((9.9, 11), (3, 5), (RAIL - 2, RAIL)), STEEL_EDGE)
    base.wear([BLACK], BLACK_EDGE, 0.3, 101)

    s = Solid()
    s.put(box(6, (-7, 7), (RAIL + 4, AXIS - 6)), BLACK)
    s.put(block((-11, -5), (-4.5, 4.5), (RAIL + 3, RAIL + 8)), BLACK)
    s.put(pipe(8.3, (-10, 8)), BLACK).paint(pipe(9, (7, 8)), BLACK_EDGE)
    # Eight flats, the rubber thinner where it begins.
    flat = np.maximum(np.maximum(abs(X), abs(UP)), (abs(X) + abs(UP)) / 2 ** 0.5)
    s.put((flat < 9.6) & (Y > -9) & (Y < -5), RUBBER).put((flat < 10.6) & (Y > -31) & (Y < -8), RUBBER)
    s.put((flat < 9.8) & (Y > -33) & (Y < -30), RUBBER)
    # What the hand holds on to: long raised pads with a groove around each.
    pads = (flat > 9.6) & (Y > -29) & (Y < -11)
    s.paint(pads & (ribs(16, 0.22) | (Y < -28) | (Y > -12)), RUBBER_DARK)
    s.put(pipe(9.2, (-38, -32)), BLACK).put(pipe(10, (-38, -32)) & (AWAY > 8.4) & ribs(18, 0.35), 0)
    s.paint(pipe(12, (-33, -32)), BLACK_DARK)
    lens(s, 8, 6.6, PURPLE, 1)
    lens(s, -38, 6.2, GREENISH, -1)
    dial = lambda r, z: (X ** 2 + (Y + 9) ** 2 < r * r) & (UP > z[0]) & (UP < z[1])
    s.put(dial(5.2, (8, 12)), BLACK).put(dial(4.6, (12, 14)), BLACK)
    s.paint(dial(6, (11, 12)), BLACK_DARK).paint(dial(6, (10, 12)) & (dial(4.4, (10, 12)) == 0) & ((X + Y) % 3 < 1), GROOVE)
    s.put(box(0.9, (-13, -5), (AXIS + 13, AXIS + 14)), GROOVE)
    s.paint((UP > 13) & (abs(X) > 2) & (abs(X) < 3) & (abs(Y + 9) < 2), WHITE)
    s.wear([BLACK], BLACK_EDGE, 0.2, 102).wear([RUBBER], RUBBER_EDGE, 0.15, 103)
    return base, s, -38


def apollo_micro_d3x():
    """Short and thick, with a ribbed ring at both ends and round caps, on a hinge as thick as a thumb."""
    base = foot(BLACK)
    base.put(block((-10, -6), (-FOOT, FOOT), (RAIL - 3, RAIL + 4)), BLACK)
    base.put(tube(3.6, (-FOOT, FOOT), HINGE[2], HINGE[0]), BLACK)
    base.paint(tube(2.6, (FOOT - 1, FOOT), HINGE[2], HINGE[0]), GREY).paint(tube(1, (FOOT - 1, FOOT), HINGE[2], HINGE[0]), GROOVE)
    base.put(tube(5, (-4.5, 4.5), HINGE[2], HINGE[0]), 0)
    base.put(cross(2.2, (-11, -9), 0, RAIL - 1), STEEL_EDGE).paint(cross(1, (-11, -9), 0, RAIL - 1), GROOVE)
    base.put(block((6, 8), (-3, 3), (RAIL - 3, RAIL + 1)), BLACK)
    base.wear([BLACK], BLACK_EDGE, 0.3, 104)

    s = Solid()
    s.put(box(4.5, (-6, 5), (RAIL + 4, AXIS - 6)), BLACK)
    s.put(tube(3.6, (-4, 4), HINGE[2], HINGE[0]), BLACK).put(block((-10, -4), (-4, 4), (RAIL + 4, RAIL + 9)), BLACK)
    s.paint(tube(4, (-3, 3), HINGE[2], HINGE[0]) & (X < -11), BLACK_DARK)
    s.put(pipe(8.8, (-16, 4)), BLACK)
    panels = (AWAY > 7.8) & (Y > -13) & (Y < 0)
    s.paint(panels & (((ANGLE % 60) < 6) | (((Y < -12) | (Y > -1)) & ((ANGLE % 60) < 40))), BLACK_DARK)
    for ring in ((-20, -15), (3, 8)):
        s.put(pipe(9.9, ring), BLACK).put(pipe(11, ring) & (AWAY > 8.9) & ribs(20, 0.4), 0)
        s.paint(pipe(11, ring) & (AWAY > 8) & (AWAY < 9.4) & ribs(20, 0.4), BLACK_DARK)
    lens(s, 8, 6.8, GREENISH, 1)
    lens(s, -20, 6.4, GREENISH, -1)
    s.paint(pipe(9, (6, 8)) & (AWAY > 6.6) & (AWAY < 7.8) & ribs(6, 0.12), GREY)
    # One cap on top and one to the left.
    for over, out in ((X, UP), (UP, -X)):
        cap = lambda r, z: (over ** 2 + (Y + 6) ** 2 < r * r) & (out > z[0]) & (out < z[1])
        s.put(cap(4.6, (7, 10)), BLACK).put(cap(3.8, (10, 11)), BLACK_EDGE).paint(cap(3.8, (10, 11)) & (cap(2.8, (10, 11)) == 0), BLACK_DARK)
        s.paint(cap(2, (10, 11)) & (abs(over) < 0.9), GROOVE)
    s.wear([BLACK], BLACK_EDGE, 0.2, 105)
    return base, s, -20


def main(pack):
    for make, title in ((eyeotek_g30, "Eyeotek G30"), (apollo_micro_d3x, "Apollo Micro-D3X")):
        base, glass, end = make()
        pieces = {"mount": (base, (0, 0, RAIL), dict(magnifier=(0, 0, RAIL), hinge=HINGE)),
                  "hinge": (glass, HINGE, dict(aim_magnifier=(0, end, AXIS)))}
        write_rig(Path(pack) / "items" / make.__name__, make.__name__, title, pieces, {"hinge": "mount"})


if __name__ == "__main__":
    main(sys.argv[1])
