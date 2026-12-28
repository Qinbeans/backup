"""Selectors, bolts, handles, triggers, grips and rests for the cheek."""
from shared import *

BOLT, HANDLE, CHEEK = (4, 54, 81), (-7, HANDLE_Y, 88), (0, 2, TOP)
GRIP = (0, 9, 41)
SELECTORS = {"hyna": (0, 18, 67), "canis": (0, 106, 68)}
TRIGGERS = {"hyna": (0, 35, 59), "canis": (0, 123, 59)}
NICKEL, NICKEL_DARK = ink("#8d9094"), ink("#6a6d71")
ALU, ALU_EDGE = ink("#9c4a26"), ink("#c46a3c")


def selector(gun):
    """It is drawn on safe, where it points ahead. The Canis has one on each side."""
    _, y, z = SELECTORS[gun]
    s, w = Solid(), 5 if gun == "hyna" else 7
    for way in (-1,) if gun == "hyna" else (-1, 1):
        s.put(cross(2.4, beside(way, w - 1, w + 1.4), y, z), BLACK_EDGE)
        s.put(block(beside(way, w, w + 1.8), (y, y + 9 - 2 * (way > 0)), (z - 1, z + 2)), BLACK_EDGE)
        s.paint(block(beside(way, w + 1, w + 2), (y + 5, y + 9), (z - 1, z + 2)) & every(2, 1), STEEL_EDGE)
    return s


def bolt(main, edge, dark):
    s = Solid().put(block((4, 6), (42, 67), (77, 86)), main)
    s.paint(block((5, 6), (42, 67), (85, 86)) | block((5, 6), (42, 67), (77, 78)), edge).paint(block((4, 6), (59, 60), (77, 86)), dark)
    return s.paint(block((5, 6), (61, 66), (80, 83)), dark)


def second_cut_bolt():
    s = bolt(NICKEL, BRIGHT, NICKEL_DARK)
    for y in (43, 48, 53):
        s.paint(outline((y, 85), (y + 3, 85), (y + 5, 79), (y + 2, 79)) & block((5, 6), (42, 60), (78, 85)), NICKEL_DARK)
    return s


BOLTS = {"hyna": lambda: bolt(BLACK_EDGE, GREY, BLACK_DARK), "canis": lambda: bolt(GREY, BRIGHT, STEEL)}


def slide(s, z=(87, 89)):
    """What holds a handle in its slot on the left."""
    return s.put(block((-7, -4), (HANDLE_Y - 4, HANDLE_Y + 4), z), STEEL)


def handle(color, edge, out, r):
    y, z = HANDLE_Y, 88
    s = slide(Solid()).put(block((-9, -7), (y - 4, y + 4), (86, 90)), color)
    return s.put(cross(r, (-9 - out, -9), y, z), color).paint(cross(r, (-9 - out, -8 - out), y, z), edge)


def knurled():
    s = handle(STEEL_EDGE, BRIGHT, 9, 2.6)
    return s.paint((X < -9) & (X > -17) & (((X - 0.5) + (Y - 0.5) + (Z - 0.5)) % 2 < 1), GREY)


HANDLES = {"hyna": lambda: handle(BLACK, BLACK_EDGE, 8, 2.1), "canis": knurled}


def klaw_handle():
    """Bent back like a claw, so that no hand slips off."""
    y = HANDLE_Y
    s = slide(Solid()).put(block((-10, -7), (y - 4, y + 5), (85, 91)), ALU)
    for x in range(-22, -9):
        out = -x - 10
        s.put(block((x, x + 1), (y - 1 - out * 0.45, y + 4 - out * 0.3), (85 + out // 5, 91 - out // 5)), ALU)
    return s.paint((X < -20) | ((X < -10) & (Y > y + 2)), ALU_EDGE)


def folding_handle():
    """It lies along the side until somebody wants it."""
    y = HANDLE_Y
    s = slide(Solid()).put(block((-10, -7), (y - 4, y + 4), (85, 91)), BLACK)
    s.put(((X + 9.5) ** 2 + (Y - y - 2) ** 2 < 6) & (Z > 84) & (Z < 92), STEEL_EDGE)
    return s.put(block((-11, -8), (y + 3, y + 21), (86, 90)), BLACK).paint(block((-11, -8), (y + 8, y + 20), (86, 90)) & every(3, 1), BLACK_EDGE)


def hyna_trigger():
    y = TRIGGERS["hyna"][1] - 35
    s = Solid().put(side(1.6, (y + 33, 62), (y + 38, 62), (y + 37, 57), (y + 37.5, 53), (y + 40, 50), (y + 38, 49.5), (y + 34.6, 54)), STEEL)
    return s.paint(outline((y + 36, 62), (y + 38, 62), (y + 37, 57), (y + 37.5, 53), (y + 40, 50), (y + 38.5, 50), (y + 36, 54)), NICKEL_DARK)


def canis_trigger():
    """Wide and round, at the end of a long bar."""
    y = TRIGGERS["canis"][1]
    s = Solid().put(side(2.4, (y - 2, 62), (y + 4, 62), (y + 3, 55), (y + 5, 50), (y + 2.6, 49), (y - 0.6, 54)), POLY)
    return s.paint((Y > y + 2) & (Z < 61), POLY_LIGHT)


def tight_link():
    """A stiffer bar, and a flat shoe in red to show that it was paid for."""
    y = TRIGGERS["canis"][1]
    s = Solid().put(side(1.8, (y - 2, 62), (y + 4, 62), (y + 4.6, 50), (y + 2, 49), (y, 55)), ink("#8e2a22"))
    return s.paint((Y > y + 3) & (Z < 61), ink("#b8483c")).paint(cross(1, (-3, 3), y + 1.6, 58), GROOVE)


def kung_foo_grip():
    """Steep and slim, all scales."""
    s = Solid().put(side(4.6, (4, 62), (23, 61), (20, 48), (17, 20), (-1, 21), (3, 50)), POLY).put(side(3.2, (0, 62), (6, 62), (6, 53), (0.6, 55)), POLY)
    s.put(side(3, (18, 61), (25, 61), (21, 53), (18, 50)), POLY)
    scales = ((Z - 0.5 + 2 * abs(((Y - 0.5) % 6) - 3)) % 5) < 1.2
    s.paint((abs(X) > 3) & outline((5, 55), (19, 55), (15, 25), (2, 25)) & scales, POLY_LIGHT)
    return s.paint(side(5, (-2, 23), (18, 22), (18, 19), (-2, 20)), POLY_DARK)


def cheek(length, high, w, color, edge):
    y = (CHEEK[1] - length // 2, CHEEK[1] + length // 2)
    s = Solid().put(box(w, y, (TOP - 5, high)) & (abs(X) * 0.5 + (Z - TOP) < 7.6), color).put(box(4, (y[0] - 1, y[1] + 1), (TOP - 6, TOP)), 0)
    return s.paint((abs(X) > w - 1.1) & box(w, y, (TOP - 5, TOP - 4)), edge), y


def canis_cheek():
    s, y = cheek(40, 101, 7, POLY, POLY_LIGHT)
    for at in (y[0] + 7, y[1] - 7):
        s.paint(cross(1.4, (-8, 8), at, TOP - 2) & (abs(X) > 6), STEEL_EDGE)
    return s


def mutton_chop():
    """Leather, laced around whatever was in it before."""
    s, y = cheek(46, 102, 8, ink("#5d3b24"), ink("#7a5234"))
    s.paint((Z > TOP) & (((X - 0.5) * 3 + (Y - 0.5)) % 7 < 1), ink("#6b452b"))
    for at in range(y[0] + 4, y[1] - 2, 7):
        s.paint((abs(X) > 7) & (abs(Y - at - (Z - TOP + 1)) < 0.8), ink("#b59a6d"))
    return s
