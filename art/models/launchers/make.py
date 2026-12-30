"""The MkGL, the C11 and the MN40GL Mk2, with what is on them. Run from this folder: make.py ../../../packs/core

All are in the coordinates of the AR-15s, whose scripts have to be beside this folder: y towards the muzzle, z up, the barrel
at BORE. Their shapes and proportions are measured on photos of the real ones, and how large and heavy those are is in
docs/research/2026-12-30-explosives.md."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).parent.parent / "ar15"))
import voxels

# These are fatter, longer and higher than any rifle.
voxels.LOW, voxels.SIZE = voxels.np.array([-36, -184, -16]), voxels.np.array([72, 500, 208])
voxels.X, voxels.Y, voxels.Z = voxels.np.ogrid[tuple(slice(l + 0.5, l + s + 0.5) for l, s in zip(voxels.LOW, voxels.SIZE))]
from clips import NO, clip, ease, track
from voxels import *

DARK, EDGE, DEEP, DULL = ink("#26282a"), ink("#5a5c5c"), ink("#17181a"), ink("#46494b")
WORN, BARE = ink("#6e6a62"), ink("#48443e")
TAN, TAN_EDGE, TAN_DARK = ink("#7b624a"), ink("#94785c"), ink("#5d4936")
SAND_LIGHT, SAND_LINE, SAND_SHADE = ink("#9a865d"), ink("#b3a077"), ink("#776746")
ROUND = [ink(c) for c in ("#151617", "#1a1b1d", "#202224", "#26282a", "#2d2f32", "#35383b")]            # a tube, from below to on top
GROOVED = ink("#121212")
RUBBER, RUBBER_EDGE, PAD = ink("#1b1c1d"), ink("#35383b"), ink("#202224")
GOLD, SILVER, WHITE, GLASS = ink("#b98f2e"), ink("#8d9299"), ink("#d2d2c8"), ink("#a8b0a0")
CLEAR = ink("#c8863a")                                                # the game leaves this away
OLIVE = ink("#4b5140")
OLIVE_TAN, OLIVE_LIGHT, OLIVE_SHADE = ink("#6a644f"), ink("#837c65"), ink("#4f4a3a")
PULL = track("trigger", keys=ease((0, NO), (0.02, [-14, 0, 0]), (0.05, [-14, 0, 0]), (0.066, NO)))


def ribs(s, w, y, z, line, step=4):
    """Lines across something that a hand holds."""
    for at in range(int(z[0]), int(z[1]), step):
        s.paint((abs(X) > w) & (abs(Z - at) < 1) & (Y > y[0]) & (Y < y[1]), line)
    return s


def trigger(y, z):
    """Curved, with its lower end ahead."""
    return Solid().put(side(1.6, (y - 3, z + 3), (y + 4, z + 3), (y + 2, z - 3), (y + 2, z - 7), (y + 5, z - 12), (y + 3, z - 13), (y - 1.4, z - 7), (y - 2, z - 3)), SILVER)


def rail(s, y, top, color, w=4):
    slots = box(w, y, (top - 2, top)) & every(4, 2, y[0] + 1)
    s.put(box(w - 1, y, (top - 4, top - 2)), color).put(box(w, y, (top - 2, top)), color)
    return s.put(slots & (Z > top - 1), 0).paint(slots, GROOVE)


def every_up(n, much):
    return (Z - 0.5) % n < much


def round_corner(y, z, r):
    return (Y - y) ** 2 + (Z - z) ** 2 < r * r


# --- MkGL: a fat drum with six chambers behind a thick plate, and all that is held by the right hand behind that.
AXLE, FAR, WIDE = BORE - 19, 17.6, 27.5                               # the middle of the drum, how far out its rounds are, and its edge
BACK, FRONT = 53, 88
TOP = BORE + 25                                                       # where sights stand


def mkgl_body():
    s, out = Solid(), X ** 2 + (Z - AXLE) ** 2
    # The barrel: plain, and wider where it meets the plate.
    s.put(tube(9.4, (124, 223)), DARK).put(tube(11, (98, 126)), DARK)
    s.paint(tube(11.4, (125, 126)), WORN)
    s.put(tube(8.2, (170, 225)), 0).paint(tube(8.4, (168, 171)), GROOVE)
    # The plate in front of the drum, rounded and rubbed bare, and a thinner one behind it with a gate for one round.
    for i, y in enumerate(range(88, 104)):
        r = (33, 33, 33, 33, 33, 33, 33, 33, 33, 32.6, 32.2, 31.6, 30.8, 29.8, 28.4, 26.4)[i]
        s.put((out < r * r) & (Y > y) & (Y < y + 1), DARK)
    s.paint((out > 28.5 ** 2) & (Y > 93) & (Y < 104), BARE).put(tube(4, (102, 109), AXLE), DARK).put(side(2, (105, AXLE - 2), (110, AXLE + 4), (118, AXLE + 5), (121, AXLE), (119, AXLE), (116, AXLE + 2), (110, AXLE)), DARK)
    s.put((out < 29.5 ** 2) & (Y > 47) & (Y < 52), DARK).paint((out > 28 ** 2) & (Y > 46) & (Y < 48), EDGE)
    gate = tube(9, (46, 53), AXLE + FAR * 0.5, -FAR * 0.866)
    s.put(gate, 0)
    # What holds both of those together: a round tube above, with a gap to the drum, and a wire below.
    s.put(tube(4.8, (36, 106), BORE + 18), DARK).put(box(5.6, (92, 107), (BORE + 10, BORE + 24)), DARK).put(block((-6, -3), (95, 100), (BORE + 13, BORE + 21)), DEEP)
    s.put(side(3, (38, BORE + 16), (50, BORE + 16), (52, BORE + 8), (40, BORE + 8)), DARK)
    s.put(side(3, (82, AXLE - 32), (102, AXLE - 28), (100, AXLE - 35), (82, AXLE - 36)), DARK).put(side(1.4, (50, AXLE - 29), (52, AXLE - 28), (54, AXLE - 33), (84, AXLE - 35), (84, AXLE - 33.4), (55, AXLE - 31.4)), DARK)
    # Ribs across the front plate, and a rail for sights on the tube.
    for a in (0.5, np.pi - 0.5, np.pi * 1.5):
        along, across = X * np.cos(a) + (Z - AXLE) * np.sin(a), X * np.sin(a) - (Z - AXLE) * np.cos(a)
        s.put((along > 0) & (along < 26) & (abs(across) < 1.6) & (Y > 100) & (Y < 105), BARE)
    rail(s, (38, 90), TOP, DARK)
    # The plate that slants down to the grip, the trigger's guard, and the grip far behind the drum.
    s.put(side(4.6, (49, BORE + 11), (42, BORE + 9), (1, BORE - 10), (0, BORE - 14), (23, BORE - 17), (49, BORE - 17)), DARK)
    s.paint((abs(X) > 3.6) & outline((48, BORE + 9), (42, BORE + 7), (6, BORE - 10), (24, BORE - 15), (48, BORE - 15)), STEEL)
    s.put(cross(2.6, (-6.4, 6.4), 21, BORE - 11), DARK).put(block((-7, -5), (14, 22), (BORE - 9, BORE - 7)), WORN)
    s.put(side(1.8, (48, BORE - 31), (48, BORE - 32.6), (34, BORE - 36), (26, BORE - 34), (22, BORE - 28), (24, BORE - 28), (27, BORE - 32.6), (34, BORE - 34)), DARK)
    s.put(side(5.4, (24, BORE - 15), (22, BORE - 26), (14, BORE - 34), (10, BORE - 58), (-8, BORE - 52), (-1, BORE - 32), (5, BORE - 20), (0, BORE - 11)), RUBBER)
    s.paint((abs(X) > 4.4) & outline((14, BORE - 32), (9, BORE - 54), (-4, BORE - 50), (3, BORE - 30)), RUBBER_EDGE)
    return s.wear([DARK], EDGE, 0.05, 201)


STOCK, GUARD = (0, 28, BORE + 18), (0, 126, BORE)                     # where a stock and a handguard go on


def mkgl_wire_stock():
    """A thin arm with a bend, from the end of the tube up to a pad."""
    z = BORE
    s = Solid().put(side(6, (36, z + 27), (26, z + 27), (8, z + 13), (6, z + 5), (24, z + 5), (38, z + 17)), DARK)
    s.put(side(2.6, (28, z + 14), (8, z + 14), (2, z + 14.5), (-72, z + 34), (-72, z + 25), (4, z + 5), (26, z + 5)), DARK)
    s.paint((abs(X) > 1.8) & outline((-4, z + 12), (-66, z + 29), (-66, z + 26), (-4, z + 9)), DEEP).put(cross(2.4, (-7, 7), 30, z + 22), WORN).put(cross(2.4, (-7, 7), 25, z + 14), WORN)
    # The pad, higher than the rest and hollow in its middle.
    s.put(side(5, (-83, z + 52), (-94, z + 53), (-98, z + 36), (-96, z + 22), (-103, z + 1), (-94, z), (-86, z + 18), (-72, z + 24), (-72, z + 35), (-82, z + 38)), RUBBER)
    s.put((abs(X) > 2) & outline((-84, z + 47), (-87, z + 47), (-90, z + 37), (-78, z + 34)), 0).put((abs(X) > 2) & outline((-88, z + 20), (-80, z + 24), (-93, z + 20), (-96, z + 6)), 0)
    return s.paint((Y < -92) & ((Z - 0.5) % 5 < 2), RUBBER_EDGE).wear([DARK], EDGE, 0.06, 204), dict(adapter=STOCK)


def mkgl_buffer_tube():
    """The same hinge with a tube straight back, as rifles have one. Their stocks slide on it."""
    z, end = BORE + 16, 14
    s = Solid().put(side(6, (36, z + 11), (26, z + 11), (18, z + 6), (end, z + 6), (end, z - 6), (28, z - 7), (38, z + 1)), DARK).put(cross(2.4, (-7, 7), 28, z + 3), WORN)
    s.put(tube(7.4, (end, end + 5), z), DARK).put(tube(5.6, (end - 73, end), z), DARK).put(tube(4.4, (end - 74, end - 73), z), DEEP)
    s.paint(tube(7.8, (end + 1, end + 2), z), EDGE)
    for y in range(end - 66, end - 30, 9):                            # holes that a stock is locked in
        s.paint((abs(X) < 1.4) & (Z < z - 4) & (Y > y) & (Y < y + 3), GROOVE)
    return s.wear([DARK], EDGE, 0.05, 205), dict(adapter=STOCK, stock=(0, end, z))


def mkgl_grip():
    """A band around the plain barrel, with an upright grip below it."""
    s = Solid().put(tube(10.6, (147, 164)) & ~tube(9.4, (140, 170)), DARK).paint(tube(10.9, (147, 148)) | tube(10.9, (163, 164)), WORN)
    s.put(side(4.6, (146, 71), (165, 71), (163, 66), (163, 41), (147, 41), (147, 66)), RUBBER)
    s.put(side(5.4, (146, 42), (164, 42), (163, 28), (148, 28)), RUBBER)
    return ribs(s, 4, (145, 165), (33, 42), RUBBER_EDGE, 3), dict(handguard=GUARD, support=(0, 155, 50))


def mkgl_rails():
    """A shell around the barrel, full of slots, with a rail on each side. The barrel stands out ahead of it."""
    start, end, half = 107, 190, 13
    ring = lambda far: (abs(X) < far) & (abs(Z - BORE) < far) & (abs(X) + abs(Z - BORE) < far * 1.45)
    s = Solid().put(ring(half) & ~ring(11.6) & (Y > start) & (Y < end), OLIVE_TAN)
    along = (Y > start + 5) & (Y < end - 4) & ((Y - start - 5) % 6 < 3)
    s.put(along & (abs(X) > 4.6) & (Z > BORE + 7), 0).put(along & (Y > end - 22) & (abs(X) > 4.6) & (Z < BORE - 7), 0)
    s.paint(ring(half + 1) & ((Y < start + 2) | (Y > end - 2)), OLIVE_SHADE)
    for way in (1, -1):                                               # above and below
        flat, teeth = way * (Z - BORE), every(4, 2, start + 1)
        s.put((abs(X) < 3) & (flat > half - 1) & (flat < half + 2) & (Y > start) & (Y < end), DARK).put((abs(X) < 4) & (flat > half + 2) & (flat < half + 4) & (Y > start) & (Y < end), DARK)
        s.put((abs(X) < 4) & (flat > half + 3) & (flat < half + 5) & teeth & (Y > start) & (Y < end), 0)
        flat = way * X
        s.put((abs(Z - BORE) < 3) & (flat > half - 1) & (flat < half + 2) & (Y > start) & (Y < end), DARK).put((abs(Z - BORE) < 4) & (flat > half + 2) & (flat < half + 4) & (Y > start) & (Y < end), DARK)
        s.put((abs(Z - BORE) < 4) & (flat > half + 3) & (flat < half + 5) & teeth & (Y > start) & (Y < end), 0)
        s.paint((abs(X) < 5) & (abs(Z - BORE) > half + 1) & teeth, GROOVE).paint((abs(Z - BORE) < 5) & (abs(X) > half + 1) & teeth, GROOVE)
    low = BORE - half - 4
    return s.wear([OLIVE_TAN], OLIVE_LIGHT, 0.06, 206), dict(handguard=GUARD, support=(0, 152, low), under=(0, 146, low), left=(-half - 4, 160, BORE), right=(half + 4, 160, BORE))


def mkgl_drum():
    out = X ** 2 + (Z - AXLE) ** 2
    s = Solid().put((out < WIDE ** 2) & (Y > BACK) & (Y < FRONT), DARK)
    for i in range(6):
        a = np.pi / 2 + i * np.pi / 3
        x, z, between = FAR * np.cos(a), AXLE + FAR * np.sin(a), a + np.pi / 6
        # A shallow groove between each two chambers.
        groove = AXLE + 31 * np.sin(between), 31 * np.cos(between)
        s.paint(tube(8.4, (BACK + 4, FRONT), *groove), DEEP).put(tube(7, (BACK + 5, FRONT + 1), *groove), 0)
        s.put(tube(8, (BACK - 1, FRONT + 1), z, x), 0).put(tube(7.6, (BACK, BACK + 24), z, x), SILVER).put(tube(3, (BACK - 1, BACK + 1), z, x), GOLD).put(tube(7, (BACK + 24, BACK + 33), z, x), GOLD)
    s.paint((out > 24 ** 2) & (Y > BACK) & (Y < BACK + 1.6), WORN)
    return s.put((out < 4 ** 2) & (Y > BACK - 1) & (Y < FRONT + 1), EDGE).wear([DARK], EDGE, 0.04, 202)


def tilting_sight(foot):
    """A small glass between two plates, which is tilted by a scale of how far it is."""
    middle = foot + 13
    s = Solid().put(box(6, (44, 78), (foot - 3, foot + 7)), DARK).put(box(7.4, (47, 61), (foot + 5, foot + 26)), DARK)
    s.put(tube(7, (40, 70), middle), DARK).put(tube(7.4, (30, 41), middle), DARK).put(tube(7.4, (68, 78), middle), DARK)
    # One looks through it.
    s.put(tube(5.6, (28, 82), middle), 0).put(box(7.8, (51, 58), (foot + 23, foot + 27)), DEEP).put(tube(5.6, (59, 60), middle), CLEAR)
    for i in range(7):
        s.paint((X < -6.6) & round_corner(48 + (i - 3) ** 2 * 0.22, foot + 8 + i * 2.6, 0.9), WHITE)
    s.paint(tube(7.8, (30, 31), middle) | tube(7.8, (77, 78), middle), EDGE).put(cross(2, (-8.4, 8.4), 57, foot + 6), WORN)
    return s.wear([DARK], EDGE, 0.08, 203), dict(sight=(0, 46, foot), aim=(0, 58, middle))


# --- C11: one long tube from its brake to the shoulder, with a small drum below.
HANG, LEFT = BORE - 35, -17                                           # the middle of its drum, and how far beside the tube one looks


def rounded(s, of, high, middle=BORE):
    """Whatever has this colour is lighter on top and darker below, by how high it is, so that a tube looks round from everywhere."""
    level = np.clip(((Z - middle) / high + 1) / 2 * len(ROUND), 0, len(ROUND) - 1).astype(int)
    where = s.v == of
    for i, color in enumerate(ROUND):
        s.v[where & (level == i)] = color
    return s


def eight(wide, high, both, y, z=BORE):
    """A block with eight sides that lies along the gun."""
    return (abs(X) < wide) & (abs(Z - z) < high) & (abs(X) + abs(Z - z) < both) & (Y > y[0]) & (Y < y[1])


def ball(r, x, y, z):
    return (X - x) ** 2 + (Y - y) ** 2 + (Z - z) ** 2 < r * r


def c11_body():
    s = Solid()
    # Flat at its sides, with slanted edges, and wider than the tubes ahead of it and behind it.
    s.put(eight(17, 16.6, 25.5, (-28, 108)), DARK).put(eight(15.6, 15.4, 23.5, (108, 111)), DARK).put(tube(15.4, (106, 146)), DARK).paint(tube(16, (126, 127)), DEEP)
    s.paint((abs(X) > 15) & (Y > 26) & (Y < 27) & (abs(Z - BORE) < 12), DEEP).paint((abs(X) > 8) & (Z > BORE + 13) & (Z < BORE + 14.4) & (Y > 0) & (Y < 104), DEEP)
    # The handle on top: a slanted post in front with a hole in it, and a round bar that ends in the air.
    s.put(side(4.4, (109, BORE + 15), (88, BORE + 15), (89, BORE + 37), (100, BORE + 37)), DARK).put(cross(2.6, (-6, 6), 97, BORE + 25), 0).put(tube(5, (38, 98), BORE + 32), DARK)
    s.paint(tube(5.6, (41, 86), BORE + 32) & every(4, 2), DEEP).put(ball(4.4, -8, 82, BORE + 20), DARK).put(block((-9, -6), (79, 84), (BORE + 13, BORE + 19)), DARK)
    # The folding sight: a leaf with a slot.
    s.put(box(6, (-18, 16), (BORE + 15, BORE + 19)), DARK).put(box(4.4, (8, 10), (BORE + 18, BORE + 41)), DARK).put(box(2, (7, 11), (BORE + 24, BORE + 38)), 0)
    # Rails at both sides, and the slot that cases leave through, on the right.
    for way in (-1, 1):
        across = beside(way, 14, 19.6)
        s.put(block(across, (-26, 50), (BORE - 14, BORE - 2)), DARK).paint(block(across, (-26, 50), (BORE - 13, BORE - 3)) & every(5, 2), GROOVE)
        s.put(block(beside(way, 18.4, 20), (-26, 50), (BORE - 13, BORE - 3)) & every(5, 2), 0)
    s.put(block((11, 20), (54, 102), (BORE - 7, BORE + 9)), 0).put(block((10, 12), (54, 102), (BORE - 7, BORE + 9)), GROOVE)
    # What is below: a frame, the guard with a post in front, and a round grip.
    s.put(side(7, (52, BORE - 14), (50, BORE - 21), (28, BORE - 24), (0, BORE - 24), (-8, BORE - 14)), DARK)
    s.put(side(2, (42, BORE - 21), (40, BORE - 35), (22, BORE - 36), (16, BORE - 30), (18, BORE - 29), (23, BORE - 34), (38, BORE - 33), (39, BORE - 21)), DARK).put(side(3, (46, BORE - 20), (40, BORE - 20), (38, BORE - 35), (41, BORE - 35)), DARK)
    down = np.clip((Z - (BORE - 57)) / 34, 0, 1)
    s.put(((X / 6.2) ** 2 + ((Y - (-7 + 15 * down)) / (9.6 - 1.4 * down)) ** 2 < 1) & (Z > BORE - 57) & (Z < BORE - 21), RUBBER)
    s.paint(((X / 6.4) ** 2 + ((Y - (-7 + 15 * down)) / 10) ** 2 < 1) & (Z > BORE - 52) & (Z < BORE - 30) & every_up(5, 1), RUBBER_EDGE)
    # Above the drum there is room for it and for what it feeds from.
    s.put(tube(19.8, (41, 106), HANG), 0).put(box(9, (44, 102), (HANG + 12, HANG + 24)), 0)
    return rounded(s, DARK, 17).wear(ROUND, DULL, 0.006, 211)


def c11_stock(is_open=False):
    """A triangle with a gap in it: the round tube above, a tall butt of rubber behind, and a slim frame that slants from the foot of that to the
    tube behind the grip. A short leg is folded up in front of the butt."""
    s = Solid().put(tube(14.9, (-148, -24)), DARK).put(tube(15.7, (-123, -68)) | tube(16.2, (-122, -69)), DARK)
    s.paint(tube(16.4, (-124, -123)) | tube(16.4, (-68, -67)), DEEP)
    rounded(s, DARK, 16)
    # The grain of the sleeve: here and there a little darker than the rest of it.
    grain = np.random.default_rng(212).random(SIZE) < 0.22
    for dark, light in zip(ROUND, ROUND[1:]):
        s.v[grain & (s.v == light) & (Y > -122) & (Y < -69)] = dark
    # The strut: thin and flat, straight from the foot of the butt to a small hinge under the front of the tube.
    s.put(side(5, (-142, BORE - 44), (-44, BORE - 18.5), (-41, BORE - 23), (-142, BORE - 50)), ROUND[2]).put(side(6.4, (-52, BORE - 13), (-36, BORE - 13), (-38, BORE - 23), (-46, BORE - 24)), ROUND[2])
    s.put(cross(1.8, (-7.4, 7.4), -43, BORE - 20), DULL)
    # What the rubber is on: a narrow leg down from the tube.
    s.put(side(7.6, (-150, BORE), (-131, BORE), (-131, BORE - 24), (-134, BORE - 51), (-150, BORE - 52)), ROUND[2])
    if is_open:
        s.put(((X ** 2 + (Y + 139) ** 2) < 8) & (Z < BORE - 48) & (Z > -12), ROUND[1]).put(((X ** 2 + (Y + 139) ** 2) < 14) & (Z < -8) & (Z > -13), RUBBER)
    else:
        s.put(((X ** 2 + (Y + 129.6) ** 2) < 7) & (Z < BORE - 14) & (Z > BORE - 42), ROUND[1])
    # The pad: it holds the end of the tube like a cap, gets narrower below, has round edges and is hollowed a little for the shoulder.
    low, high = BORE - 53, BORE + 17
    middle, half = (low + high) / 2, (high - low) / 2
    up = (Z - middle) / half
    back = -156 - 3.4 * up ** 2
    wide = 11 + 5 * np.clip((Z - (BORE - 34)) / 20, 0, 1)
    edge = np.minimum(np.minimum(wide - abs(X), half - abs(Z - middle)), Y - back)
    corner = (np.maximum(7 - (wide - abs(X)), 0) ** 2 + np.maximum(7 - (half - abs(Z - middle)), 0) ** 2) < 49
    round_back = np.maximum(5 - np.minimum(wide - abs(X), half - abs(Z - middle)), 0) ** 2 + np.maximum(5 - (Y - back), 0) ** 2 < 25
    s.put((edge > 0) & corner & round_back & (Y < -143), PAD)
    # Shallow grooves across it.
    across = (abs(X) < wide - 3) & (abs(up) < 0.8) & every_up(6, 1.2)
    return s.put(across & (Y - back < 1), 0).paint(across & (Y - back < 2.4), GROOVED)


def c11_barrel(is_open=False):
    """The bipod is folded, since nobody carries it open."""
    s = Solid().put(tube(8.4, (170, 268)), DARK).put(tube(12, (166, 173)), DARK).put(tube(10.4, (172, 176)), DARK)
    # The block with eight sides that holds the bipod below and the front sight on top.
    s.put(eight(17.6, 18, 26, (145, 167)), DARK).put(block((-5, 5), (150, 164), (BORE + 17, BORE + 20)), DARK).put(block((-5, -3), (155, 160), (BORE + 19, BORE + 26)) | block((3, 5), (155, 160), (BORE + 19, BORE + 26)), DARK)
    s.put(block((-12, 12), (148, 162), (BORE - 22, BORE - 14)), DARK).put(cross(2.6, (-14, 14), 155, BORE - 19), DULL)
    for x in (-9, 9):
        if is_open:
            down = (Z < BORE - 18) & (abs(Y - 155 - (BORE - 18 - Z) * (0.1 + x * 0.018)) < 3)
            s.put(down & (abs(abs(X) - 9 - (BORE - 18 - Z) * 0.1) < 3) & (X * x > 0) & (Z > -14), DARK)
            continue
        s.put(tube(2.8, (150, 206), BORE - 20, x), DARK).put(tube(2, (204, 246), BORE - 20, x), DARK).put(tube(3.4, (194, 206), BORE - 20, x), DEEP).put(tube(4, (242, 248), BORE - 20, x), RUBBER)
    # The brake opens like a bell, has two large windows at each side and is wide open in front.
    for i in range(12):
        s.put(tube(8.4 + 5 * np.sin(i / 11 * np.pi / 2), (260 + i, 262 + i)), DARK)
    s.put(tube(13.4, (272, 295)), DARK).put(tube(12.8, (294, 296)), DARK).put(tube(7, (250, 268)), 0).put(tube(9.8, (268, 297)), 0)
    for y in (274, 284):
        s.put((abs(X) > 5) & (Y > y) & (Y < y + 6) & (abs(Z - BORE) < 9.4), 0)
    s.paint(tube(7.4, (248, 251)), GROOVE).put(tube(7, (250, 252)), GROOVE)
    return rounded(s, DARK, 14).wear(ROUND, DULL, 0.006, 213)


def c11_bolt():
    s = Solid().put(block((11, 14), (54, 102), (BORE - 6.5, BORE + 8.5)), DULL).paint(block((13, 14), (54, 102), (BORE - 1, BORE)), DEEP)
    return s.put(cross(1.8, (13, 24), 58, BORE + 4), EDGE).put(ball(4.4, 25, 58, BORE + 4), DARK)


def c11_drum():
    """A plain cylinder that lies along the tube, with a hub in its front, and three rounds as thick as a wrist. The first shows in a ridge on top."""
    s = Solid()
    for far, y in ((17.6, (41, 106)), (18.6, (41.6, 105)), (19.2, (43, 104))):
        s.put(tube(far, y, HANG), DARK)
    s.put(tube(13, (104, 107), HANG), 0).put(tube(5, (103, 105.6), HANG), DARK).put(tube(1.8, (104, 107), HANG), 0).paint(tube(13.6, (103, 104.1), HANG) & ~tube(12.4, (100, 107), HANG), DEEP)
    s.put(box(8, (46, 100), (HANG + 10, HANG + 23)), DARK).put(box(6.2, (47, 101), (HANG + 9, HANG + 24)), 0)
    return rounded(s, DARK, 20, HANG).wear(ROUND, DULL, 0.004, 214)


def c11_round():
    z = HANG + 12
    s = Solid().put(tube(6, (50, 72), z), GOLD).put(tube(6.4, (50, 52), z), GOLD)
    return s.put(tube(5.8, (72, 86), z), OLIVE).put(tube(4.6, (86, 92), z), OLIVE).put(tube(3, (92, 96), z), OLIVE)


def c11_scope():
    """A large flat box beside the handle and as high as it, with a round knob at its rear end."""
    middle, x = BORE + 40, (LEFT - 11, LEFT + 11)
    shape = outline((-36, BORE + 30), (-28, BORE + 21), (50, BORE + 19), (55, BORE + 23), (55, BORE + 50), (47, BORE + 56), (-10, BORE + 58), (-36, BORE + 52))
    s = Solid().put((X > x[0]) & (X < x[1]) & shape, DARK).put((X > x[0] - 1) & (X < x[1] + 1) & outline((-20, BORE + 27), (46, BORE + 25), (46, BORE + 44), (-20, BORE + 44)), DARK)
    # Its long edges are slanted.
    s.put((abs(X - LEFT) + (Z - BORE - 40) > 25) & (X > x[0] - 2) & (X < x[1] + 2) & (Z > BORE + 45), 0)
    # A foot on the left rail, and a round lens in front, low at one side.
    s.put(block((LEFT - 4, LEFT + 1), (2, 30), (BORE - 13, BORE + 22)), DARK).put(block((LEFT - 3, LEFT + 1), (2, 30), (BORE - 14, BORE - 2)), DARK)
    s.put(tube(8.4, (50, 58), middle, LEFT), DARK).put(tube(7, (54, 59), middle, LEFT), 0).put(tube(7, (53, 54), middle, LEFT), GLASS)
    # Buttons on top.
    for y in (-8, -2, 10, 15, 20, 26):
        s.put((X - LEFT) ** 2 + (Y - y) ** 2 < 4, 0).put(((X - LEFT) ** 2 + (Y - y) ** 2 < 4) & (Z > BORE + 52) & (Z < BORE + 58.5 - (y + 10) * 0.035), DEEP)
    # The knob at its side, and where the eye goes: a short tube with a wide cup of rubber.
    s.put(((Y + 24) ** 2 + (Z - BORE - 45) ** 2 < 100) & (X > x[1] - 2) & (X < x[1] + 5), DARK).paint(((Y + 24) ** 2 + (Z - BORE - 45) ** 2 < 5) & (X > x[1] + 4), DULL)
    s.put(tube(8.4, (-46, -34), middle, LEFT), RUBBER)
    for i in range(6):
        s.put(tube(8.4 + i * 0.3, (-46 - i, -45 - i), middle, LEFT), RUBBER)
    s.put(tube(6.6, (-52, -44), middle, LEFT), 0).put(tube(8, (-52, -50), middle, LEFT), 0).put(tube(6.6, (-45, -44), middle, LEFT), GROOVE)
    return s.wear([DARK], DULL, 0.008, 215), dict(sight=(-20, 10, BORE - 10), aim=(LEFT, -46, middle))


def c11_ranging_scope():
    """A deep housing like that of a camera, higher than the plain one: two windows in front, one of them small and coppery for what it measures
    with, ribs that keep it cool, and a flared cup for the eye."""
    middle, half = BORE + 42, 13
    x = (LEFT - half, LEFT + half)
    shape = outline((-30, BORE + 34), (-24, BORE + 24), (44, BORE + 21), (66, BORE + 28), (70, BORE + 38), (68, BORE + 54), (50, BORE + 66), (-14, BORE + 66), (-30, BORE + 58))
    s = Solid().put((X > x[0]) & (X < x[1]) & shape, DARK)
    # Slanted along its upper and lower edges.
    s.put((abs(X - LEFT) + (Z - middle) > 32) & (X > x[0] - 2) & (X < x[1] + 2) & (Z > middle + 8), 0).put((abs(X - LEFT) - (Z - middle) > 28) & (X > x[0] - 2) & (X < x[1] + 2) & (Z < middle - 6) & (Y < 72) & (Y > -32), 0)
    # A cover of another colour on each side, with a screw in every corner, and ribs over the top.
    panel = outline((-18, BORE + 33), (44, BORE + 31), (56, BORE + 38), (54, BORE + 50), (-18, BORE + 52))
    s.put((X > x[0] - 1) & (X < x[1] + 1) & panel, OLIVE_SHADE)
    for y, z in ((-14, 36), (-14, 48), (44, 35), (48, 47)):
        s.paint(((Y - y) ** 2 + (Z - BORE - z) ** 2 < 2.4) & (abs(X - LEFT) > half), WORN)
    for y in range(14, 48, 6):
        s.put((abs(X - LEFT) < 9) & (Y > y) & (Y < y + 3) & (Z > BORE + 63) & (Z < BORE + 68), DARK).paint((abs(X - LEFT) < 9) & (Y > y) & (Y < y + 3) & (Z > BORE + 67), EDGE)
    # The same foot as the plain one has.
    s.put(block((LEFT - 4, LEFT + 1), (2, 30), (BORE - 13, BORE + 26)), DARK).put(block((LEFT - 3, LEFT + 1), (2, 30), (BORE - 14, BORE - 2)), DARK)
    # The windows, each deep in a frame.
    s.put(tube(9, (60, 76), middle - 1, LEFT + 3), DARK).put(tube(7.4, (68, 77), middle - 1, LEFT + 3), 0).put(tube(7.4, (67, 68), middle - 1, LEFT + 3), GLASS)
    s.put(tube(4.8, (58, 73), middle + 13, LEFT - 6), DARK).put(tube(3.2, (68, 74), middle + 13, LEFT - 6), 0).put(tube(3.2, (67, 68), middle + 13, LEFT - 6), COPPER)
    # The lid of its battery at the side, and two buttons where a thumb gets to.
    s.put(((Y + 10) ** 2 + (Z - BORE - 58) ** 2 < 36) & (X > x[0] - 5) & (X < x[0] + 2), DARK).paint((abs(Z - BORE - 58) < 1) & (abs(Y + 10) < 5) & (X < x[0] - 4), DULL)
    for y in (-6, 2):
        s.put(((X - LEFT) ** 2 + (Y - y) ** 2 < 6) & (Z > BORE + 64) & (Z < BORE + 68), RUBBER)
    # Where the eye goes.
    s.put(tube(9, (-46, -28), middle, LEFT), RUBBER)
    for i in range(7):
        s.put(tube(9 + i * 0.6, (-46 - i, -45 - i), middle, LEFT), RUBBER)
    s.put(tube(7, (-53, -44), middle, LEFT), 0).put(tube(9.4, (-53, -50), middle, LEFT), 0).put(tube(7, (-45, -44), middle, LEFT), GROOVE)
    return s.wear([DARK], DULL, 0.01, 216), dict(sight=(-20, 10, BORE - 10), aim=(LEFT, -46, middle))


# --- MN40GL Mk2: a deep body of tan plastic around one short fat barrel, which slides ahead and swings out.
def knobs(s, w, y, z, color):
    """Rows of small ones, for a wet glove."""
    rows = (((Y - 0.5).astype(int) + 2 * ((Z - 0.5).astype(int) // 3)) % 4 < 2) & ((Z - 0.5) % 3 < 2)
    return s.paint((abs(X) > w) & rows & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1]), color)


def fat_barrel(y, z):
    """From its rear end at y. Only its black mouth shows."""
    s = Solid().put(tube(11, (y + 88, y + 98), z), DARK).put(tube(10, (y + 70, y + 90), z), DEEP)
    shape = outline((y, z + 11), (y + 78, z + 11), (y + 78, z - 12), (y + 66, z - 13), (y + 60, z - 16), (y + 44, z - 15), (y + 20, z - 17), (y, z - 17))
    s.put((abs(X) < 12.4) & shape & ((abs(X) < 9) | (Z > z - 14)), TAN).put((abs(X) < 13.4) & shape & (Z > z - 10) & (Z < z + 6), TAN)
    knobs(s, 12.4, (y + 18, y + 70), (z - 9, z + 5), TAN_EDGE)
    # A rib slants across the knobs, and more of them lie across its bottom.
    slant = outline((y + 59, z + 1), (y + 55, z + 1), (y + 43, z - 14), (y + 48, z - 14))
    s.paint((abs(X) > 9) & outline((y + 61, z + 1), (y + 53, z + 1), (y + 41, z - 14), (y + 50, z - 14)), TAN_DARK).paint((abs(X) > 9) & slant, TAN).put((abs(X) < 14) & slant & (Z > z - 10), TAN)
    for at in range(int(y) + 10, int(y) + 60, 9):
        s.put(box(8, (at, at + 3), (z - 18.4, z - 14)), TAN)
    s.paint((abs(X) > 12) & round_corner(y + 7, z - 2, 2.4), DEEP)
    return s.put(tube(8.2, (y + 40, y + 100), z), 0).paint(tube(8.4, (y + 38, y + 41), z), GROOVE).paint(tube(11.4, (y + 97, y + 98), z), EDGE).wear([TAN], TAN_EDGE, 0.08, 221)


def fat_body(s, y, z, color=TAN):
    """What the barrel slides on: a deck above it, and a deep block behind it. y is where the barrel begins."""
    s.put(side(9, (y - 26, z + 10), (y - 20, z + 21), (y + 60, z + 21), (y + 74, z + 19), (y + 92, z + 18), (y + 92, z + 11), (y, z + 11), (y - 2, z + 10)), color)
    s.put(side(12.4, (y - 1, z + 17), (y - 1, z - 8), (y - 14, z - 8), (y - 28, z - 2), (y - 28, z + 9), (y - 18, z + 17)), color)
    s.paint((abs(X) > 8) & outline((y + 2, z + 14), (y + 90, z + 14), (y + 90, z + 13), (y + 2, z + 13)), TAN_DARK).paint((abs(X) > 11.4) & outline((y - 5, z + 8), (y - 5, z - 5), (y - 18, z - 5), (y - 18, z + 8)), TAN_DARK)
    s.put(block((-11, -8), (y + 32, y + 56), (z + 12, z + 15)), DARK).put(block((-10, -8), (y + 4, y + 20), (z + 16, z + 18)), DEEP)
    for at in (y + 14, y + 47):
        s.put(box(9.4, (at, at + 8), (z + 17, z + 21)), DEEP)
    return s


def low_trigger(s, y, z, color):
    """The unit that hangs behind and below, with a round guard for a glove. y is where the barrel begins."""
    s.put(side(7, (y, z - 7.5), (y - 36, z - 7.5), (y - 40, z - 14), (y - 24, z - 19), (y - 22, z - 26), (y - 25, z - 33), (y - 38, z - 36.5), (y - 24, z - 37.5), (y - 15, z - 33), (y - 2, z - 18)), color)
    ring = (Y - y + 34.5) ** 2 + (Z - z + 26) ** 2
    s.put((abs(X) < 2.6) & (ring < 11.6 ** 2) & (ring > 9.4 ** 2) & (Y < y - 26), DARK)
    s.paint((abs(X) > 6) & outline((y - 14, z - 22), (y - 20, z - 23), (y - 18, z - 27), (y - 14, z - 26)), DEEP).paint((abs(X) > 6) & round_corner(y - 18, z - 11, 1.6), DEEP)
    return s


FAT = 75                                                              # where the barrel of the one with a stock begins


def mn40gl_body():
    s, top = Solid(), BORE + 38
    # A tall receiver with rails above and at its sides, over the launcher.
    s.put(box(8, (-13, 133), (BORE + 18, BORE + 34)), SAND_LIGHT).put(box(9.6, (-13, 133), (BORE + 21, BORE + 31)), SAND_LIGHT)
    rail(s, (-13, 133), top, SAND_LIGHT, 5)
    for z in (BORE + 24, BORE + 29.6):
        s.paint((abs(X) > 8.6) & (abs(Z - z) < 1.2) & every(4, 2), SAND_SHADE)
    s.paint((abs(X) > 6) & (abs(Z - BORE - 26.8) < 0.8), SAND_SHADE).put(box(10, (-15, -12), (BORE + 17, top)), DARK)
    for y in (57, 63.5, 70):
        s.put(cross(1.8, (-11, 11), y, BORE + 33), 0)
    # The frame below it, with the grip.
    s.put(side(7, (48, BORE + 18), (-12, BORE + 18), (-12, BORE + 13), (0, BORE + 12), (6, BORE + 6), (22, BORE - 8), (40, BORE - 9), (54, BORE - 4), (52, BORE + 5), (47, BORE + 8)), SAND_LIGHT)
    s.paint((abs(X) > 6) & outline((52, BORE + 4), (26, BORE + 5), (24, BORE - 1), (52, BORE - 2)), SAND_LINE).put(cross(4.4, (-10, 10), 27.5, BORE + 13), DARK).put(block((-10, 10), (22, 33), (BORE + 9, BORE + 19)), DARK)
    s.put(side(5.6, (21, BORE + 5), (6, BORE + 5), (5, BORE - 1), (-18, BORE - 30), (2, BORE - 37), (16, BORE - 18), (17, BORE - 9)), SAND_LIGHT)
    s.paint((abs(X) > 4.6) & outline((12, BORE - 4), (6, BORE - 4), (-12, BORE - 28), (0, BORE - 32), (12, BORE - 16)) & ((Y.astype(int) + Z.astype(int)) % 3 == 0), SAND_SHADE)
    fat_body(s, FAT, BORE)
    low_trigger(s, FAT, BORE, SAND_LIGHT)
    # Two rings of the small sight that is folded over the barrel.
    for y in (160, 164):
        s.put((abs(X) < 1.6) & (((Y - y) ** 2 + (Z - BORE - 22) ** 2 < 7)), DARK)
    return s.wear([SAND_LIGHT], SAND_LINE, 0.1, 222)


def mn40gl_stock():
    """Short and thick, on a hinge."""
    z = BORE
    s = Solid().put(side(6.4, (-15, z + 38), (-38, z + 38), (-38, z + 4), (-22, z + 4), (-15, z + 12)), SAND_LIGHT)
    s.put((abs(X) > 4.6) & outline((-24, z + 26), (-35, z + 26), (-35, z + 12), (-24, z + 12)), 0).put(side(5.8, (-25, z + 26), (-34, z + 26), (-34, z + 14), (-31, z + 12), (-28, z + 12), (-25, z + 14)), DARK).put(side(7, (-20, z + 36), (-35, z + 36), (-35, z + 34.4), (-20, z + 34.4)), DEEP)
    s.put(side(7, (-38, z + 34), (-51, z + 34), (-49, z + 20), (-50, z - 26), (-40, z - 26), (-39, z - 14), (-34, z - 4), (-22, z - 1), (-19, z + 4), (-38, z + 4)), RUBBER)
    for at in (z + 18, z + 1, z - 16):
        s.paint((abs(X) > 6) & outline((-42.6, at + 7), (-46, at + 7), (-46, at - 5), (-42.6, at - 5)), GROOVE)
    return s.paint((Y < -48) & ((Z - 0.5) % 3 < 1), RUBBER_EDGE).wear([SAND_LIGHT], SAND_LINE, 0.1, 223)


def ladder(s, foot, lean, high):
    """A frame that stands up from its hinge, and may lean."""
    y0, z0, w = *foot, 6.4
    at = Y - y0 - (Z - z0) * lean
    frame = (abs(at) < 1.9) & (abs(X) < w) & (Z > z0) & (Z < z0 + high)
    s.put(frame, DARK).put(frame & (abs(X) < w - 1.8) & (Z > z0 + 7) & (Z < z0 + high - 3), 0)
    s.put(cross(3.6, (-8, 8), y0, z0), DARK).paint(cross(1.4, (-9, 9), y0, z0), WORN)
    return s


def ladder_sight():
    """Two of them on one base: one looks through a slot in the rear one at a bead in the front one."""
    s, foot = Solid(), BORE + 38
    s.put(side(11.4, (86, foot + 1), (92, foot - 14), (133, foot - 14), (138, foot + 1), (130, foot - 3), (94, foot - 3)), DARK).put(box(5.6, (92, 132), (foot, foot + 3)), DARK)
    s.put(box(8, (90, 135), (foot - 13, foot + 1)) & ~box(6, (80, 140), (foot - 20, foot)), DARK).put(box(4, (108, 122), (foot + 2, foot + 6)), DEEP)
    ladder(s, (90, foot + 1), 0.0, 44)
    ladder(s, (137, foot + 1), 0.27, 47)
    line = foot + 27
    # The bead on its post, a notch for the eye, and marks for the metres.
    s.put((abs(X) < 1) & (abs(Y - 137 - (Z - foot - 1) * 0.27) < 1.6) & (Z > foot + 7) & (Z < line), DARK).put((abs(X) < 1) & (abs(Y - 137 - (Z - foot - 1) * 0.27) < 1.6) & (Z > line - 2) & (Z < line), WHITE)
    for i in range(6):
        s.paint((abs(X) > 4.8) & (Y < 89) & (Z > foot + 11 + 5 * i) & (Z < foot + 12 + 5 * i), WHITE)
    s.put(box(4.6, (90, 91), (foot + 9, foot + 41)), CLEAR)
    return s.wear([DARK], EDGE, 0.08, 224), dict(sight=(0, 110, foot), aim=(0, 90, line))


HUNG, LOW_BORE = 124, 47                                              # the same under a rifle: where its barrel begins, and how low that is


def mn40gl_rail():
    """Under a rifle it hangs from the rail, ahead of the magazine, and has a trigger of its own."""
    s = fat_barrel(HUNG, LOW_BORE)
    low_trigger(fat_body(s, HUNG, LOW_BORE), HUNG, LOW_BORE, TAN)
    s.put(side(1.6, (HUNG - 28, 38), (HUNG - 24, 38), (HUNG - 26, 28), (HUNG - 28, 24), (HUNG - 30, 24), (HUNG - 28, 30)), SILVER)
    return s, dict(under=(0, 122, 68), support=(0, 162, 33), breech=(-4, HUNG, 47), launches=(0, HUNG + 98, LOW_BORE))


def drum_clips():
    turn = track("drum", keys=[[0, NO], [0.02, [0, 0, 0]], [0.066, [0, 60, 0]]])
    fire = clip(0.066, [PULL, turn])
    whole = clip(2, [track("drum", keys=ease((0, NO), (0.5, [0, 60, 0]), (1.0, [0, 120, 0]), (1.6, [0, 180, 0])))])
    load = clip(1, [track("drum", keys=ease((0, NO), (0.7, NO), (1.0, [0, 60, 0])))])
    return {"fire": fire, "fire_last": fire, "check_magazine": whole, "load": load}


def single_clips():
    fire = clip(0.066, [PULL])
    out = lambda a, b, c, d, long: clip(long, [track(
        "barrel", ease((0, NO), (a, [0, 14, 0]), (b, [0, 16, 0]), (c, [0, 16, 0]), (d, [0, 14, 0]), (long, NO)),
        ease((0, NO), (a, NO), (b, [0, 0, 24]), (c, [0, 0, 24]), (d, NO), (long, NO)))])
    return {"fire": fire, "fire_last": fire, "check_magazine": out(0.3, 0.6, 1.3, 1.7, 2.0), "load": out(0.12, 0.26, 0.68, 0.84, 1.0)}


def box_clips():
    out, into, shut = ("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.53)
    bolt = lambda at: track("bolt", [[0, NO], *at])
    moves = track("magazine", ease((0.08, NO), (0.3, [0, 0, -14]), (0.7, [0, 8, -225]), (1.3, [0, 2, -60]), (1.66, [0, 0, -8]), (1.83, NO)))
    return {
        "fire": clip(0.066, [bolt([[0.017, [0, -26, 0]], [0.036, [0, -26, 0]], [0.066, NO]]), PULL]),
        "fire_last": clip(0.066, [bolt([[0.017, [0, -26, 0]]]), PULL]),
        "check_magazine": clip(1.5, [track("magazine", ease((0.08, NO), (0.45, [0, 0, -30]), (1.05, [0, 0, -30]), (1.45, NO)))]),
        "reload": clip(1.9, [moves], out, into),
        "reload_empty": clip(2.7, [moves, track("bolt", ease((0, [0, -26, 0]), (2.08, [0, -26, 0]), (2.36, [0, -30, 0]), (2.53, NO)))], out, into, shut)}


def main(pack):
    pack = Path(pack)
    write_rig(pack / "weapons/mkgl", "mkgl", "MkGL", {
        "body": (mkgl_body(), (0, 10, BORE - 24), dict(
            grip=(0, 10, BORE - 26), trigger=(0, 34, BORE - 20), sight=(0, 54, TOP), adapter=STOCK, handguard=GUARD, aim=(0, 40, TOP + 4), port=(9, 48, AXLE),
            breech=(-FAR * 0.866, 46, AXLE + FAR * 0.5), muzzle=(0, 223, BORE))),
        "drum": (mkgl_drum(), (0, 70, AXLE), {}), "trigger": (trigger(34, BORE - 20), (0, 34, BORE - 20), {}),
    }, dict(drum="body", trigger="body"), drum_clips())
    write_rig(pack / "weapons/c11", "c11", "C11", {
        "body": (c11_body(), (0, 8, BORE - 28), dict(
            grip=(0, 8, BORE - 30), trigger=(0, 28, BORE - 25), sight=(-20, 10, BORE - 10), stock=(0, -68, BORE), aim=(0, 9, BORE + 32), port=(14, 80, BORE), magazine=(0, 74, HANG),
            barrel=(0, 145, BORE), bolt=(12, 80, BORE), support=(0, 128, BORE - 17))),
        "barrel": (c11_barrel(), (0, 145, BORE), dict(muzzle=(0, 294, BORE))), "stock": (c11_stock(), (0, -68, BORE), {}),
        "trigger": (trigger(28, BORE - 25), (0, 28, BORE - 25), {}), "bolt": (c11_bolt(), (12, 80, BORE), {}),
        "magazine": (c11_drum(), (0, 74, HANG), dict(round=(0, 50, HANG + 12))), "round": (c11_round(), (0, 50, HANG + 12), {}),
    }, dict(barrel="body", stock="body", trigger="body", bolt="body", magazine="body", round="magazine"), box_clips())
    write_rig(pack / "weapons/mn40gl", "mn40gl", "MN40GL Mk2", {
        "body": (mn40gl_body(), (0, 10, BORE - 8), dict(
            grip=(0, 9, BORE - 8), trigger=(0, 41, BORE - 20), sight=(0, 110, BORE + 38), stock=(0, -15, BORE + 26), aim=(0, 60, BORE + 44), port=(12, 60, BORE), barrel=(0, FAT, BORE))),
        "barrel": (fat_barrel(FAT, BORE), (0, FAT + 6, BORE), dict(muzzle=(0, FAT + 98, BORE), support=(0, FAT + 38, BORE - 17), breech=(0, FAT, BORE))),
        "stock": (mn40gl_stock(), (0, -15, BORE + 26), {}), "trigger": (trigger(41, BORE - 20), (0, 41, BORE - 20), {}),
    }, dict(barrel="body", stock="body", trigger="body"), single_clips())
    items = pack / "items"
    for name, (solid, points) in (("mkgl_sight", tilting_sight(TOP)), ("mkgl_wire_stock", mkgl_wire_stock()), ("mkgl_buffer_tube", mkgl_buffer_tube()),
                                   ("mkgl_grip", mkgl_grip()), ("mkgl_rails", mkgl_rails()),
                                    ("c11_scope", c11_scope()), ("c11_ranging_scope", c11_ranging_scope()), ("mn40gl_sight", ladder_sight()), ("mn40gl_rail", mn40gl_rail())):
        write_part(items / name, name, solid, points)


if __name__ == "__main__":
    main(sys.argv[1])
