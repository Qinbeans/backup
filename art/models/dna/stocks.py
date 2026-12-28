"""Stocks that clamp to the short rail at the back of the HYNA. Both have a hinge, and are always open."""
from shared import *

START = (0, -20, BORE)
TIN, TIN_EDGE, TIN_DARK = ink("#4e5053"), ink("#7d8084"), ink("#393b3e")


def clamp(s, color, dark):
    s.put(box(5.6, (-26, -18), (70, 91)), color).put(box(4, (-21, -17), (60, 95)), 0)
    for z in (75, 86):
        s.put(cross(1.7, (5, 7), -21, z), dark)
    return s.put(((X + 5) ** 2 + (Y + 27) ** 2 < 9) & (Z > 69) & (Z < 92), dark)       # the hinge, on the left


def butt(s, y, z, w=5):
    s.put(box(w, (y - 4, y), z), RUBBER)
    return s.paint(box(w, (y - 4, y - 3), z) & ((Z - 0.5) % 4 < 2), RUBBER_EDGE)


def hyna_stock():
    """Can be set in every direction, and so it gives a little in every direction."""
    s = clamp(Solid(), BLACK, STEEL_EDGE)
    s.put(box(3.4, (-94, -26), (79, 88)), BLACK).put(tube(2.4, (-92, -30), 72), STEEL_EDGE)
    s.put(box(3.4, (-34, -26), (69, 82)), BLACK).paint((abs(X) > 3) & box(4, (-88, -34), (82, 85)) & every(9, 5), GROOVE)
    s.put(box(4.4, (-98, -90), (42, 92)), BLACK).put(box(9, (-95, -92), (48, 64)), 0)
    s.put(box(5, (-78, -44), (89, 95)) & (abs(X) + (Z - 89) < 9.4), POLY).put(box(2, (-70, -66), (86, 90)) | box(2, (-56, -52), (86, 90)), STEEL_EDGE)
    s.put(cross(3, (3, 5.4), -84, 80), STEEL_EDGE)
    return butt(s, -98, (40, 94)).wear([BLACK], BLACK_EDGE, 0.2, 51)


def midwife_stock():
    """Bent from sheet, with one strut below. It does not give."""
    s = clamp(Solid(), TIN, TIN_DARK)
    s.put(side(3.4, (-26, 90), (-96, 90), (-96, 82), (-26, 80)), TIN)
    s.put(side(2.6, (-26, 78), (-34, 78), (-92, 50), (-96, 42), (-88, 42), (-26, 70)), TIN)
    s.put(side(3.4, (-100, 92), (-92, 92), (-90, 40), (-100, 40)), TIN)
    for y in (-42, -56, -70, -84):
        s.put(cross(2.3, (-5, 5), y, 85.5), 0)
    s.put(box(4.4, (-80, -36), (90, 92)), RUBBER)
    return butt(s, -100, (38, 93), 4.6).wear([TIN], TIN_EDGE, 0.3, 52)
