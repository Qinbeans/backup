"""The four receivers. Each is the body of its gun: everything else goes on it, and at the same places."""
from voxels import *

PARK, PARK_EDGE, PARK_DARK = ink("#37393b"), ink("#63666a"), ink("#26282a")

POINTS = dict(
    grip=(0, 9, 41), trigger=(0, 35, 59), stock=(0, 0, 80), sight=(0, 40, RAIL), aim=(0, 8, LINE), magazine=(0, 62, 50),
    barrel=(0, 79, 80), handguard=(0, 79, 80), bolt=(4, 54, 81), charging_handle=(0, 0, 88), port=(7, 54, 81),
    canted=(0, 9, RAIL), magnifier=(0, 12, RAIL))


def upper(s, main, edge, dark):
    """A tube with a rail on top, and the port on its right."""
    s.put(tube(6.6, (0, 79)), main).put(box(5, (0, 79), (74, 88)), main).put(box(4, (1, 79), (86, 89)), main)
    s.put(tube(7.6, (74, 79)), main).put(box(5.4, (68, 79), (69, 76)), main)        # the ring that the barrel goes into
    s.rail((2, 79), main)


def port(s, main, edge):
    s.put(block((3, 9), (42, 67), (77, 85)), 0).paint(block((2, 3), (41, 68), (76, 86)), GROOVE)
    s.put(block((5, 7.6), (42, 67), (74, 77)), STEEL_DARK).paint(block((6, 7.6), (52, 57), (74, 76)), STEEL_EDGE)   # its lid, open
    s.put(block((5, 9), (34, 41), (76, 85)) & (X < 5 + (Y - 33) * 0.55), main).paint(block((6, 9), (39, 41), (76, 85)), edge)   # throws the brass clear


def forward_assist(s, main, edge):
    s.put(tube(3, (22, 34), 80.5, 8.2), main).put(tube(2.4, (18, 23), 80.5, 8.2), STEEL_EDGE).paint(tube(3, (22, 23), 80.5, 8.2), edge)


def lower(s, main, edge, dark, wide=5.4):
    s.put(side(4.5, (0, 74), (52, 74), (52, 60), (6, 60), (0, 64)), main)
    s.put(side(wide, (49, 74), (74, 74), (75, 48), (49, 48)), main).put(side(4.5, (72, 74), (79, 74), (79, 69), (74, 64)), main)
    s.put(side(5, (-4, 70), (3, 66), (3, 74), (-4, 74)), main).put(tube(7.4, (-4, 0)), main)                       # the ring at the back
    s.paint(box(6, (0, 79), (73, 74)), dark)                                        # where the two halves meet
    s.paint((abs(X) > 4) & box(wide, (50, 75), (48, 49)), edge)
    # The tube that the stock slides on.
    s.put(tube(5.8, (-72, -4)), STEEL_DARK).put(tube(7, (-10, -5)), STEEL).paint(tube(7, (-10, -5)) & around(8, 0.3), GROOVE)
    s.paint(tube(6, (-73, -71)), STEEL_EDGE)
    for y, z in ((4.5, 69), (76, 71)):                                              # the pins that hold it together
        s.put(cross(2.4, (-6, 6), y, z), main).paint(cross(1.5, (-6, 6), y, z) & (abs(X) > 5), STEEL_EDGE)
    for y in (28, 37):
        s.paint(cross(1.1, (-6, 6), y, 66) & (abs(X) > 4), STEEL_EDGE)
    # Left: the catch for the bolt. Right: the button for the magazine.
    s.put(block((-6.8, -5), (46, 50), (60, 73)), STEEL).put(block((-7.6, -5), (44, 51), (66, 73)), STEEL_EDGE)
    s.put(block((wide - 1, wide + 1), (48, 58), (55, 57)), main)                     # a ledge under it
    s.put(cross(2.8, (wide - 1, wide + 0.6), 53, 61), dark).put(cross(1.8, (wide - 1, wide + 1.6), 53, 61), STEEL_EDGE)


def trigger_guard(s, color):
    for y, z in (((22, 50), (47, 49)), ((22, 24), (47, 60)), ((48, 50), (47, 60))):
        s.put(box(2, y, z), color)


SELECTOR = (0, 18, 67)


def selector(is_both):
    """A piece of its own, as it turns. It points ahead when it is safe."""
    s = Solid().put(cross(2.4, (-7, 6), 18, 67), STEEL).put(block((-8, -6), (17, 27), (66, 68)), STEEL_EDGE)
    s.paint(block((-8, -6), (25, 27), (66, 68)), GREY)
    return s.put(block((6, 8), (17, 25), (66, 68)), STEEL_EDGE) if is_both else s


def mk4():
    """Plain and black, straight from the forge."""
    s, main, edge, dark = Solid(), STEEL, STEEL_EDGE, STEEL_DARK
    upper(s, main, edge, dark), port(s, main, edge), forward_assist(s, main, edge)
    lower(s, main, edge, dark), trigger_guard(s, STEEL_DARK)
    s.paint(block((-6, -5), (54, 71), (58, 69)), dark)                              # where the writing would be
    for z in (60, 63, 66):
        s.paint(block((-6, -5), (56, 69 - (z - 60)), (z, z + 1)), GREY)
    return s.wear([main], edge, 0.16, 4)


def mk16():
    """Older and greyer, carried by many before."""
    s, main, edge, dark = Solid(), PARK, PARK_EDGE, PARK_DARK
    upper(s, main, edge, dark), port(s, main, edge), forward_assist(s, main, edge)
    lower(s, main, edge, dark), trigger_guard(s, PARK_DARK)
    s.put(cross(3.4, (-6, 6), 76, 70), main).paint(cross(1.5, (-6, 6), 76, 70) & (abs(X) > 5), BRIGHT)              # thicker around the pins
    s.paint((abs(X) > 5) & (((Y - 63) / 9) ** 2 + ((Z - 55) / 4) ** 2 < 1), edge)   # worn by hands
    return s.wear([main, dark], edge, 0.42, 16).wear([edge], BRIGHT, 0.1, 17)


def novacain():
    """Cut from a block: sharp planes, a wide mouth for the magazine, and a large guard in one piece with it."""
    s, main, edge, dark = Solid(), GREEN, GREEN_EDGE, GREEN_DARK
    upper(s, main, edge, dark)
    s.put(box(6.4, (0, 79), (75, 85)), main).paint((abs(X) > 5) & box(7, (0, 79), (84, 85)), edge)
    for y in (10, 18, 26):                                                          # slanted cuts
        s.paint((abs(X) > 5) & (abs(Y - y - (Z - 80)) < 1.2) & (Z > 76) & (Z < 83), dark)
    port(s, main, edge), lower(s, main, edge, dark, 6)
    for z in range(46, 54):                                                         # the mouth
        out = (54 - z) * 0.34
        s.put((abs(X) < 5.6 + out) & (Y > 49 - out) & (Y < 75 + out) & (Z > z) & (Z < z + 1), main)
    s.paint(box(10, (44, 80), (46, 47)), edge).put(box(4.4, (50, 74), (46, 48)), GROOVE)
    s.put(side(2.6, (21, 60), (24, 60), (27, 48), (44, 46), (48, 50), (50, 47), (45, 43), (25, 45)), main)
    for y in (56, 62, 68):
        s.paint((abs(X) > 5) & (abs(Y - y + (Z - 62) * 0.5) < 1.1) & (Z > 56) & (Z < 70), dark)
    s.paint((abs(X) > 3) & outline((8, 72), (44, 72), (40, 70), (12, 70)), dark)
    s.put(block((5, 7), (45, 49), (64, 72)), STEEL_EDGE)                            # lets the bolt go from the right too
    return s.wear([main], edge, 0.15, 7)


def giselle():
    """Sand, with black levers. The one for the bolt is large."""
    s, main, edge, dark = Solid(), SAND, SAND_EDGE, SAND_DARK
    upper(s, main, edge, dark), port(s, main, edge), forward_assist(s, main, edge)
    lower(s, main, edge, dark), trigger_guard(s, SAND)
    s.put(block((-8, -5), (42, 52), (66, 74)), STEEL).paint(block((-8, -7), (42, 52), (70, 71)), STEEL_EDGE)
    diamond = abs(Y - 62) + abs(Z - 61) * 1.3
    s.paint((abs(X) > 5) & (X < 0) & (diamond < 9) & (diamond > 6.5), dark)
    return s.wear([main], edge, 0.15, 9)


RECEIVERS = {"novacain": novacain, "giselle": giselle, "mk4": mk4, "mk16": mk16}
