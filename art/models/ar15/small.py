"""Grips, triggers, bolts and charging handles."""
from stocks import POLY, POLY_DARK, POLY_LIGHT, RUBBER, RUBBER_EDGE
from voxels import *

NICKEL, NICKEL_DARK = ink("#8d9094"), ink("#6a6d71")
PULL = dict(pull=(0, -2, 91))
GRIP, TRIGGER, BOLT, HANDLE = (0, 9, 41), (0, 35, 59), (4, 54, 81), (0, 0, 88)
COMB = (((Y - 0.5) + (Z - 0.5)) % 4 < 1) | (((Y - 0.5) - (Z - 0.5)) % 4 < 1)


def grip(color, edge, back=0, chequered=GROOVE, w=4.6):
    """`back`: how much steeper it is than the old one."""
    s = Solid()
    s.put(side(w, (4, 62), (22, 60), (18, 46), (10 + back, 20), (-7 + back, 23), (3, 50)), color)
    s.put(side(w - 1.4, (0, 62), (6, 62), (6, 54), (1, 56)), color)                  # the horn over the hand
    s.paint((abs(X) > 3) & outline((7, 54), (17, 54), (8 + back, 25), (-3 + back, 27)) & COMB, chequered)
    s.paint(side(5, (-8 + back, 25), (11 + back, 22), (10 + back, 19), (-8 + back, 22)), edge)
    return s


def gate_grip():
    s = grip(POLY, POLY_DARK)
    return s.put(side(3, (17, 45), (20, 43), (17, 40), (15, 41)), POLY)             # the bump that nobody asked for


def novacain_grip():
    s = grip(GREEN, GREEN_DARK, 6, GREEN_DARK, 5)
    s.put(side(3, (18, 60), (25, 60), (21, 54), (18, 48)), GREEN)
    for z in (30, 37, 44):
        s.paint((X * X < 9) & (Y > 10) & (abs(Z - z) < 1.2), GREEN_DARK)
    return s


def giselle_grip():
    s = grip(SAND, SAND_DARK, 5, SAND, 5)
    for z in range(26, 54, 4):                                                      # ribs instead of chequers
        s.paint((abs(X) > 3) & outline((-6, 20), (24, 20), (24, 58), (-6, 58)) & (abs(Z - z - 0.5) < 0.6), SAND_DARK)
    return s


def trigger(color, edge, is_flat=False):
    s = Solid()
    if is_flat:
        return s.put(side(1.6, (33, 62), (38, 62), (39, 51), (37, 50), (35, 56)), color).paint((Y > 37) & (Z < 60), edge)
    s.put(side(1.6, (33, 62), (38, 62), (37, 57), (37.5, 53), (40, 50), (38, 49.5), (34.6, 54)), color)
    return s.paint(outline((36, 62), (38, 62), (37, 57), (37.5, 53), (40, 50), (38.5, 50), (36, 54)), edge)


def bolt(main, edge, dark):
    s = Solid()
    s.put(block((3, 5), (42, 67), (77, 85)), main).paint(block((4, 5), (42, 67), (84, 85)) | block((4, 5), (42, 67), (77, 78)), edge)
    s.paint(block((3, 5), (60, 61), (77, 85)), dark)
    for y in (45, 48, 51, 54):                                                      # for the forward assist
        s.paint(block((4, 5), (y, y + 1), (79, 83)), dark)
    return s


def feather_bolt():
    s = bolt(NICKEL, BRIGHT, NICKEL_DARK)
    for y in (43, 49, 55):                                                          # holes, where there was steel
        s.paint(cross(1.7, (3, 5), y + 1.5, 81), GROOVE)
    return s


def handle(color, edge, wide, is_both):
    s = Solid()
    s.put(box(2, (-3, 38), (85, 89)), GREY)                                         # inside, until it is pulled
    s.put(box(wide, (-5, 0), (87, 91)), color).put(box(3, (-7, -4), (87, 91)), color)
    s.put(block((-wide - 2, -4), (-6, 2), (87, 91)), color).paint(block((-wide - 2, -wide), (-6, 2), (87, 91)) & every(2, 1), edge)
    if is_both:
        s.put(block((4, wide + 2), (-6, 2), (87, 91)), color).paint(block((wide, wide + 2), (-6, 2), (87, 91)) & every(2, 1), edge)
    return s.paint(box(20, (-7, 2), (90, 91)) & (Y < -4), edge)


GRIPS = {"mk4": gate_grip, "mk16": gate_grip, "novacain": novacain_grip, "giselle": giselle_grip}
TRIGGERS = {
    "mk4": lambda: trigger(STEEL_DARK, STEEL_EDGE), "mk16": lambda: trigger(GREY, BRIGHT),
    "novacain": lambda: trigger(NICKEL_DARK, NICKEL, True), "giselle": lambda: trigger(STEEL, SAND_EDGE)}
BOLTS = {
    "mk4": lambda: bolt(GREY, BRIGHT, STEEL), "mk16": lambda: bolt(GREY, BRIGHT, STEEL),
    "novacain": lambda: bolt(STEEL_EDGE, GREY, STEEL_DARK), "giselle": lambda: bolt(NICKEL_DARK, NICKEL, STEEL)}
HANDLES = {
    "mk4": lambda: handle(STEEL, STEEL_EDGE, 8, False), "mk16": lambda: handle(STEEL, STEEL_EDGE, 8, False),
    "novacain": lambda: handle(STEEL, STEEL_EDGE, 9, True), "giselle": lambda: handle(SAND, SAND_DARK, 10, True)}


def rapture_handle():
    s = handle(STEEL_DARK, STEEL_EDGE, 10, True)
    return s.paint((abs(X) > 8) & box(13, (-3, 0), (90, 91)), ink("#b02a22"))
