"""What the left hand holds. Each has places for a torch, for a grip under it, and for a front sight on its rail.
They end a little before the ends of the real ones, so that no barrel ends inside of one."""
from slots import slots
from voxels import *

A2, A2_DARK, A2_LIGHT = ink("#2a2a2b"), ink("#1c1c1d"), ink("#3d3d3f")
START = (0, 79, BORE)


def hollow(s, end, r=5.6):
    return s.put(tube(r, (78, end + 1)), 0).put(box(2, (78, end + 1), (84, 90)), 0).paint(tube(r + 1, (80, end - 1)), GROOVE)


def side_rail(s, way, y, color):
    s.put(block(beside(way, 7, 10), y, (77, 83)), color).put(block(beside(way, 10, 12), y, (76, 84)), color)
    s.put(block(beside(way, 11, 12), y, (76, 84)) & every(4, 2), 0)


def rail_below(s, y, z, color):
    s.put(box(3, y, (z + 2, 76)), color).put(box(4, y, (z, z + 2)), color).put(box(4, y, (z, z + 1)) & every(4, 2), 0)


def mk4():
    """Four rails around a short barrel."""
    s, end = Solid(), 150
    s.put(box(7.6, (84, end), (72, 88)) & (abs(X) + abs(Z - BORE) < 13), STEEL).put(tube(9.4, (79, 84)), STEEL_DARK).paint(tube(10, (81, 82)), STEEL_EDGE)
    s.put(box(3, (82, end), (86, 90)), STEEL).rail((82, end), STEEL)
    side_rail(s, 1, (86, end), STEEL), side_rail(s, -1, (86, end), STEEL), rail_below(s, (86, end), 68, STEEL)
    for y in range(90, end - 6, 9):                                                 # holes for the heat, between the rails
        s.put((abs(X) > 4) & (((Y - y - 2.5) ** 2 + (abs(Z - BORE) - 6) ** 2) < 5) & (abs(X) < 8), 0)
    return hollow(s, end).wear([STEEL], STEEL_EDGE, 0.12, 41), dict(
        left=(-12, 120, 80), under=(0, 122, 68), support=(0, 122, 68), front_on_handguard=(0, 141, RAIL),
        canted_front=(0, 128, RAIL))


def mk16():
    """Two halves of ribbed plastic, and short rails that somebody screwed on."""
    s, end = Solid(), 197
    for y in range(84, end):
        r, is_rib = 10.4 - 1.6 * (y - 84) / (end - 84), (y - 84) % 6 < 4
        s.put(tube(r if is_rib else r - 0.9, (y, y + 1)), A2 if is_rib else A2_DARK)
    s.paint((abs(X) < 1), A2_DARK).paint((abs(X) > 3) & (Z > 87) & every(6, 1, 1), A2_LIGHT)
    s.put(tube(9.6, (79, 84)), STEEL).paint(tube(10, (81, 82)), STEEL_EDGE).put(tube(8.8, (end - 2, end)), STEEL_DARK)
    for y in range(92, end - 34, 12):
        s.put(box(4.5, (y, y + 5), (60, 100)) & (abs(X) > 1.5) & (abs(Z - BORE) > 6), 0)
    s.put(box(3, (168, 194), (86, 90)), STEEL_DARK).rail((168, 194), STEEL_DARK)
    side_rail(s, -1, (120, 148), STEEL_DARK), rail_below(s, (112, 150), 67, STEEL_DARK)
    return hollow(s, end), dict(left=(-12, 134, 80), under=(0, 131, 67), support=(0, 131, 67), front_on_handguard=(0, 184, RAIL),
                               canted_front=(0, 172, RAIL))


def slotted(end, kind, count, main, edge, dark, is_round):
    """Slim and long, held only at its rear end, with so many slots of a kind in each row."""
    s = Solid()
    if is_round:
        s.put(tube(8.4, (79, end)) & (abs(X) < 7.4), main)
    else:
        s.put((abs(X) + abs(Z - BORE) < 11.4) & box(7.6, (79, end), (72, 88)), main)
    s.rail((79, end), main)
    row = lambda off: slots(kind, 97, count, off)
    s.put(row(Z - BORE) & (abs(X) > 5), 0).put(row(X) & (Z < 76), 0)                # to the sides, below, and slanted
    s.put(row(abs(X) + Z - BORE) & (abs(X) > 3.4) & (Z < 77), 0)
    hollow(s, end, 5.4).paint(tube(6.4, (97, end - 1)), GROOVE)
    s.paint(box(9, (79, 81), (60, 90)), dark).paint(box(9, (end - 1, end), (60, 90)), edge)
    for y in (84, 90):                                                              # the screws of its clamp
        s.paint(cross(1.2, (-9, 9), y, 74), STEEL_EDGE)
    return s, dict(left=(-7 if is_round else -8, 142, 80), support=(0, 140, 72), under=(0, 140, 72), front_on_handguard=(0, end - 10, RAIL),
                   canted_front=(0, end - 23, RAIL))


def novacain():
    s, points = slotted(196, "keymood", 11, GREEN, GREEN_EDGE, GREEN_DARK, False)
    s.put((Z < 78) & (Y > 188) & (Y - 188 > (Z - 68) * 0.8), 0)                      # cut back under the muzzle
    return s.wear([GREEN], GREEN_EDGE, 0.14, 71), points


def giselle():
    s, points = slotted(200, "em_lock", 6, SAND, SAND_EDGE, SAND_DARK, True)
    for way in (-1, 1):                                                             # ears that keep it from turning
        s.put(block(beside(way, 5, 8), (79, 86), (77, 83)), SAND)
    return s.wear([SAND], SAND_EDGE, 0.14, 91), points


HANDGUARDS = {"mk4": mk4, "mk16": mk16, "novacain": novacain, "giselle": giselle}
