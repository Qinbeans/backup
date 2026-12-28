"""Barrels of both. Those of 7.62 have copper rings, and those of 6.8 red ones."""
from shared import *

FLUTES = 0.3


def rings(s, r, y, color):
    for at in (y, y + 4):
        s.paint(tube(r + 1, (at, at + 2)), color)
    return s


def crown(s, end, tip):
    s.paint(tube(tip, (end - 6, end)) & every(2, 1), BLACK_DARK)
    s.put(tube(1.6, (end - 3, end + 1)), 0).paint(tube(2.2, (end - 4, end - 3)), GROOVE)
    return s


def with_piston(end, gas, main, edge, mark, thick=4.3):
    """For the Mk7: with the block for its piston, and the wheel that sets that."""
    s = Solid()
    s.put(tube(5.4, (81, 100)), main).put(tube(thick - 0.5, (100, end - 6)), main).put(tube(thick, (gas, end - 7)), main).put(tube(3.2, (end - 8, end)), main)
    s.paint((abs(X) < 1.2) & (Z > BORE + 2) & (Y > 100) & (Y < end - 8), edge)
    s.put(tube(5.2, (gas, gas + 10)), BLACK).put(box(2.8, (gas, gas + 10), (83, 89)), BLACK)
    s.put(tube(2.4, (87, gas + 12), 88), STEEL).put(tube(3, (gas + 10, gas + 13), 88), BRIGHT).paint(tube(3, (gas + 10, gas + 13), 88) & (abs(X) > 1.6), GROOVE)
    return rings(crown(s, end, 3.2), thick, end - 20, mark)


def mk7_barrel():
    return with_piston(222, 156, BLACK, BLACK_EDGE, SPICY), 222


def mk7_long_barrel():
    return with_piston(247, 156, BLACK, BLACK_EDGE, SPICY, 4.7), 247


def mk7_7_62_barrel():
    return with_piston(222, 156, STEEL_EDGE, GREY, COPPER), 222


def mk7_7_62_long_barrel():
    return with_piston(247, 156, STEEL_EDGE, GREY, COPPER, 4.7), 247


def heavy(end, main, edge, mark, fluted):
    """For the Beret: nothing on it at all, thick behind and thinner ahead."""
    s = Solid().put(tube(6.4, (80, 98)), main)
    for y in range(98, end - 8):
        s.put(tube(5.9 - 1.3 * (y - 98) / (end - 106), (y, y + 1)), main)
    s.put(tube(3.6, (end - 9, end)), main)
    if fluted:
        cuts = around(6, FLUTES, 0.1) & (Y > 204) & (Y < end - 26)
        s.put(cuts & ~tube(4.1, (0, 340)), 0).paint(cuts & tube(4.4, (0, 340)), GROOVE)
    s.paint((abs(X) < 1.2) & (Z > BORE + 2) & (Y > 98) & (Y < end - 9), edge)
    return rings(crown(s, end, 3.6), 5.4, end - 21, mark)


def beret_barrel():
    return heavy(284, BLACK, BLACK_EDGE, COPPER, True), 284


def beret_long_barrel():
    return heavy(324, BLACK, BLACK_EDGE, COPPER, False), 324


def beret_6_8_pipe():
    return heavy(284, STEEL_EDGE, GREY, SPICY, True), 284


def beret_6_8_long_pipe():
    return heavy(324, STEEL_EDGE, GREY, SPICY, False), 324


OWN = {"mk7": mk7_barrel, "beret": beret_barrel}
OTHERS = [mk7_long_barrel, mk7_7_62_barrel, mk7_7_62_long_barrel, beret_long_barrel, beret_6_8_pipe, beret_6_8_long_pipe]
