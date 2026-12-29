"""The Thunderstorm: a short AK turned inside out. The magazine and the bolt are behind the grip, a handle with the sights runs
along the top, and in front there is a grip or a silencer for the other hand."""
from shared import *

BUTT, REAR, FRONT, BARE = -84, -80, 22, 112
GRIP, TRIGGER, BOLT, LEVER = (0, 18, 42), (0, 44, 60), (5, -20, 82), (6, -52, 72)
MAGAZINE, ROUND, GUARD = (0, 4, 62), (0, -21, 66), (0, 92, BORE)
SIGHTS = 106
POINTS = dict(
    grip=GRIP, trigger=TRIGGER, magazine=MAGAZINE, handguard=GUARD, port=(8, -20, 82), scope=(-8, 44, 78), aim=(0, 6, SIGHTS))


def body():
    s = Solid()
    s.put(box(5.8, (REAR, 12), (62, 80)), BLUED).put(box(6.2, (4, FRONT), (62, 87)), BLUED)
    s.put(capsule(5.8, 78, 84.4, (REAR, 5)) & (Z > 78), BLUED).paint(box(7, (REAR, 4), (79, 80)), BLUED_DARK)
    for y in range(-70, -40, 9):                                                    # ribs across the cover
        s.paint((abs(Y - y) < 1) & (Z > 84), BLUED_EDGE)
    s.put(block((3, 9), (-38, 2), (77, 87)), 0).paint(block((2, 3), (-40, 3), (76, 88)), GROOVE)
    s.put(block((3, 9), (-64, -38), (79, 83)), 0).paint(block((2, 3), (-66, -38), (78, 84)), GROOVE)
    s.paint((abs(X) > 5) & outline((-20, 74), (2, 74), (0, 66), (-18, 66)), BLUED_DARK)
    pins(s, (-70, 68), (-34, 67), (-46, 66), (12, 72))
    # What goes against the shoulder is right behind the receiver.
    s.put(box(5.4, (BUTT, REAR), (52, 90)), RUBBER).paint(box(6, (BUTT, BUTT + 1), (52, 90)) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)
    s.put(side(4.4, (REAR, 63), (-52, 63), (-70, 53), (REAR, 53)), POLY)
    s.put(box(6.2, (-25, 7), (60, 64)), BLUED).put(box(5, (-21, 5), (58, 66)), 0)
    # Below the barrel: grip, trigger and their guard are one part.
    s.put(side(5.4, (6, 63), (6, 56), (32, 56), (34, 60), (72, 60), (86, 68), (86, 72), (FRONT, 74), (FRONT, 63)), POLY)
    s.put(side(4.4, (11, 58), (32, 58), (30, 48), (27, 24), (12, 25), (11, 46)), POLY).put(side(4.8, (11, 27), (28, 26), (27, 22.5), (11, 23.5)), POLY_DARK)
    for z in range(29, 54, 3):
        s.paint((abs(X) > 3) & (abs(Z - z) < 1) & outline((14, 56), (27, 56), (23, 26), (14, 26)), POLY_LIGHT)
    s.put(box(2, (30, 64), (45, 47)), POLY).put(side(2, (62, 45), (66, 45), (70, 61), (66, 61)), POLY)
    # The barrel, the gas tube over it, and what holds both in front.
    s.put(tube(3.6, (FRONT - 2, BARE)), BLUED).put(tube(3.4, (FRONT - 2, 78), 89), BLUED).put(box(4.6, (74, 86), (74, 93)), BLUED)
    s.put(side(5.6, (FRONT, 70), (76, 70), (76, 77), (FRONT, 77)), POLY).paint((abs(X) > 5) & every(8, 3) & (Y > 30) & (Y < 74) & (Z > 71) & (Z < 76), POLY_DARK)
    s.put(tube(2, (BARE - 5, BARE + 1)), 0).paint(tube(3, (BARE - 1, BARE)), GROOVE)
    # The handle: a hollow bar on two legs. One looks through a ring behind, and at a post in front.
    s.put(side(3.6, (-2, 86), (12, 86), (14, 97), (4, 97)), BLUED).put(side(3.6, (74, 90), (86, 90), (82, 97), (68, 97)), BLUED)
    s.put(box(4.4, (0, 84), (96, 101)), BLUED).paint((abs(X) > 3) & (Y > 16) & (Y < 70) & (Z > 97) & (Z < 99), BLUED_DARK)
    side_rail(s, (26, 62), (74, 82), -6.2)
    s.put(box(4.4, (3, 8), (100, 111)), BLUED).put((X ** 2 + (Z - SIGHTS) ** 2 < 4.6) & (Y > 2) & (Y < 9), 0)
    s.put(cross(3, (-8, -4), 6, 104) & (X < -4.4), BLUED_EDGE)                      # its knob, for 50 to 200 m
    s.put(box(4.4, (76, 81), (100, 108)), BLUED).put(box(3, (75, 82), (101, 109)), 0).put(box(1, (77, 80), (100, SIGHTS)), BLUED_DARK)
    s.paint(box(1, (77, 78), (SIGHTS - 1, SIGHTS)), WHITE)
    return s.wear([BLUED], BLUED_EDGE, 0.14, 97)


def lever():
    s, (_, y, z) = Solid(), LEVER
    s.put(side(20, (y - 2, z - 3), (y + 4, z + 3), (y + 33, z + 11), (y + 33, z + 7), (y + 8, z - 3)) & (X > 6) & (X < 7.2), BLUED_EDGE)
    s.put(cross(3.4, (5.6, 7.6), y, z), BLUED_EDGE).paint(cross(1.4, (6, 8), y, z), BLUED_DARK)
    return s.put(block((6, 8.6), (y + 28, y + 33), (z + 7, z + 10)), BLUED_EDGE)


def bolt():
    s = Solid().put(block((3, 5.2), (-38, 2), (77, 87)), GREY).paint(block((4, 5.2), (-38, 2), (85, 87)), BRIGHT)
    s.paint(block((3, 6), (-14, -12), (77, 87)), STEEL)
    s.put(block((5, 12), (-8, -3), (79, 83)), BLUED_EDGE).put(block((11, 14), (-9, -2), (78, 84)), GREY)
    return s.paint(block((13, 14), (-9, -2), (78, 84)), BRIGHT)


def sleeve_grip():
    """A sleeve over the muzzle with an upright grip under it. It comes off for the silencer."""
    s = Solid().put(tube(6, (92, 138)), BLUED).put(tube(6.6, (92, 96)), BLUED).put(tube(3.7, (91, BARE)), 0).put(tube(2.6, (BARE - 1, 139)), 0)
    for y in range(118, 134, 5):
        s.put((abs(X) > 4) & (Y > y) & (Y < y + 3) & (abs(Z - BORE) < 1.6), 0)
    s.paint(tube(7, (136, 138)), BLUED_EDGE)
    s.put(side(4, (97, 76), (117, 76), (116, 68), (114, 36), (100, 36), (99, 68)), POLY).put(side(4.6, (99, 37), (115, 37), (114, 33), (100, 33)), POLY_DARK)
    for z in range(40, 66, 5):
        s.paint((abs(Z - z) < 1.2) & (Z < 68), POLY_LIGHT)
    return s.wear([BLUED], BLUED_EDGE, 0.12, 98), dict(support=(0, 107, 52), exit=(0, 138, BORE))


def thunderstorm_can():
    """The other hand goes around it, so it has a coat of rubber."""
    s = Solid().put(tube(7.6, (92, 204)), BLUED).put(tube(3.7, (91, BARE)), 0).put(tube(2.4, (198, 205)), 0).paint(tube(3.6, (203, 204)), GROOVE)
    s.put(tube(8.4, (98, 156)), RUBBER).put(tube(3.7, (91, BARE)), 0).paint(tube(9, (100, 154)) & every(6, 2), RUBBER_EDGE)
    s.paint(tube(8, (201, 204)) | tube(8, (92, 94)), BLUED_EDGE)
    return s.wear([BLUED], BLUED_EDGE, 0.08, 99), dict(support=(0, 124, 71.6), exit=(0, 204, BORE))


def magazine():
    return box_magazine((-21, 5), 66, 13, 3, BLUED, BLUED_EDGE, BLUED_DARK)
