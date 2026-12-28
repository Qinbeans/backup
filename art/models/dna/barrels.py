"""Barrels. Each has the block at which its piston begins. A 5.56 one is thinner at the muzzle than a .300 one."""
from shared import *

START = (0, 79, BORE)
BLUED, BLUED_EDGE = ink("#2c2f36"), ink("#4b505a")
BARE, BARE_EDGE = ink("#5a5c60"), ink("#7f8286")


def barrel(end, gas, color, edge, thick=3.7, thin=3.2, tip=2.6):
    s = Solid()
    s.put(tube(5, (76, 94)), color).put(tube(thin, (94, end - 5)), color).put(tube(thick, (gas, end - 6)), color).put(tube(tip, (end - 7, end)), color)
    s.paint(tube(tip, (end - 5, end)) & every(2, 1), BLACK_DARK).paint((abs(X) < 1.2) & (Z > BORE + 2) & (Y > 94) & (Y < end - 7), edge)
    # The block, the piston's tube above it, and the wheel that sets it.
    s.put(tube(4.8, (gas, gas + 9)), BLACK).put(box(2.6, (gas, gas + 9), (83, 89)), BLACK)
    s.put(tube(2.6, (79, gas + 11), 88), STEEL).put(tube(3, (gas + 9, gas + 12), 88), BRIGHT).paint(tube(3, (gas + 9, gas + 12), 88) & (abs(X) > 1.6), GROOVE)
    s.put(tube(1.4, (end - 3, end + 1)), 0).paint(tube(2, (end - 4, end - 3)), GROOVE)
    return s


def hyna_barrel():
    return barrel(212, 142, BLACK, BLACK_EDGE), 212


def canis_barrel():
    s = barrel(220, 160, BLUED, BLUED_EDGE, 3.9)
    return s.paint(tube(4.2, (182, 206)) & around(6, 0.34, 0.1) & ~tube(3, (180, 210)), GROOVE), 220


def dna_stub():
    return barrel(180, 140, BARE, BARE_EDGE, 3.6), 180


def dna_long_barrel():
    s = barrel(236, 160, BLACK, BLACK_EDGE, 4.3, 3.6)
    return s.paint(tube(4.6, (196, 198)) | tube(4.6, (222, 224)), BLACK_EDGE), 236


def dna_300_barrel():
    s = barrel(220, 142, BROWN_DARK, BROWN_EDGE, 4.4, 3.8, 3.2)
    return s.paint(tube(5, (190, 192)) | tube(5, (194, 196)), COPPER), 220             # two rings, to tell it apart


def dna_300_stub():
    s = barrel(159, 132, BROWN_DARK, BROWN_EDGE, 4.4, 3.8, 3.2)
    return s.paint(tube(5, (147, 148)) | tube(5, (150, 151)), COPPER), 159


OWN = {"hyna": hyna_barrel, "canis": canis_barrel}
OTHERS = [dna_stub, dna_long_barrel, dna_300_barrel, dna_300_stub]
