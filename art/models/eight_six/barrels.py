"""Barrels of both. Those of 8.6 have violet rings, and those of 7.62 copper ones."""
from common import *


def barrel(end, thick, gas, main, edge, mark):
    s = Solid().put(tube(5, (81, 100)), main).put(tube(thick, (100, end - 7)), main).put(tube(2.8, (end - 8, end)), main)
    s.paint((abs(X) < 1.2) & (Z > BORE + 1.6) & (Y > 100) & (Y < end - 8), edge)
    s.put(tube(thick + 1, (gas, gas + 9)), BLACK).put(box(2.2, (gas, gas + 9), (83, 88)), BLACK).put(tube(1.7, (87, gas + 9), 87), STEEL)
    s.paint(tube(2.8, (end - 6, end)) & every(2, 1), STAINLESS_DARK if main == STAINLESS else BLACK_DARK)
    s.put(tube(1.6, (end - 3, end + 1)), 0).paint(tube(2.2, (end - 4, end - 3)), GROOVE)
    for at in (end - 12, end - 9):
        s.paint(tube(thick + 1, (at, at + 2)), mark)
    return s, end


def jukebox_barrel():
    return barrel(208, 3.7, 130, STAINLESS, STAINLESS_EDGE, VIOLET)


def jukebox_long_barrel():
    return barrel(249, 3.7, 130, STAINLESS, STAINLESS_EDGE, VIOLET)


def xrc_barrel():
    return barrel(249, 4.3, 142, BLACK, BLACK_EDGE, VIOLET)


def xrc_stub():
    return barrel(184, 4.3, 126, BLACK, BLACK_EDGE, VIOLET)


def xrc_7_62_barrel():
    return barrel(249, 4.3, 142, STEEL_EDGE, GREY, COPPER)


def xrc_7_62_long_barrel():
    return barrel(275, 4.5, 142, STEEL_EDGE, GREY, COPPER)


OWN = {"jukebox": jukebox_barrel, "xrc": xrc_barrel}
OTHERS = [jukebox_long_barrel, xrc_stub, xrc_7_62_barrel, xrc_7_62_long_barrel]
