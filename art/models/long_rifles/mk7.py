"""The Mk7: an AR-15 grown by a third. A tall upper with a rail as long as the gun, a lower for thick magazines, and at
its back a short upright rail for the stock."""
from shared import *
from slots import slots

REAR, END, LONG_END = -6, 192, 206
HANDGUARD, STOCK = START, (0, -20, BORE)
HANDLE, SELECTOR, BOLT, MAGAZINE, ROUND = (0, -6, 88), (0, 18, 67), (4, 56, 81), (0, 64, 50), (0, 50, 71)
POINTS = dict(
    grip=GRIP, trigger=TRIGGER, sight=(0, 40, TOP), aim=(0, 40, SEEN), magazine=MAGAZINE, barrel=START, handguard=HANDGUARD,
    charging_handle=HANDLE, port=(9, 56, 81), stock=(0, -20, 74), canted=(0, 8, TOP),
    magnifier=(0, 12, TOP))


def body():
    s, main, edge, dark = Solid(), COYOTE, COYOTE_EDGE, COYOTE_DARK
    s.put(box(7.6, (REAR, 86), (74, 92)) & (abs(X) + (Z - 80) < 17.6), main).put(box(6, (REAR, 86), (72, 74)), main)
    rail(s, (REAR, 86), main, GROOVE)
    s.paint((abs(X) > 6) & box(8, (REAR, 86), (75, 76)), dark)
    # The port on the right, its lid, what throws the brass clear, and the button behind it.
    s.put(block((4, 9), (42, 71), (77, 87)), 0).paint(block((3, 4), (41, 72), (76, 88)), GROOVE)
    s.put(block((6, 8.6), (42, 71), (74, 77)), BLACK).paint(block((7, 8.6), (53, 59), (74, 76)), BLACK_EDGE)
    s.put(block((6, 11), (32, 41), (76, 87)) & (X < 6 + (Y - 31) * 0.5), main).paint(block((7, 11), (39, 41), (76, 87)), edge)
    s.put(block((6, 9), (12, 28), (77, 85)) & (X < 6.5 + (Y - 11) * 0.2), main)
    s.put(((X - 9) ** 2 + (Z - 81) ** 2 < 9) & (Y > 8) & (Y < 15), BLACK_EDGE).paint(((X - 9) ** 2 + (Z - 81) ** 2 < 4) & (Y < 9), GROOVE)
    # The handle on its left side, folded flat against it.
    s.paint(block((-9, -5), (30, 80), (86, 89)), GROOVE)
    s.put(block((-9.5, -7), (66, 76), (84, 91)), BLACK).put(block((-10.5, -8), (48, 68), (85, 90)), BLACK).paint(block((-11, -8), (48, 62), (85, 90)) & every(3, 1), BLACK_EDGE)
    # The lower, wide around the magazine.
    s.put(side(5, (-4, 74), (50, 74), (50, 59), (6, 59), (-2, 66)), main)
    s.put(side(6.8, (45, 74), (84, 74), (84, 47), (45, 47)), main).put(box(5.2, (48, 80), (40, 73)), 0).put(box(5.2, (48, 80), (70, 73)), dark)
    s.paint(box(8, (44, 85), (47, 48)), edge).paint(box(8, (REAR, 86), (73, 74)), dark)
    for y in (52, 58, 64, 70, 76):
        s.paint((abs(X) > 6) & outline((y, 57), (y + 1.4, 57), (y + 1.4, 49), (y, 49)), dark)
    s.paint((abs(X) > 6) & outline((52, 70), (78, 70), (74, 62), (56, 62)) & ~outline((54, 69), (76, 69), (73, 63), (57, 63)), dark)
    pin(s, 4.5, 69, BLACK), pin(s, 80, 70, BLACK, 7.4)
    for y in (28, 37):
        s.paint(cross(1.1, (-6, 6), y, 66) & (abs(X) > 4), STEEL_EDGE)
    # The levers are on both sides.
    for way in (-1, 1):
        s.put(block(beside(way, 5, 7.6), (40, 45), (61, 73)), BLACK).put(block(beside(way, 5, 8.6), (39, 46), (67, 73)), BLACK_EDGE)
        s.put(cross(2.8, beside(way, 6, 8), 47.5, 57), BLACK).put(cross(1.8, beside(way, 6, 8.8), 47.5, 57), STEEL_EDGE)
    for y, z in (((21, 48), (47, 49)), ((21, 23), (47, 60)), ((45, 47), (47, 60))):
        s.put(box(2.4, y, z), main)
    # Its back is round: narrower towards the end, with a seam that curves down to the lower, and that runs up to the hinge.
    s.put((Y < 5) & (Z > 73) & (Z < 91) & (abs(X) > 5 + (Y - REAR) * 0.24), 0)
    s.paint((abs((Y - 12) ** 2 + (Z - 90) ** 2 - 289) < 19) & (Y < 12) & (Z > 73) & (Z < 88) & (abs(X) > 4), dark)
    s.put(side(5, (-16, 78), (2, 78), (2, 59), (-3, 60), (-9, 63), (-16, 68)), main)
    pin(s, -4, 67, BLACK, 5.8, 2.8)
    # An opening for a sling, and a thin bridge above that, below the charging handle.
    s.put(side(5, (REAR, 87), (-9, 86.4), (-13, 85), (-16, 83), (-16, 74), (REAR, 74)), main)
    s.put(((Y + 10.2) ** 2 / 14 + (Z - 80.6) ** 2 / 8.5 < 1) & (abs(X) < 9), 0)
    # What the stock clamps to.
    s.put(box(5, (-17, -16), (67, 84)), BLACK)
    s.put(box(3, (-19, -17), (66, 85)), BLACK).put(box(4, (-20, -18), (66, 85)), BLACK).put(box(5, (-21, -19), (66, 85)) & ((Z - 64.5) % 4 < 2), 0)
    return s.wear([main], edge, 0.16, 71).wear([BLACK], BLACK_EDGE, 0.2, 72)


def selector():
    """Drawn on safe, where it points ahead."""
    s, (_, y, z) = Solid(), SELECTOR
    for way in (-1, 1):
        s.put(cross(2.4, beside(way, 4, 6.4), y, z), BLACK_EDGE).put(block(beside(way, 5, 6.8), (y, y + (10 if way < 0 else 7)), (z - 1, z + 2)), BLACK_EDGE)
        s.paint(block(beside(way, 6, 7), (y + 5, y + 10), (z - 1, z + 2)) & every(2, 1), STEEL_EDGE)
    return s


def bolt():
    s = Solid().put(block((4, 6), (42, 71), (77, 87)), GREY)
    s.paint(block((5, 6), (42, 71), (86, 87)) | block((5, 6), (42, 71), (77, 78)), BRIGHT).paint(block((4, 6), (62, 63), (77, 87)), STEEL)
    return s.paint(block((5, 6), (64, 70), (80, 84)), STEEL)


def trigger(color, edge, is_flat):
    s = Solid()
    if is_flat:
        return s.put(side(1.8, (33, 62), (38, 62), (39.4, 50), (37, 49), (34.6, 56)), color).paint((Y > 37) & (Z < 60), edge)
    s.put(side(1.8, (33, 62), (38, 62), (37, 57), (37.5, 53), (40, 50), (38, 49.5), (34.6, 54)), color)
    return s.paint(outline((36, 62), (38, 62), (37, 57), (37.5, 53), (40, 50), (38.5, 50), (36, 54)), edge)


def mk7_trigger():
    return trigger(BLACK, BLACK_EDGE, False)


def dtt_mk7():
    """Two pads of brass with a gap between them, like the DTT of other guns, on a flat trigger and a bridge of its own."""
    s = trigger(NICKEL_DARK, NICKEL, True).put(box(2.6, (32, 40), (59, 62)), STEEL_DARK)
    return s.paint((Y > 36.5) & (Z < 60), BRASS).paint((Z > 54) & (Z < 56), BLACK)


def handle(color, edge, wide):
    """Like that of an AR-15, but longer. Most of it is inside until it is pulled."""
    s = Solid().put(box(2, (-8, 32), (85, 89)), GREY)
    s.put(box(wide, (-11, -6), (87, 91)), color).put(box(3, (-13, -10), (87, 91)), color)
    for way in (-1, 1):
        s.put(block(beside(way, 4, wide + 2), (-12, -6), (87, 91)), color)
        s.paint(block(beside(way, wide, wide + 2), (-12, -6), (87, 91)) & every(2, 1), edge)
    return s.paint(box(20, (-13, -5), (90, 91)) & (Y < -10), edge)


def mk7_handle():
    return handle(BLACK, BLACK_EDGE, 8)


def mk7_backward_handle():
    """Wide on both sides, with red behind the catches."""
    return handle(STEEL_DARK, STEEL_EDGE, 10.4).paint((abs(X) > 8) & box(13, (-9, -6), (90, 91)), ink("#b02a22"))


PULL = dict(pull=(0, -8, 91))


def mk7_grip():
    """Steeper than the old one, and rough all over."""
    s = Solid().put(side(4.8, (4, 62), (23, 60), (20, 47), (15, 20), (-3, 22), (3, 50)), POLY).put(side(3.4, (0, 62), (6, 62), (6, 54), (1, 56)), POLY)
    s.put(side(3, (18, 60), (24, 60), (21, 54), (18, 49)), POLY)
    speckled = np.random.default_rng(77).random((48, 460, 128)) < 0.3
    s.paint((abs(X) > 3) & outline((6, 55), (18, 55), (13, 24), (-1, 25)) & speckled, POLY_LIGHT)
    return s.paint(side(5, (-4, 24), (17, 22), (16, 19), (-4, 21)), POLY_DARK)


def handguard(end, count, main, edge, dark):
    """`count` slots in each of its rows, of which there are seven on the real one."""
    s = Solid()
    s.put((abs(X) + abs(Z - 81) < 14.4) & box(8, (86, end), (71, 92)), main)
    rail(s, (86, end), main, GROOVE)
    s.put(tube(6.2, (85, end + 1)), 0).put(box(3.6, (85, end + 1), (80, 91)), 0).paint(tube(7.2, (88, end - 1)), GROOVE)
    row = lambda off: slots("em_lock", 106, count, off)
    s.put(row(Z - 80) & (abs(X) > 5), 0).put(row(X) & (Z < 75), 0)
    s.put(row(abs(X) - (81 - Z)) & (abs(X) > 3.4) & (Z < 77), 0).put(row(0) & (abs(X) > 4) & (Z > 86) & (Z < 89), 0)
    s.paint(tube(7.2, (106, end - 1)), GROOVE)
    s.paint(box(9, (86, 88), (60, 94)), dark).paint(box(9, (end - 1, end), (60, 94)), edge)
    for y in (92, 99):                                                              # the screws of its clamp
        s.paint(cross(1.4, (-9, 9), y, 75), STEEL_EDGE)
    return s.wear([main], edge, 0.14, 73), dict(
        left=(-8, 146, 80), right=(8, 146, 80), under=(0, 142, 71), support=(0, 142, 71), front_on_handguard=(0, end - 9, TOP),
        canted_front=(0, end - 22, TOP))


def mk7_handguard():
    return handguard(END, 5, COYOTE, COYOTE_EDGE, COYOTE_DARK)


def mk7_long_handguard():
    """Nearly as long as the barrel, black, and lighter for all the holes in it."""
    s, points = handguard(LONG_END, 6, BLACK, BLACK_EDGE, BLACK_DARK)
    for y in range(110, LONG_END - 10, 12):
        s.put((abs(X) > 6) & (((Y - y) ** 2 + (Z - 86) ** 2) < 5), 0)
    return s, points


def mk7_stock():
    """Folds to the left, and slides. A thick tube, and around it what goes against the shoulder."""
    # Slimmer than the clamps of other stocks, and no higher than the rail.
    s = Solid().put(box(5.4, (-24, -18), (66, 85)), BLACK).put(box(4, (-21, -17), (60, 95)), 0)
    for z in (71, 80):
        s.put(cross(1.5, (5, 6.6), -21, z), STEEL_EDGE)
    s.put(((X + 5) ** 2 + (Y + 23.5) ** 2 < 5) & (Z > 66) & (Z < 85), STEEL_EDGE)
    s.put(tube(5, (-84, -23), 77), COYOTE).paint(tube(5.2, (-25, -23), 77), BLACK).put(box(2.6, (-50, -30), (70, 74)), COYOTE)
    s.paint((abs(X) > 3) & outline((-34, 80), (-28, 80), (-28, 74), (-34, 74)), COYOTE_DARK)
    s.put(side(4.8, (-50, 88), (-50, 71), (-55, 67), (-82, 62), (-88, 52), (-92, 41), (-99, 41), (-99, 88)), COYOTE)
    s.put(box(5.6, (-96, -52), (74, 89)) & (abs(X) + abs(Z - 80) * 0.7 < 9.4), COYOTE)
    # A slot for the sling before the butt, and the lever that lets it slide.
    s.put(side(9, (-93, 66), (-90, 66), (-92, 50), (-94, 50)), 0)
    s.put(side(5.8, (-58, 73), (-63, 74), (-80, 67), (-80, 65), (-62, 69)), BLACK)
    s.paint((abs(X) > 3) & outline((-56, 76), (-94, 76), (-94, 75), (-56, 75)), COYOTE_DARK)
    return butt(s, -99, (39, 89)).wear([COYOTE], COYOTE_EDGE, 0.16, 74)


def magazine():
    """Twenty of them: nearly straight, and a third deeper than that of an AR-15."""
    s = Solid()
    s.put(side(4.8, (48.6, 72), (79.4, 72), (79.4, 38), (81, 18), (83, 2), (55, -2), (51.4, 18), (48.6, 38)), POLY)
    for z in range(6, 44, 6):                                                       # ribs across it
        s.paint((abs(X) > 3) & (abs(Z - z - (Y - 64) * 0.12) < 1), POLY_LIGHT)
    s.paint((abs(X) > 4) & outline((63, 46), (66, 46), (69, 4), (66, 4)), POLY_DARK)
    s.put(side(5.6, (84, 2.6), (84.6, -1.4), (53.4, -5.6), (53.6, -1.6)), POLY_DARK)
    return s.put(box(3.4, (50, 78), (69, 73)), 0).put(box(3, (50, 77), (67, 69)), COYOTE)


def cartridge():
    s = Solid().put(tube(2.4, (50, 66), 71), BRASS).put(tube(1.7, (65, 70), 71), BRASS).put(tube(1.3, (70, 75), 71), COPPER)
    return s.paint(tube(3, (50, 53), 71), NICKEL)                                    # the hybrid ones have a foot of steel
