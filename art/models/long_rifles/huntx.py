"""The HUNTX: one long square tube with a rail on it, a bolt with a big knob, and all else below and behind. There is no
handguard of its own: the tube goes on around the barrel."""
from shared import *

REAR, END = -24, 196
STOCK, MAGAZINE, ROUND = (0, -24, 72), (0, 66, 54), (0, 48, 73)
SELECTOR, BOLT, KNOB = (0, 18, 66), (0, 12, BORE), (19.5, 10, 69)
POINTS = dict(
    grip=GRIP, trigger=TRIGGER, sight=(0, 40, TOP), aim=(0, 40, SEEN), magazine=MAGAZINE, barrel=START, bolt=BOLT, port=(9, 60, 82),
    stock=STOCK, left=(-9, 150, 80), right=(9, 150, 80), under=(0, 140, 69), support=(0, 140, 69), front_on_handguard=(0, END - 9, TOP),
    canted=(0, 99, TOP), magnifier=(0, 12, TOP), canted_front=(0, END - 22, TOP))


def body():
    s, main, edge, dark = Solid(), OLIVE, OLIVE_EDGE, OLIVE_DARK
    s.put(box(8.6, (REAR, END), (69, 92)) & (abs(X) + abs(Z - 80.5) < 16.4), main)
    rail(s, (REAR, END), main, GROOVE)
    s.put(tube(5, (REAR - 1, 84)), 0).put(tube(7.2, (84, END + 1)), 0).paint(tube(8, (84, END - 1)), GROOVE)
    # Around the barrel it is full of holes: long ones at the sides and below, round ones between.
    long = (Y > 112) & ((Y - 112) % 26 < 20) & (Y < END - 6)
    s.put(long & (abs(X) > 5) & (abs(Z - 80) < 2.4), 0).put(long & (abs(X) < 2.4) & (Z < 75), 0)
    for y in range(109, END - 4, 13):
        s.put((abs(X) > 3) & ((Y - y) ** 2 + (Z - 88.5) ** 2 < 5.5), 0).put((abs(X) > 3) & ((Y - y) ** 2 + (Z - 72.5) ** 2 < 5), 0)
    s.paint(long & tube(8.2, (84, END - 1)), GROOVE)
    s.paint(box(10, (END - 1, END), (60, 94)), edge).paint((abs(X) > 7) & box(10, (100, 101), (68, 93)), dark)
    for y in (90, 96):                                                              # the two screws that let the barrel go
        s.paint(cross(1.9, (6, 10), y, 76), STEEL_EDGE).paint(cross(0.9, (6, 10), y, 76), GROOVE)
    # The port, and behind it the way that the handle of the bolt takes: up, and back out of the tube.
    s.put(block((3, 10), (42, 82), (76, 88)), 0).paint(box(6, (40, 84), (70, 90)) & (X > 0) & (X < 4), GROOVE)
    s.put(block((3, 10), (REAR - 1, 17), (80, 87)), 0).put(block((3, 10), (7, 17), (70, 82)), 0)
    s.paint(block((5, 10), (41, 83), (88, 89)) | block((5, 10), (41, 83), (75, 76)), edge)
    s.paint((abs(X) > 7) & (X < 0) & outline((8, 84), (78, 84), (74, 77), (12, 77)) & ~outline((10, 83), (76, 83), (73, 78), (13, 78)), dark)
    # What is below: the hand's part, the guard, and the well.
    s.put(side(5.4, (REAR, 70), (50, 70), (50, 59), (6, 59), (-4, 64), (REAR, 64)), main)
    s.put(side(7, (44, 71), (90, 71), (96, 69), (88, 60), (88, 52), (44, 52)), main).put(box(5.4, (47, 85), (46, 74)), 0)
    s.paint(box(8, (43, 90), (52, 53)), edge)
    for y in (54, 64, 74):
        s.paint((abs(X) > 6) & outline((y, 66), (y + 6, 66), (y + 4, 56), (y - 2, 56)), dark)
    for y, z in (((21, 47), (46, 48)), ((21, 23), (46, 60)), ((44, 47), (46, 54))):
        s.put(box(2.6, y, z), main)
    s.put(box(2.4, (40, 46), (47, 56)), BLACK).paint(box(3, (40, 42), (47, 56)), BLACK_EDGE)       # lets the magazine go, from both sides
    for y in (-14, 4, 28):
        s.paint(cross(1.5, (-7, 7), y, 65) & (abs(X) > 4), STEEL_EDGE)
    # Half of the hinge.
    s.put(box(6, (REAR - 2, REAR), (61, 78)), BLACK).put(box(9, (REAR - 3, REAR + 1), (75, 86)) & tube(5, (REAR - 4, REAR + 2)), 0)
    return s.wear([main], edge, 0.18, 81).wear([BLACK], BLACK_EDGE, 0.2, 82)


def selector():
    s, (_, y, z) = Solid(), SELECTOR
    for way in (-1, 1):
        s.put(cross(2.4, beside(way, 5, 6.8), y, z), BLACK_EDGE).put(block(beside(way, 5.4, 7.2), (y, y + 9), (z - 1, z + 2)), BLACK_EDGE)
        s.paint(block(beside(way, 6, 8), (y + 5, y + 9), (z - 1, z + 2)) & every(2, 1), STEEL_EDGE)
    return s


def bolt(main, edge, dark, knob, knob_edge, r, cut):
    """Shut, its handle hangs down to the right of the trigger."""
    s = Solid().put(tube(4.4, (-22, 80)), main).paint(tube(5, (76, 80)), dark).put(tube(4.8, (-26, -20)), BLACK_EDGE)
    s.paint(tube(1.6, (-27, -25)), SPICY)                                            # out when it is ready to fire
    cut(s, main, edge, dark)
    x1, _, z1 = KNOB
    for i in range(41):                                                             # the handle, thinner towards the knob
        t = i / 40
        s.put(ball(2.6 - 0.7 * t, 4 + (x1 - 5) * t, 12 - 2 * t, 79 + (z1 + 1 - 79) * t), main)
    s.put(ball(r, *KNOB), knob).paint(ball(r + 1, *KNOB) & (Z > z1 + r * 0.55), knob_edge)
    return s


def huntx_bolt():
    def cut(s, main, edge, dark):
        s.paint(tube(5, (20, 76)) & (Z > BORE + 2.6), edge)
    return bolt(GREY, BRIGHT, STEEL, BLACK, BLACK_EDGE, 4.2, cut)


def greased_bolt():
    """Wound with flutes and polished, with a knob as large as a plum."""
    def cut(s, main, edge, dark):
        flute = np.sin(3 * (np.arctan2(Z - BORE, X + 0.0) + Y * 0.12))
        s.paint(tube(5, (-16, 74)) & (flute > 0.45), dark).paint(tube(5, (-16, 74)) & (flute < -0.86), edge)
    return bolt(NICKEL_DARK, NICKEL, STEEL_EDGE, SPICY, ink("#c8503c"), 5, cut)


def huntx_trigger():
    """Curved, on a block that comes out as a whole."""
    s = Solid().put(side(2, (32, 62), (38, 62), (36.6, 57), (37, 53), (40, 49), (38, 48.4), (34.4, 53)), STEEL_EDGE)
    return s.paint(outline((36, 62), (38, 62), (36.6, 57), (37, 53), (40, 49), (38.6, 49), (35.6, 54)), GREY)


def tuba_stage_trigger():
    """Two stages: a straight shoe with holes, in brass."""
    s = Solid().put(side(2, (32, 62), (37, 62), (38, 48), (35.6, 48), (34, 56)), BRASS).paint((Y > 36) & (Z < 61), ink("#d0ac60"))
    for z in (52, 56):
        s.paint(cross(1, (-3, 3), 35.8, z), GROOVE)
    return s


def hinge(s, color, dark):
    s.put(box(6, (-33, -26), (61, 78)), color).put(((X + 6) ** 2 + (Y + 26) ** 2 < 8) & (Z > 60) & (Z < 79), dark)
    return s.put(cross(1.8, (5, 7), -29.5, 70), dark)


def rest(s, y, color, edge):
    """For the cheek, on two posts. The bolt goes back in front of it."""
    s.put(box(5.6, y, (86, 97)) & (abs(X) * 0.7 + (Z - 86) < 12.6), color).paint(box(6, y, (86, 87)), edge)
    for at in (y[0] + 8, y[1] - 8):
        s.put(box(1.6, (at - 2, at + 2), (68, 88)), STEEL_EDGE)
    return s


def huntx_stock():
    """A frame that folds to the left, with everything on it that can be set."""
    s = hinge(Solid(), BLACK, STEEL_EDGE)
    s.put(side(4.6, (-32, 77), (-104, 77), (-104, 66), (-32, 63)), OLIVE).put(side(4.6, (-84, 68), (-104, 68), (-104, 46), (-96, 46)), OLIVE)
    s.put(side(3.6, (-70, 66), (-78, 66), (-94, 49), (-98, 44), (-88, 44)), OLIVE).put(side(9, (-80, 64), (-90, 64), (-94, 55)), 0)
    for y in (-44, -56, -68):
        s.put(cross(3, (-6, 6), y, 70.4), 0)
    rest(s, (-98, -60), POLY, POLY_LIGHT)
    s.put(cross(3, (4, 7), -90, 73), STEEL_EDGE).put(box(4.6, (-106, -103), (44, 92)), BLACK).put(box(2.4, (-96, -84), (41, 45)), BLACK)
    return butt(s, -106, (40, 94)).wear([OLIVE], OLIVE_EDGE, 0.18, 83)


def huntx_fixed_stock():
    """Does not fold and has nothing to set, so there is nothing to carry either."""
    s = Solid().put(box(6, (-33, -26), (61, 78)), BLACK)
    s.put(side(3.6, (-32, 77), (-104, 78), (-104, 70), (-32, 66)), BLACK).put(side(3, (-32, 68), (-40, 68), (-104, 50), (-104, 43), (-32, 62)), BLACK)
    s.put(box(4.4, (-98, -62), (77, 95)) & (abs(X) * 0.7 + (Z - 85) < 11.6), RUBBER).put(box(4, (-107, -103), (43, 90)), BLACK)
    return butt(s, -106, (42, 92), 4.6).wear([BLACK], BLACK_EDGE, 0.24, 84)


def magazine():
    """Ten, and a plain steel box."""
    s = Solid().put(side(5, (47.6, 74), (84.4, 74), (84.4, 30), (47.6, 27)), STEEL_EDGE)
    s.paint((abs(X) > 4) & outline((52, 48), (80, 48), (80, 34), (52, 32)) & ~outline((54, 46.5), (78, 46.5), (78, 35.5), (54, 33.5)), STEEL)
    s.put(side(5.8, (86, 30.6), (86, 27), (46, 24), (46, 27.6)), BLACK)
    return s.put(box(3.4, (49, 83), (71, 75)), 0).put(box(3, (49, 82), (69, 71)), OLIVE).wear([STEEL_EDGE], GREY, 0.3, 85)


def cartridge():
    s = Solid().put(tube(2.4, (48, 65), 73), BRASS).put(tube(1.7, (64, 68), 73), BRASS).put(tube(1.3, (68, 75), 73), COPPER)
    return s.paint(tube(3, (48, 49), 73), COPPER)
