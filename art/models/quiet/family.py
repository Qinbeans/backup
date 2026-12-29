"""The Shaft and the Threadcutter: one receiver, one bolt, one silencer that is half of the gun. What is behind the trigger
makes them two."""
from shared import *

REAR, FRONT, GUARD_END, MUZZLE = 0, 104, 146, 246
GRIP, TRIGGER, BOLT, LEVER, SWITCH = (0, 18, 42), (0, 44, 60), (5, 64, 82), (6, 22, 74), (0, 37, 56)
MAGAZINE, ROUND, GUARD, HINGE = (0, 90, 62), (0, 65, 66), (0, FRONT, 80), (-9, -2, 74)
SIGHTS = 101                                                        # how high one looks along
RAIL = (0, 46, 90)
UP = 22
POINTS = dict(
    grip=GRIP, trigger=TRIGGER, magazine=MAGAZINE, handguard=GUARD, silencer=GUARD, stock=(0, 0, 74), port=(8, 64, 82), rail=RAIL,
    scope=(-8, 50, 68), aim=(0, 154, SIGHTS))


def body(is_wood):
    s = Solid()
    s.put(box(5.8, (REAR, FRONT), (62, 80)), BLUED).put(box(6.4, (90, FRONT), (62, 86)), BLUED)
    # The cover, round on top, with a step where the spring is held.
    s.put(capsule(5.8, 78, 84.4, (3, 91)) & (Z > 78), BLUED).put(capsule(5, 78, 83.4, (0, 3)) & (Z > 76), BLUED_DARK)
    s.paint(capsule(7, 78, 84.4, (88, 90)) & (Z > 80), BLUED_EDGE).paint(box(7, (3, 90), (79, 80)), BLUED_DARK)
    s.paint((abs(X) < 1.4) & (Y > 6) & (Y < 86) & (Z > 89), BLUED_EDGE)
    # The port, and the slot behind it that the handle runs in.
    s.put(block((3, 9), (48, 86), (77, 87)), 0).paint(block((2, 3), (46, 87), (76, 88)), GROOVE)
    s.put(block((3, 9), (22, 48), (79, 83)), 0).paint(block((2, 3), (20, 48), (78, 84)), GROOVE)
    # Pressed into the sides above the magazine.
    s.paint((abs(X) > 5) & outline((66, 74), (88, 74), (86, 66), (68, 66)), BLUED_DARK)
    pins(s, (12, 66), (34, 67), (52, 67), (96, 70))
    side_rail(s, (26, 72), (64, 72))
    # The guard and the catch of the magazine.
    s.put(box(2, (30, 62), (45, 47)), BLUED).put(box(2, (30, 32), (45, 62)), BLUED).put(box(2, (60, 62), (45, 62)), BLUED)
    s.put(side(1.6, (56, 60), (60, 60), (60, 49), (57.6, 49)), BLUED_EDGE)
    s.put(box(6.2, (61, 93), (60, 64)), BLUED).put(box(5, (65, 91), (58, 66)), 0)
    if not is_wood:
        # A plain grip of polymer, as steep as an AK's.
        s.put(side(4.4, (10, 62), (31, 62), (28, 50), (20, 24), (5, 25), (9, 46)), POLY).put(side(4.8, (4, 27), (21, 26), (20, 22.5), (4, 23.5)), POLY_DARK)
        for z in range(29, 54, 3):
            s.paint((abs(X) > 3) & (abs(Z - z) < 1) & outline((12, 56), (24, 56), (17, 26), (8, 26)), POLY_LIGHT)
        # What the stock turns on.
        s.put(box(5, (-3, 1), (64, 84)), BLUED).put(((X + 9) ** 2 + (Y + 2) ** 2 < 8) & (Z > 63) & (Z < 85), BLUED_DARK)
        s.put(block((-9, -5), (-3, 1), (66, 82)), BLUED)
    return s.wear([BLUED], BLUED_EDGE, 0.14, 91)


def lever():
    """The long one of an AK. On safe it is up, and shuts the slot of the handle."""
    s, (_, y, z) = Solid(), LEVER
    s.put(side(20, (y - 2, z - 3), (y + 4, z + 3), (y + 38, z + 9), (y + 38, z + 5), (y + 8, z - 3)) & (X > 6) & (X < 7.2), BLUED_EDGE)
    s.put(cross(3.4, (5.6, 7.6), y, z), BLUED_EDGE).paint(cross(1.4, (6, 8), y, z), BLUED_DARK)
    return s.put(block((6, 8.6), (y + 33, y + 38), (z + 5, z + 8)), BLUED_EDGE)


def switch():
    """Across the guard, behind the trigger: out to one side for one shot, and to the other for all of them."""
    _, y, z = SWITCH
    s = Solid().put(cross(1.7, (-5, 5), y, z), BLUED_EDGE)
    return s.paint(cross(1.7, (4, 5), y, z), ink("#a83020")).paint(cross(1.7, (-5, -4), y, z), WHITE)


def bolt():
    s = Solid().put(block((3, 5.2), (48, 86), (77, 87)), GREY).paint(block((4, 5.2), (48, 86), (85, 87)), BRIGHT)
    s.paint(block((3, 6), (70, 72), (77, 87)), STEEL)
    s.put(block((5, 12), (76, 81), (79, 83)), BLUED_EDGE).put(block((11, 14), (75, 82), (78, 84)), GREY)
    return s.paint(block((13, 14), (75, 82), (78, 84)), BRIGHT)


def silencer():
    """As thick as a wrist, and it holds both sights. The barrel ends in the middle of it."""
    s = Solid().put(tube(8.4, (GUARD_END - 12, MUZZLE)), BLUED)
    s.paint(tube(9, (MUZZLE - 5, MUZZLE)), BLUED_DARK).put(tube(8.8, (MUZZLE - 14, MUZZLE - 11)), BLUED).put(tube(8.8, (GUARD_END, GUARD_END + 4)), BLUED)
    s.paint(tube(9, (GUARD_END + 3, GUARD_END + 4)) | tube(9, (MUZZLE - 12, MUZZLE - 11)), BLUED_EDGE)
    s.put(tube(2.4, (MUZZLE - 4, MUZZLE + 1)), 0).paint(tube(3.6, (MUZZLE - 1, MUZZLE)), GROOVE).paint((abs(X) < 1.2) & (Z > 87) & (Y > 172) & (Y < 226), BLUED_EDGE)
    s.paint((abs(X) > 7.4) & tube(9, (180, 214)) & (abs(Z - BORE) < 1), BLUED_DARK)
    # Behind: a leaf on a ramp, with a notch.
    s.put(side(4.4, (150, 86), (176, 86), (174, 92), (152, 95)), BLUED).put(box(3.4, (152, 172), (94, 96)), BLUED_EDGE)
    s.paint(box(4, (156, 172), (95, 96)) & every(4, 1), GROOVE)
    s.put(box(4.4, (153, 156), (94, SIGHTS)), BLUED_DARK).put(box(1.1, (150, 158), (SIGHTS - 3, SIGHTS + 1)), 0)
    # In front: a post between two ears.
    s.put(side(3.4, (222, 86), (236, 86), (233, 95), (226, 95)), BLUED)
    s.put(box(4.4, (227, 232), (94, SIGHTS + 1)), BLUED).put(box(3, (226, 233), (95.9, SIGHTS + 2)), 0)
    s.put(box(1, (228, 231), (94, SIGHTS)), BLUED_DARK).paint(box(1, (228, 229), (SIGHTS - 1, SIGHTS)), WHITE)
    s.put(box(1.4, (216, 222), (68, 72)), BLUED).put(box(1.4, (218, 220), (69, 71)), 0)
    return s.wear([BLUED], BLUED_EDGE, 0.10, 92)


def quiet_handguard():
    """Smooth above, with cuts for the fingers along each side."""
    y = (FRONT, GUARD_END)
    s = Solid().put(capsule(9.4, 76, 80, y), POLY).put(capsule(8.6, 76, 80, (y[0], y[0] + 2)), POLY_DARK)
    for z in (70, 74, 78):
        s.put((abs(X) > 8) & (abs(Z - z) < 0.9) & (Y > y[0] + 7) & (Y < y[1] - 6), 0).paint((abs(X) > 7) & (abs(Z - z) < 0.9) & (Y > y[0] + 7) & (Y < y[1] - 6), POLY_DARK)
    s.paint(capsule(10, 76, 80, (y[1] - 2, y[1])), POLY_LIGHT)
    return s.put(tube(8.5, (y[1] - 13, y[1] + 1)), 0).put(tube(7, (y[0] - 1, y[1])), 0), dict(support=(0, 126, 67))


def quiet_rail_guard():
    """After those of the newer ones: square, of aluminium, and with rails to hang things on."""
    y = (FRONT, GUARD_END)
    s = Solid().put(box(9.4, y, (67, 90)) & (abs(X) + abs(Z - 79) < 17), BLUED)
    for z in (72, 85):
        s.put((abs(X) > 6) & (abs(Z - z) < 1.4) & (Y > y[0] + 5) & (Y < y[1] - 4) & ((Y - y[0]) % 12 < 9), GROOVE)
    s.put(box(4, (108, 144), (64, 67)), BLUED).put(box(5, (108, 144), (63, 65)) & every(4, 2), 0)
    for way in (-1, 1):
        s.put(block(beside(way, 9, 11), (108, 144), (75, 83)), BLUED).put(block(beside(way, 10, 11), (108, 144), (74, 84)) & every(4, 2), 0)
    s.put(tube(8.5, (y[1] - 13, y[1] + 1)), 0).put(tube(7, (y[0] - 1, y[1])), 0).paint(box(12, (y[1] - 1, y[1]), (60, 92)), BLUED_EDGE)
    return s.wear([BLUED], BLUED_EDGE, 0.12, 93), dict(support=(0, 126, 64), under=(0, 124, 64), left=(-11, 126, 79), right=(11, 126, 79))


def quiet_rail_cover():
    """A cover that does not come loose, with a rail along it."""
    s = Solid().put(capsule(6.6, 78, 85, (4, 90)) & (Z > 84), BLUED).put(box(5, (5, 88), (90, 93)), BLUED)
    slotted(s, (5, 88), RAIL_TOP, BLUED)
    s.put(capsule(5.9, 78, 84.5, (3, 91)), 0)
    for y in (12, 80):
        s.put(cross(1.6, (-8, 8), y, 87) & (abs(X) > 5), BLUED_EDGE)
    return s, dict(rail=RAIL, sight=(0, 34, RAIL_TOP))


def shaft_stock():
    """Three tubes and a plate. It turns to the left, along the gun."""
    s = Solid().put(box(4.4, (-7, -2), (65, 83)), BLUED).put(block((-9, -4), (-7, -2), (66, 82)), BLUED)
    s.put(cross(1, (-6, 6), -5, 74) & (abs(X) > 4), BLUED_EDGE)
    s.put(tube(3, (-102, -5), 80), BLUED).put(((X ** 2 + ((Z - 68) - (Y + 7) * 0.24) ** 2) < 7) & (Y > -102) & (Y < -5), BLUED)
    s.put((X ** 2 + (Y + 64) ** 2 < 5) & (Z > 56) & (Z < 80), BLUED)
    s.put(side(4, (-101, 85), (-105, 85), (-105, 40), (-101, 42)), RUBBER).paint(box(5, (-105, -104), (40, 86)) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)
    return s.wear([BLUED], BLUED_EDGE, 0.18, 94)


WOODEN = ((-1, 84), (-1, 63), (31, 63), (33, 58), (27, 46), (21, 24), (8, 22), (2, 30), (-12, 40), (-60, 34), (-108, 30), (-108, 82), (-60, 84))
HOLE = ((2, 58), (5, 48), (3, 38), (-10, 46), (-50, 44), (-62, 50), (-58, 62), (-40, 70), (-6, 70))


def birch_stock():
    """Wood, with a hole in it so large that the thumb and half of the weight are gone."""
    s = Solid().put(side(4.6, *WOODEN) & (abs(X) + abs(Z - 57) * 0.09 < 6.6), WOOD).put((abs(X) < 9) & outline(*HOLE), 0)
    s.put(box(4.7, (-1, 34), (62, 66)), 0)
    grain = np.sin((Z - 0.5) * 0.62 + (Y - 0.5) * 0.05 + 1.8 * np.sin((Y - 0.5) * 0.045)) + 0.5 * np.sin((Z - 0.5) * 1.7 - (Y - 0.5) * 0.03)
    s.paint(grain > 1.05, WOOD_LIGHT).paint(grain < -1.15, WOOD_DARK)
    s.put(side(4.6, (-108, 83), (-113, 83), (-113, 29), (-108, 29)), RUBBER).paint(box(6, (-113, -112), (28, 84)) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)
    s.put(box(5, (-4, 0), (63, 84)), BLUED)
    return s


def alloy_stock():
    """After the newer one: a bar of aluminium, a pad for the cheek and one for the shoulder, both to be set."""
    s = Solid().put(side(4.4, (10, 62), (31, 62), (28, 50), (20, 24), (5, 25), (9, 46)), POLY)
    for z in range(29, 54, 4):
        s.paint((abs(X) > 3) & (abs(Z - z) < 1) & outline((12, 56), (24, 56), (17, 26), (8, 26)), POLY_LIGHT)
    s.put(box(5, (-5, 0), (62, 84)), BLUED).put(box(3.4, (-96, -4), (72, 81)), BLUED).put(box(5, (-90, -10), (75, 78)) & (abs(X) > 2.4) & ((Y - 0.5) % 16 < 11), 0)
    s.put(side(3, (-56, 73), (-68, 73), (-96, 56), (-96, 47)), BLUED)
    s.put(capsule(4.6, 82, 85.4, (-84, -40)) & (Z > 81), POLY).paint(capsule(5, 82, 85.4, (-84, -82)) & (Z > 81), POLY_LIGHT)
    for y in (-72, -52):
        s.put(((X ** 2 + (Y - y) ** 2) < 4) & (Z > 79) & (Z < 83), BLUED_EDGE)
    s.put(box(3.8, (-101, -95), (40, 86)), BLUED).put(box(4.6, (-108, -101), (38, 88)), RUBBER).paint(box(5, (-108, -107), (38, 88)) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)
    return s.wear([BLUED], BLUED_EDGE, 0.14, 95)


def psst_scope():
    """It hangs over the gun from an arm on its left, with a cup of rubber for the eye and a hood in front."""
    middle = 112
    s = Solid().put(tube(5.4, (0, 96), middle), OLIVE).put(tube(7.4, (-18, 6), middle), RUBBER).put(tube(7.4, (66, 104), middle), OLIVE)
    s.put(tube(7.8, (94, 112), middle), OLIVE_DARK).paint(tube(9, (-16, 4), middle) & every(4, 2), RUBBER_EDGE).paint(tube(9, (66, 67), middle), OLIVE_EDGE)
    s.put(tube(6.4, (-19, -12), middle), 0).put(tube(6.4, (-13, -12), middle), GROOVE).put(tube(6.8, (106, 113), middle), 0).put(tube(6.8, (105, 106), middle), GLASS)
    # The two drums, and the lamp of its lines.
    s.put(box(6.6, (38, 60), (middle - 6, middle + 6)), OLIVE).put((X ** 2 + (Y - 49) ** 2 < 36) & (Z > middle) & (Z < middle + 11), OLIVE_DARK)
    s.paint((X ** 2 + (Y - 49) ** 2 > 22) & (Z > middle + 7) & (Z < middle + 9) & (np.sin(14 * np.arctan2(Y - 49.0, X + 0.0)) > 0), WHITE)
    s.put(cross(5.4, (5, 12), 49, middle), OLIVE_DARK).put(cross(3, (-13, -5), 24, middle - 3), OLIVE_DARK)
    # The arm, its foot, and the lever that holds it.
    s.put(block((-10, -7), (40, 62), (72, middle - 2)), BLUED).put(block((-10, 3), (40, 62), (middle - 10, middle - 4)), BLUED).put(cross(5, (-12, -5), 51, 90), 0)
    s.put(block((-11, -8), (32, 68), (63, 74)), BLUED).put(block((-9, -8), (32, 68), (64, 72)), 0).put(block((-13, -11), (36, 60), (66, 70)), BLUED_EDGE)
    return s.wear([OLIVE, BLUED], BLUED_EDGE, 0.08, 96), dict(scope=(-8, 50, 68), aim=(0, -14, middle))


def magazine(rounds):
    """Ten or twenty of them. Both go into both guns, and so does the one for thirty."""
    return box_magazine((65, 91), 66, 38 if rounds == 10 else 13, 1.5 if rounds == 10 else 5, POLY, POLY_LIGHT, POLY_DARK)


def long_magazine():
    """Thirty, for a shorter gun that takes the same ones, and curved. It is drawn UP higher than it would be, to have room."""
    up = lambda at: (*at[:2], at[2] + UP)
    solid = box_magazine((65, 91), 66 + UP, 66 + UP - 78, 11, POLY, POLY_LIGHT, POLY_DARK)
    return {
        "magazine": (solid, up(MAGAZINE), dict(magazine=up(MAGAZINE), round=up(ROUND))),
        "round": (cartridge(*up(ROUND)[1:]), up(ROUND), {})}
