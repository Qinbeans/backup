"""The XRC: a tall green upper in one piece with its handguard, on a black lower. The handle is on its left and stays still
while it fires, and a short upright rail behind takes the stock."""
from common import *

REAR, END = -14, 170
STOCK, HANDLE, SELECTOR = (0, -20, BORE), (-8, 92, 88), (0, 18, 67)
HINGE = (-8, -20, BORE)
POINTS = dict(
    grip=GRIP, trigger=TRIGGER, sight=(0, 40, TOP), aim=(0, 40, SEEN), magazine=MAGAZINE, barrel=START, charging_handle=HANDLE,
    port=(9, 56, 81), stock=STOCK, left=(-8, 140, 80), right=(8, 140, 80), under=(0, 136, 71), support=(0, 136, 71),
    front_on_handguard=(0, END - 9, TOP), canted=(0, 8, TOP), magnifier=(0, 12, TOP), canted_front=(0, END - 22, TOP))


def body():
    s, main, edge, dark = Solid(), GREEN, GREEN_EDGE, GREEN_DARK
    s.put(box(8, (REAR, END), (73, 92)) & (abs(X) + (Z - 80) < 18.4), main).put(box(6.6, (86, END), (71, 73)), main)
    rail(s, (REAR, END), main, GROOVE)
    s.paint((abs(X) > 6) & box(9, (REAR, 86), (74, 75)), dark).paint((abs(X) > 7) & box(9, (REAR, END), (83, 84)), dark)
    port(s, main, edge)
    s.paint(block((-9, -6), (52, 97), (87, 89)), GROOVE)                             # the slot of the handle
    # Ahead of it the same piece goes on as the handguard.
    s.put(tube(6, (85, END + 1)), 0).put(box(3.6, (85, END + 1), (80, 91)), 0).paint(tube(7, (88, END - 1)), GROOVE)
    slots = (Y > 106) & ((Y - 106) % 17 < 12.5) & (Y < END - 6)
    s.put(slots & (abs(X) > 5) & (abs(Z - 79) < 1.7), 0).put(slots & (abs(X) < 1.7) & (Z < 75), 0)
    s.put(slots & (abs(X) > 5) & (Z > 86) & (Z < 89), 0).paint(slots & tube(7, (86, END - 1)), GROOVE)
    s.paint(box(9, (END - 1, END), (60, 94)), edge)
    s.put(cross(3, (-9, 9), 98, 77), STEEL).paint(cross(1.6, (-9, 9), 98, 77) & (abs(X) > 7.6), GROOVE)   # the one screw for the barrel
    well(s, BLACK, BLACK_EDGE, BLACK_DARK)
    for y in (53, 60, 67, 74):
        s.paint((abs(X) > 6) & outline((y, 66), (y + 2, 66), (y + 2, 52), (y, 52)), BLACK_DARK)
    pin(s, 4.5, 69, BLACK), pin(s, 80, 70, BLACK, 7.4)
    for way in (-1, 1):                                                             # the catch of the bolt, at the foot of the well
        s.put(block(beside(way, 2, 5), (41, 46), (49, 53)), STEEL_EDGE)
    s.put(box(5, (-14, 0), (60, 78)), BLACK).put(box(5.6, (-17, -13), (64, 91)), BLACK)
    s.put(box(3, (-19, -17), (64, 91)), BLACK).put(box(4, (-20, -18), (64, 91)), BLACK).put(box(5, (-21, -19), (64, 91)) & ((Z - 64.5) % 4 < 2), 0)
    return s.wear([main], edge, 0.16, 181).wear([BLACK], BLACK_EDGE, 0.2, 182)


def xrc_stock():
    """Folds, slides, and has a rest for the cheek that goes up and down."""
    s = clamp(Solid(), BLACK, STEEL_EDGE, -8)
    s.put(box(3.6, (-84, -24), (77, 88)), BLACK).paint((abs(X) > 3) & box(4, (-80, -34), (80, 83)) & every(9, 5), GROOVE)
    s.put(side(4.6, (-62, 90), (-66, 70), (-86, 56), (-90, 44), (-99, 44), (-99, 91)), BLACK).put(side(9, (-72, 73), (-88, 63), (-91, 73)), 0)
    s.put(box(5.2, (-92, -52), (87, 94)) & (abs(X) + (Z - 87) < 9.4), POLY).paint((abs(X) > 4) & box(6, (-90, -54), (88, 89)), POLY_LIGHT)
    for y in (-60, -84):
        s.put(cross(1.6, (-5.4, 5.4), y, 84), STEEL_EDGE)
    return butt(s, -99, (42, 93)).wear([BLACK], BLACK_EDGE, 0.2, 183)


def trigger(color, edge, is_straight):
    s = Solid()
    if is_straight:
        return s.put(side(1.8, (33, 62), (38, 62), (38, 49), (35, 49)), color).paint((Y > 37) & (Z < 60), edge)
    s.put(side(1.8, (33, 62), (38, 62), (37, 57), (37.5, 53), (40, 50), (38, 49.5), (34.6, 54)), color)
    return s.paint(outline((36, 62), (38, 62), (37, 57), (37.5, 53), (40, 50), (38.5, 50), (36, 54)), edge)


def xrc_trigger():
    return trigger(BLACK, BLACK_EDGE, False)


def straight_answer():
    return trigger(NICKEL_DARK, NICKEL, True)


def charging_handle():
    """A stout knob, far ahead, where the left hand is anyway."""
    _, y, z = HANDLE
    s = Solid().put(block((-9, -5), (y - 4, y + 4), (z - 1, z + 1)), STEEL).put(block((-11, -8), (y - 5, y + 5), (z - 3, z + 2)), BLACK)
    s.put(cross(2.6, (-19, -10), y, z - 0.5), BLACK)
    return s.paint(cross(2.6, (-19, -12), y, z - 0.5) & ((X - 0.5) % 2 < 1), BLACK_EDGE)


def xrc_magazine():
    """Twenty-two, in folded steel: two long hollows pressed into each side, bright where it rubs, and a flat plate below."""
    s = Solid()
    s.put(side(4.8, (48.6, 72), (79.4, 72), (79.4, 38), (81.4, 14), (83.8, -4), (55.8, -8), (52, 14), (48.6, 38)), GREEN)
    for y in (55, 67):
        s.paint((abs(X) > 4) & outline((y, 46), (y + 6, 46), (y + 11, -2), (y + 5, -2)), GREEN_DARK)
        s.paint((abs(X) > 4) & outline((y + 6, 46), (y + 7, 46), (y + 12, -2), (y + 11, -2)), GREEN_EDGE)
    s.paint((abs(X) > 4) & (Z > 44) & (Z < 46), STEEL)
    s.put(side(5.4, (84.8, -4.4), (85.2, -7.4), (54.2, -11.6), (54.4, -8.6)), STEEL).paint((Z < -4) & (abs(X) > 4.4), STEEL_EDGE)
    return s.put(box(3.4, (50, 78), (69, 73)), 0).put(box(3, (50, 77), (67, 69)), STEEL)
