"""The Jukebox: hardly more than a barrel, a magazine and two rods. Bare metal, and black where one touches it."""
from common import *

REAR, END = -6, 196
STOCK, HANDLE, SELECTOR = (0, -12, BORE), (0, -6, 88), (0, 18, 67)
SLIDES = 45                                                                          # 4.5 inches, like the real one
POINTS = dict(
    grip=GRIP, trigger=TRIGGER, sight=(0, 40, TOP), aim=(0, 40, SEEN), magazine=MAGAZINE, barrel=START, charging_handle=HANDLE,
    port=(9, 56, 81), stock=STOCK, left=(-7, 142, 80), right=(7, 142, 80), under=(0, 136, 72), support=(0, 136, 72),
    front_on_handguard=(0, END - 9, TOP), canted=(0, 8, TOP), magnifier=(0, 12, TOP), canted_front=(0, END - 22, TOP))

PALE, PALE_EDGE, PALE_DARK = ink("#8b8a80"), ink("#adab9f"), ink("#5f5e57")


def body():
    s, main, edge, dark = Solid(), SILVER, SILVER_EDGE, SILVER_DARK
    s.put(box(6.8, (REAR, 86), (73, 92)) & (abs(X) + (Z - 80) < 16.6), main)
    # The handguard, slim and nearly as long as the barrel.
    s.put((abs(X) + abs(Z - 81) < 13) & box(7, (86, END), (72, 92)), main)
    rail(s, (REAR, END), main, GROOVE)
    s.put(tube(5.4, (85, END + 1)), 0).put(box(3, (85, END + 1), (80, 90)), 0).paint(tube(6.4, (88, END - 1)), GROOVE)
    slots = (Y > 104) & ((Y - 104) % 17 < 12.5) & (Y < END - 6)
    s.put(slots & (abs(X) > 4) & (abs(Z - 80) < 1.7), 0).put(slots & (abs(X) < 1.7) & (Z < 75), 0)
    s.put(slots & (abs(abs(X) - (81 - Z)) < 1.6) & (abs(X) > 3) & (Z < 77), 0).paint(slots & tube(6.4, (86, END - 1)), GROOVE)
    s.paint(box(9, (86, 88), (60, 94)), dark).paint(box(9, (END - 1, END), (60, 94)), edge)
    for y in (91, 98):                                                              # the two screws that hold it
        s.paint(cross(1.4, (-9, 9), y, 76), STEEL_EDGE)
    port(s, main, edge)
    well(s, main, edge, dark)
    s.paint(box(8, (REAR, 86), (73, 74)), dark)
    s.paint((abs(X) > 6) & outline((54, 68), (76, 68), (72, 54), (58, 54)) & ~outline((55.4, 67), (74.6, 67), (71, 55), (59, 55)), dark)
    pin(s, 4.5, 69, BLACK), pin(s, 80, 70, BLACK, 7.4)
    for way in (-1, 1):
        s.put(block(beside(way, 5, 7.4), (40, 45), (61, 73)), BLACK).put(block(beside(way, 5, 8.2), (39, 46), (67, 73)), BLACK_EDGE)
    # A short tube for the spring, and the block that the rods slide through, along both sides.
    s.put(tube(4.4, (-44, REAR), 82), BLACK).paint(tube(4.6, (-44, -42), 82), BLACK_EDGE)
    s.put(box(9, (-18, -8), (75, 86)), BLACK).put(box(5, (-10, 0), (60, 80)), main)
    s.paint((abs(X) > 6) & box(8, (REAR, 38), (78, 83)), dark)
    return s.wear([main], edge, 0.12, 171).wear([BLACK], BLACK_EDGE, 0.2, 172)


def jukebox_stock():
    """Drawn out. Two rods, and just enough behind them to lean on."""
    s = Solid()
    for way in (-1, 1):
        s.put(block(beside(way, 6, 8.4), (-88, -9), (79, 82)), STEEL_EDGE).paint(block(beside(way, 8, 9), (-86, -12), (79, 82)) & every(9, 2), GROOVE)
    s.put(box(8.4, (-91, -85), (74, 88)), BLACK).put(side(4.6, (-93, 92), (-86, 92), (-84, 74), (-88, 48), (-93, 46)), BLACK)
    s.put(tube(5, (-92, -84), 82), GROOVE)
    s.paint((abs(X) > 3) & outline((-91, 70), (-88, 70), (-89.6, 52), (-91, 52)), GROOVE)
    return butt(s, -92, (45, 93)).wear([BLACK], BLACK_EDGE, 0.2, 173)


def trigger():
    s = Solid().put(side(1.8, (33, 62), (38, 62), (38.6, 56), (39.4, 50), (37, 49), (34.6, 56)), BLACK)
    return s.paint((Y > 37) & (Z < 60), BLACK_EDGE)


def charging_handle():
    s = Solid().put(box(2, (-8, 32), (85, 89)), GREY).put(box(8, (-11, -6), (87, 91)), BLACK).put(box(3, (-13, -10), (87, 91)), BLACK)
    for way in (-1, 1):
        s.put(block(beside(way, 4, 10), (-12, -7), (87, 91)), BLACK).paint(block(beside(way, 8, 10), (-12, -7), (87, 91)) & every(2, 1), BLACK_EDGE)
    return s


def reptile_grip():
    """Steep and narrow, with scales."""
    s = Solid().put(side(4.4, (4, 62), (23, 61), (20.6, 48), (17.4, 20), (0, 20), (4, 48)), POLY).put(side(3.4, (0, 62), (6, 62), (6, 54), (1, 57)), POLY)
    s.put(side(3, (18, 61), (25, 61), (21.6, 54), (18, 50)), POLY)
    scales = ((Z - 0.5 + (Y - 0.5)) % 4 < 1) | ((Z - 0.5 - (Y - 0.5)) % 4 < 1)
    s.paint((abs(X) > 3) & outline((6, 54), (18, 54), (15, 25), (3, 25)) & scales, POLY_LIGHT)
    return s.paint(side(5, (-1, 22), (18, 22), (18, 19), (-1, 19)), POLY_DARK)


def jukebox_magazine():
    """Eighteen, in pale plastic: a rib along each side, a window that shows copper, and a foot in the colour of 8.6."""
    s = Solid()
    s.put(side(4.8, (48.6, 72), (79.4, 72), (79.4, 38), (80.4, 22), (82.2, 7), (54.2, 3), (51.2, 20), (48.6, 38)), PALE)
    s.paint((abs(X) > 4) & outline((57, 46), (62, 46), (65, 9), (60, 9)), PALE_EDGE)
    s.paint((abs(X) > 4) & outline((69, 44), (74, 44), (76, 11), (71, 11)), PALE_DARK)
    s.paint((abs(X) > 4) & outline((70, 43), (73, 43), (75, 12), (72, 12)) & ((Z - Y * 0.12) % 5 < 2.4), COPPER)
    s.put(side(5.6, (83.2, 7.6), (83.8, 4), (52.6, -0.4), (52.8, 3.2)), VIOLET)
    return s.put(box(3.4, (50, 78), (69, 73)), 0).put(box(3, (50, 77), (67, 69)), BLACK)
