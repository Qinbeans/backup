"""Stocks. All go over the same tube at the back; only that of the Mk16 cannot be pushed in."""
from voxels import *

START = (0, 0, BORE)
POLY, POLY_DARK, POLY_LIGHT = ink("#2b2c2f"), ink("#1f2022"), ink("#3b3d41")
RUBBER, RUBBER_EDGE = ink("#1c1d1e"), ink("#2e3032")


def butt(s, y, z, w=5, n=3):
    """The rubber at its end, with ridges."""
    s.put(box(w, (y, y + n), z), RUBBER).paint(box(w, (y, y + 1), z) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)
    return s


def bored(s, y):
    """Room for the tube."""
    return s.put(tube(5.8, (y, 0)), 0)


def mk4():
    """Six positions, and a rattle."""
    s = Solid()
    s.put(tube(7.6, (-98, -36)), POLY).put(side(3.2, (-98, 84), (-44, 78), (-58, 70), (-86, 46), (-98, 42)), POLY)
    s.put(side(4, (-98, 84), (-90, 84), (-88, 44), (-98, 40)), POLY)
    s.put(side(9, (-66, 71), (-60, 70), (-84, 50), (-86, 56)) & (abs(X) < 9), 0)     # a slot for the sling
    s.put(side(2.4, (-40, 74), (-58, 72), (-62, 66), (-42, 71)), POLY_DARK)          # the lever under it
    s.paint((abs(X) > 5) & tube(8, (-94, -40)) & every(9, 1), POLY_DARK).paint(tube(8, (-38, -36)), POLY_LIGHT)
    return butt(bored(s, -73), -101, (40, 87), 4.6)


def mk16():
    """Long, straight and full of cleaning rods."""
    s = Solid()
    s.put(side(5.6, (-6, 87), (-106, 87), (-106, 38), (-98, 38), (-6, 72)), POLY).put(tube(7.6, (-14, -6)), POLY)
    s.put(side(6.8, (-6, 85), (-106, 85), (-106, 75), (-6, 75)), POLY)              # wide enough for the tube
    s.paint((abs(X) > 5) & outline((-16, 84), (-96, 84), (-96, 46), (-16, 75)) & (((Y + Z) % 5 < 1) | ((Y - Z) % 5 < 1)), POLY_DARK)
    s.paint(side(6, (-6, 87), (-106, 87), (-106, 86), (-6, 86)), POLY_LIGHT)
    s.put(box(1.6, (-92, -80), (39, 43)), STEEL_DARK)                               # a loop for a sling
    s.put(box(5.6, (-109, -106), (37, 87)), STEEL_DARK).paint(box(6, (-109, -108), (44, 80)) & ((Z - 0.5) % 3 < 1), STEEL_EDGE)
    return bored(s, -73)


def novacain():
    """A wide cheek, and a hook under it."""
    s = Solid()
    s.put(tube(7.6, (-98, -34)), POLY).put(side(6.6, (-98, 88), (-48, 88), (-42, 82), (-46, 76), (-98, 74)), POLY)
    s.put(side(3.4, (-98, 80), (-50, 77), (-62, 68), (-74, 66), (-86, 52), (-98, 46)), POLY)
    s.put(side(9, (-92, 72), (-78, 72), (-86, 60), (-92, 57)), 0)
    s.paint((abs(X) > 5) & outline((-94, 86), (-52, 86), (-48, 82), (-94, 82)), POLY_LIGHT).put(side(2.4, (-38, 74), (-54, 72), (-56, 67), (-40, 70)), GREEN)
    s.put(cross(2.6, (-7, 7), -50, 80), GREEN_DARK).paint(cross(1.2, (-8, 8), -50, 80), GROOVE)
    return butt(bored(s, -73), -101, (44, 88), 5.6)


def giselle():
    """Sand, with a sloped cheek and slots all along."""
    s = Solid()
    s.put(tube(7.6, (-96, -34)), SAND).put(side(5.6, (-96, 88), (-54, 88), (-44, 80), (-96, 76)), SAND)
    s.put(side(3.6, (-96, 80), (-46, 76), (-60, 68), (-88, 44), (-96, 42)), SAND)
    for y in (-88, -76, -64):
        s.paint((abs(X) > 4) & outline((y, 84), (y + 8, 84), (y + 5, 80), (y - 3, 80)), SAND_DARK)
    s.put(side(9, (-88, 70), (-68, 70), (-86, 54), (-90, 56)), 0).put(side(2.4, (-38, 74), (-54, 72), (-56, 67), (-40, 70)), STEEL)
    s.wear([SAND], SAND_EDGE, 0.12, 31)
    return butt(bored(s, -73), -100, (40, 88), 5, 4)


def mission_thirst():
    """Hardly more than a frame. Weighs nothing, and feels like it."""
    s = Solid()
    s.put(tube(7.2, (-90, -40)), POLY_DARK).put(side(2.6, (-92, 82), (-48, 76), (-54, 71), (-84, 50), (-92, 46)), POLY_DARK)
    s.put(side(9, (-86, 72), (-62, 71), (-84, 57)), 0)
    for y in range(-86, -44, 8):
        s.put((abs(X) > 5) & tube(9, (y, y + 5)) & (abs(Z - BORE) < 2.4), 0)
    s.paint((abs(X) > 2) & side(3, (-54, 71), (-84, 50), (-86, 51), (-56, 72)), POLY_LIGHT)
    return butt(bored(s, -73), -94, (44, 86), 4, 2)


STOCKS = {"mk4": mk4, "mk16": mk16, "novacain": novacain, "giselle": giselle, "mission_thirst_stock": mission_thirst}
