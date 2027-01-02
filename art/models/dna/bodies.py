"""The bodies: the shared upper on two very different lower halves."""
from shared import *

HYNA_END, CANIS_END = 156, 176
AHEAD = 88                                                                           # how much further ahead the Canis has its grip

HYNA = points(HYNA_END, (0, 9, 41), (0, 35, 59), 40, 130, 132, stock=(0, -20, 80))
CANIS = points(CANIS_END, (0, 9 + AHEAD, 41), (0, 35 + AHEAD, 59), 84, 150, 158, cheek=(0, 2, TOP))


def hyna():
    """Brown and worn over black, on the lower of an AR-15. A short rail where that has its tube."""
    s = Solid()
    s.put(side(4.6, (-4, 74), (52, 74), (52, 60), (6, 60), (-2, 66)), BLACK)
    s.put(side(5.6, (49, 74), (74, 74), (75, 48), (49, 48)), BLACK).put(side(4.6, (72, 74), (79, 74), (79, 69), (74, 64)), BLACK)
    s.paint(box(6, (-14, 79), (73, 74)), BLACK_DARK).paint((abs(X) > 4) & box(6, (49, 76), (48, 49)), BLACK_EDGE)
    upper(s, HYNA_END, (104, 3), (104, 3), BROWN, BROWN_EDGE, BROWN_DARK)
    pin(s, 4.5, 69, BLACK), pin(s, 76, 71, BLACK)
    for y in (28, 37):
        s.paint(cross(1.1, (-6, 6), y, 66) & (abs(X) > 4), STEEL_EDGE)
    s.put(block((-7, -5), (45, 50), (60, 73)), BLACK).put(block((-7.6, -5), (44, 51), (67, 73)), BLACK_EDGE)     # its own bolt catch
    s.put(cross(2.8, (5, 6.6), 53, 61), BLACK_DARK).put(cross(1.8, (5, 7.6), 53, 61), STEEL_EDGE)               # the magazine's button
    for y, z in (((22, 50), (47, 49)), ((22, 24), (47, 60)), ((48, 50), (47, 60))):
        s.put(box(2, y, z), BLACK_DARK)
    for y in (55, 60, 65, 70):                                                      # grooves in front of the well
        s.paint((abs(X) > 5) & outline((y, 68), (y + 1.4, 68), (y + 0.4, 53), (y - 1, 53)), BLACK_DARK)
    # The plate at the back, with the short upright rail.
    s.put(box(6.6, (-17, -14), (70, 93)), BLACK).put(box(3, (-19, -17), (68, 92)), BLACK).put(box(4, (-20, -18), (68, 92)), BLACK)
    s.put(box(5, (-21, -19), (68, 92)) & ((Z - 68.5) % 4 < 2), 0)
    # The brown is worn off in spots, as if it were meant to be.
    spots = np.random.default_rng(7)
    for _ in range(46):
        y, z, r, way = spots.uniform(-8, 150), spots.uniform(77, 90), spots.uniform(0.9, 2.3), spots.choice((-1, 1))
        spot = (((Y - y) / 1.5) ** 2 + (Z - z) ** 2 < r * r) & (X * way > 6)
        s.v[np.broadcast_to(spot, s.v.shape) & (s.v == BROWN)] = BROWN_DARK
    return s.wear([BROWN, BROWN_DARK], BROWN_EDGE, 0.2, 21).wear([BLACK], BLACK_EDGE, 0.25, 22)


def canis():
    """Grey. All that is behind the hand on others is over the magazine and behind it."""
    s = Solid()
    # The chassis: around the magazine, back to the shoulder, and ahead to the hand.
    s.put(side(6.6, (-24, 76), (140, 76), (140, 70), (132, 62), (76, 62), (78, 46), (46, 46), (44, 58), (20, 58), (-12, 47), (-24, 45)), BLACK)
    s.put(side(9, (38, 68), (8, 68), (-14, 55), (-17, 55), (-17, 68)) & (abs(X) < 9), 0)                         # open behind the magazine
    s.paint((abs(X) > 5) & outline((-22, 73), (138, 73), (138, 72), (-22, 72)), BLACK_DARK)
    s.put(box(4.7, (50, 75), (44, 72)), 0).put(box(4.7, (50, 75), (70, 72)), BLACK_DARK)
    s.paint((abs(X) > 5) & box(7, (45, 79), (46, 48)), BLACK_EDGE)
    # Below there is only room ahead of the black half.
    upper(s, CANIS_END, (104, 4), (143, 2), WOLF, WOLF_EDGE, WOLF_DARK)
    # What closes it at the back, and the rubber for the shoulder.
    s.put(side(6.6, (-24, 94), (REAR, 94), (REAR, 70), (-24, 70)), BLACK)
    s.put(box(6.2, (-28, -24), (43, 97)), RUBBER).paint(box(7, (-28, -27), (43, 97)) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)
    for y, z in ((-10, 72), (84, 70), (134, 69)):
        pin(s, y, z, BLACK, 7)
    for way in (-1, 1):                                                             # both catches, on both sides, behind the magazine
        s.put(block(beside(way, 6, 8), (38, 43), (60, 73)), BLACK_EDGE).put(block(beside(way, 6, 8.6), (39, 42), (68, 73)), STEEL_EDGE)
        s.put(block(beside(way, 6, 8), (44, 48), (49, 57)), STEEL_EDGE)
    for y in (56, 63, 70):
        s.paint((abs(X) > 6) & outline((y - 3, 60), (y - 1, 60), (y + 2, 50), (y, 50)), BLACK_DARK)
    # A guard for a whole glove.
    guard = side(2.6, (108, 62), (108, 48), (111, 45), (134, 45), (139, 50), (139, 64)) & ~side(3, (110, 63), (110, 49), (112, 47), (133, 47), (137, 51), (137, 63))
    s.put(guard, BLACK)
    for y in (-2, 6, 14):                                                           # slanted cuts where the spring is
        s.paint((abs(X) > 5) & (abs(Y - y - (Z - 80)) < 1.1) & (Z > 76) & (Z < 85), WOLF_DARK)
    return s.wear([WOLF], WOLF_EDGE, 0.16, 31).wear([BLACK], BLACK_EDGE, 0.16, 32)
