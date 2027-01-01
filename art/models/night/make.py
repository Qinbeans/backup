"""What helps to see in the dark. Run from this folder: make.py ../../../packs/core

Six kinds of goggles, a thermal scope and a laser that only goggles show. They are drawn on the SMG9, like the other
parts, and as large as the real ones: see docs/research/2026-12-28-night-vision.md. What the goggles look like on a
helmet is in the raider's own file."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "smg9_parts"))
import make as shared

shared.widen(36)
from make import *

DRAB, DRAB_DARK, DRAB_LIGHT = ink("#2f3a2c"), ink("#212a20"), ink("#435040")
GLOW, GLOW_DARK = ink("#6fe07c"), ink("#2f7a3c")
PALE, PALE_DARK = ink("#cfeaf2"), ink("#6e8a96")
AMBER = ink("#6a4a86")                                                # a germanium lens: purple, and nothing goes through it


def goggles(name, body, dark, light, r, long, lens, lens_dark, places):
    """Tubes at these places, each from the eye, behind, to the front lens, on a bridge with the arm to the helmet."""
    p = Part(name, "goggles", (0, 0, 70))
    for x in places:
        p.put(tube(r, (0, long), 50, x), body).put(tube(r + 1.2, (long - 14, long), 50, x), dark)
        p.put(tube(r + 1.6, (-8, 2), 50, x), RUBBER).paint(tube(r + 2, (long - 12, long - 3), 50, x) & every(3, 1), light)
        p.put(tube(r - 1.4, (long - 2, long + 1), 50, x), 0).put(tube(r - 1.4, (long - 3, long - 2), 50, x), lens_dark)
        p.put(tube(r - 4.2, (long - 3, long - 1.9), 50, x), lens)
        p.put(tube(r - 1, (-9, -5), 50, x), 0).put(tube(r - 1, (-6, -5), 50, x), lens)
    return p


# The old kind: one thick housing, and green.
hoot_15 = goggles("hoot_15", DRAB, DRAB_DARK, DRAB_LIGHT, 8.6, 46, GLOW, GLOW_DARK, (-12.5, 12.5))
hoot_15.put(box(13, (6, 28), (45, 60)) & ~tube(6, (0, 50), 50, -12.5) & ~tube(6, (0, 50), 50, 12.5), DRAB)
hoot_15.put(box(6, (8, 24), (60, 66)), DRAB_DARK).put(box(4, (12, 20), (66, 74)), PART)
hoot_15.paint(box(13, (6, 7), (45, 60)) | (Z > 59) & (Z < 60) & (abs(X) > 6), DRAB_LIGHT)
hoot_15.put(cross(3.2, (13, 17), 17, 58), PART).paint(cross(3.2, (16, 17), 17, 58), DRAB_LIGHT)

# The light kind: two slim tubes, each on a hinge of its own, and white.
hoot_31 = goggles("hoot_31", POLY, PART, EDGE, 7.4, 44, PALE, PALE_DARK, (-12.5, 12.5))
hoot_31.put(box(7, (12, 22), (55, 60)), TAN).put(box(4.5, (13, 21), (60, 70)), TAN)
for x in (-9, 9):
    hoot_31.put(tube(3.4, (10, 24), 57, x), TAN_DARK).paint(tube(3.4, (10, 12), 57, x), TAN_LIGHT)
hoot_31.paint(box(5, (13, 14), (60, 70)), TAN_LIGHT)

# One tube, with a rail on its side for the arm.
hoot_14 = goggles("hoot_14", POLY, PART, EDGE, 8.2, 46, GLOW, GLOW_DARK, (0,))
hoot_14.put(box(4, (10, 26), (57, 63)), PART).put(box(3, (13, 21), (63, 73)), PART).put(cross(3, (8, 11), 18, 50), RUBBER)
hoot_14.paint(box(5, (10, 11), (57, 63)), EDGE)

# Four in a row on a bridge, the outer ones shorter.
hoot_18 = goggles("hoot_18", POLY, PART, EDGE, 7.0, 44, PALE, PALE_DARK, (-8, 8))
for x in (-24, 24):
    hoot_18.put(tube(7.0, (0, 34), 50, x), POLY).put(tube(8.2, (22, 34), 50, x), PART).put(tube(8.4, (-6, 2), 50, x), RUBBER)
    hoot_18.put(tube(5.6, (32, 35), 50, x), 0).put(tube(5.6, (31, 32), 50, x), PALE_DARK).put(tube(3, (31, 32.1), 50, x), PALE)
hoot_18.put(box(28, (10, 20), (56, 61)), GROOVE).put(box(5, (11, 20), (61, 72)), PART).paint(box(28, (10, 11), (56, 61)), EDGE)

# Two thick tubes with a purple lens as large as they are, a box with the electronics on top, and a cable to it.
hoot_20 = goggles("hoot_20", POLY, GROOVE, EDGE, 8.8, 42, ink("#8f6cb0"), AMBER, (-12.5, 12.5))
for x in (-12.5, 12.5):
    hoot_20.put(tube(7.2, (39, 40), 50, x), AMBER).put(tube(3.4, (39, 40.1), 52, x - 2), ink("#b490d6"))
    hoot_20.paint(tube(10.8, (18, 20), 50, x) & ~tube(8.4, (0, 50), 50, x), EDGE)
hoot_20.put(box(12, (4, 30), (57, 66)) & ~tube(6, (0, 50), 50, -12.5) & ~tube(6, (0, 50), 50, 12.5), TAN)
hoot_20.paint(box(12, (29, 30), (57, 66)) | box(12, (4, 30), (65, 66)) & every(5, 2), TAN_DARK).paint(box(12, (4, 5), (57, 66)), TAN_LIGHT)
hoot_20.put(box(4.5, (12, 21), (66, 76)), PART).paint(box(5, (12, 13), (66, 76)), EDGE)
hoot_20.put(box(2, (30, 31), (60, 63)), RED).put(cross(2.4, (11, 15), 24, 61), RUBBER)

# Two slim tubes, and a small eye for warmth between and above them, on a box with its battery.
hoot_42 = goggles("hoot_42", POLY, PART, EDGE, 7.6, 44, ink("#f0a45c"), ink("#8a4a22"), (-12.5, 12.5))
hoot_42.put(box(9, (4, 34), (56, 67)) & ~tube(6, (0, 50), 50, -12.5) & ~tube(6, (0, 50), 50, 12.5), GROOVE)
hoot_42.put(tube(5, (30, 42), 62), PART).put(tube(3.8, (40, 43), 62), 0).put(tube(3.8, (39, 40), 62), AMBER)
hoot_42.paint(tube(5.4, (39, 42), 62) & ~tube(4, (39, 43), 62), EDGE).paint(box(9, (4, 5), (56, 67)), EDGE)
hoot_42.put(box(4.5, (10, 19), (67, 76)), PART).paint(box(5, (10, 11), (67, 76)), EDGE)
hoot_42.put(cross(3, (8, 11), 24, 62), TAN).paint(cross(3, (10, 11), 24, 62), TAN_LIGHT)

# As long as a hand: a low box with a lens as large as an egg, a stick on its left and a rubber eyecup.
tripecon_reaper = Part("tripecon_reaper", "sight", SIGHT, aim=(0, 4, 84))
tripecon_reaper.put(box(6, (20, 50), (63, 68)), PART).put(box(4, (20, 50), (62, 65)), 0)
for y in (27, 43):
    tripecon_reaper.put(cross(2.4, (5, 10), y, 65), STEEL)
r = tripecon_reaper
r.put(box(10, (10, 56), (68, 95)), POLY).put(box(8, (10, 56), (95, 97)), POLY)
r.put(tube(13.5, (52, 74), 83), POLY).paint(tube(14, (71, 74), 83), EDGE).paint(tube(14, (55, 68), 83) & every(4, 1), GROOVE)
r.put(tube(11.4, (71, 75), 83), 0).put(tube(11.4, (70, 71), 83), AMBER).put(tube(5, (70, 71.1), 85, -3), ink("#8f6cb0"))
r.put(tube(8.6, (4, 12), 84), PART).put(tube(9.4, (0, 6), 84), RUBBER).put(tube(7.2, (-1, 4), 84), 0).put(tube(7.2, (3, 4), 84), LENS_DARK)
r.put(block((-14, -10), (28, 44), (74, 92)), PART).put(cross(2.4, (-17, -14), 36, 86), RUBBER_LIGHT)
r.paint((X < -13) & (Z > 76) & (Z < 78) & (Y > 32) & (Y < 40), RED)
r.put((X ** 2 + (Y - 30) ** 2 < 36) & (Z > 97) & (Z < 100), PART).paint((abs(X) > 9) & (Z > 81) & (Z < 82) & (X > 0), EDGE)
# A corner is cut off, where a second sight beside it reaches in.
r.put((X > 8) & (Y < 14) & (Z < 73), 0)
r.paint((Y > 10) & (Y < 11) & (Z > 68), EDGE)

# A flat tan box beside the rail, with three little windows in front.
peck_15 = Part("peck_15", "right", (8, 110, 51))
peck_15.put(block((8, 11), (100, 124), (46, 56)), PART).put(block((10, 24), (90, 134), (39, 63)), TAN)
peck_15.paint((Z < 40) | (Z > 62) | (Y < 91), TAN_LIGHT).paint(block((23, 25), (94, 120), (44, 58)), TAN_DARK)
peck_15.paint(block((23, 25), (98, 106), (47, 55)), WHITE).paint(block((23, 25), (100, 104), (49, 53)), RED)
for z in (45, 57):
    peck_15.put(tube(3.6, (134, 138), z, 17), PART).put(tube(2.4, (136, 139), z, 17), 0).put(tube(2.4, (135, 136), z, 17), LENS_DARK)
peck_15.put(tube(1.6, (134, 136), 51, 13), RED_DARK).put(cross(3, (20, 26), 126, 51), RUBBER_LIGHT)
grips_a_rail(peck_15, [(101, 109), (113, 121)], [104, 116])

if __name__ == "__main__":
    for part in (hoot_15, hoot_31, hoot_14, hoot_18, hoot_20, hoot_42, tripecon_reaper, peck_15):
        print(*part.save(sys.argv[1]))
