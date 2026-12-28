"""Barrels. Each brings its gas block, and with it how gently the rifle works.

Where the block is one with the front sight, it only goes up to the height of the rail here: the rest
comes with the sights, so that it can be taken off."""
from voxels import *

STAINLESS, STAINLESS_EDGE = ink("#7c7f80"), ink("#989b9c")
GOLD, GOLD_DARK = ink("#c79a3a"), ink("#94702a")


def barrel(end, gas, color, edge, thick=3.7, thin=3.2):
    s = Solid()
    s.put(tube(5, (76, 92)), color).put(tube(thin, (92, gas + 4)), color).put(tube(thick, (gas, end - 5)), color).put(tube(2.6, (end - 6, end)), color)
    s.paint(tube(2.6, (end - 5, end)) & every(2, 1), STEEL_DARK)
    s.paint((abs(X) < 1.2) & (Z > BORE + 2) & (Y > 92) & (Y < end - 5), edge)
    s.put(tube(1.3, (79, gas + 6), 88), GREY)                                       # the gas tube
    s.put(tube(1.3, (end - 3, end + 1)), 0).paint(tube(2, (end - 4, end - 3)), GROOVE)
    return s


def low_block(s, y):
    s.put(tube(4.9, (y, y + 9)), STEEL_DARK).put(box(2.4, (y, y + 9), (83, 90)), STEEL_DARK)
    return s.paint((abs(X) > 3) & tube(5, (y + 3, y + 5)), STEEL_EDGE)


def tower(s, y):
    s.put(tube(5, (y, y + 3)) | tube(5, (y + 9, y + 12)), STEEL)
    s.put(side(2, (y, 80), (y + 12, 80), (y + 10, RAIL), (y + 1, RAIL)), STEEL)
    s.put(side(9, (y + 3.5, 85), (y + 8.5, 85), (y + 7, 88), (y + 4, 88)), 0)
    s.put(box(3, (y + 1, y + 10), (90, RAIL)), STEEL).paint(box(3, (y, y + 11), (91, RAIL)), STEEL_EDGE)
    return s.put(box(1.6, (y + 3, y + 9), (72, 77)), STEEL)                         # for a sling


def mk4():
    s = tower(barrel(220, 151, STEEL_DARK, STEEL), 151)
    s.put(tube(9, (176, 184)) & ~tube(3.1, (176, 184)), 0).paint(tube(3.2, (176, 184)), STEEL)                      # the step in it
    return s, 220, dict(front_on_barrel=(0, 156, RAIL))


def mk16():
    return tower(barrel(276, 198, STEEL, STEEL_EDGE), 198), 276, dict(front_on_barrel=(0, 203, RAIL))


def novacain():
    return low_block(barrel(212, 174, STAINLESS, STAINLESS_EDGE, 4, 4), 174), 212, {}


def giselle():
    return low_block(barrel(235, 184, STEEL_DARK, STEEL, 3.8, 3.5), 184), 235, {}


def faxxon_stub():
    """Short, and wound with flutes."""
    s = barrel(200, 151, STEEL_DARK, STEEL_DARK, 3.6, 3.6)
    flute = np.sin(4 * (np.arctan2(Z - BORE, X + 0.0) + Y * 0.16))
    s.paint(tube(4, (92, 194)) & (flute > 0.5), GOLD_DARK).paint(tube(4, (92, 194)) & (flute > 0.86), GOLD)
    return low_block(s, 151), 200, {}


BARRELS = {"mk4": mk4, "mk16": mk16, "novacain": novacain, "giselle": giselle, "faxxon_stub": faxxon_stub}
START = (0, 79, BORE)


def points(end, others):
    return dict(muzzle=(0, end, BORE), **others)
