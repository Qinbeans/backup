"""More that others make for the K47, K74, K74U and K9. Which real one goes on which is in docs/research/2027-01-01-ak-parts.md.

Run from this folder, and ../rails.py after it: more_parts.py ../../../packs/core
It is not a part of make.py, as a colour more would change the files of everything that one writes."""
import sys
from pathlib import Path

from attachments import clamp, made, ring, slots, turned
from covers import open_port, second
from muzzles import END
from shared import *

SATIN, SATIN_EDGE, SATIN_DARK = ink("#303236"), ink("#565a61"), ink("#1f2023")
# The teeth of a rail: 2 voxels each, and 2 between them, which is 10 mm.
TOOTH, EVERY = 2, 4


def teeth(s, count, start, x, z, cut):
    """A rail with this many teeth. `cut` is how deep and wide the slots between them are."""
    y = (start, start + EVERY * count - TOOTH)
    s.put(block(x, y, z), SATIN)
    return s.put(cut & (Y > y[0]) & (Y < y[1]) & ((Y - 0.5 - start) % EVERY >= TOOTH), 0)


def three_rails(low_to, high_to, count, behind):
    """Milled, with flat sides, holes that let the heat out, and a rail on each side and below."""
    s, start, middle = Solid(), FRONT + 6, FRONT + 5 + 2 * count
    s.put(box(7.4, (FRONT, low_to), (66, 85)) & (abs(X) + abs(Z - 78) < 15), SATIN)
    # Above, the tube of the gas has its own plain half.
    s.put((X ** 2 / 36 + (Z - 89) ** 2 / 42 < 1) & (Y > FRONT + behind) & (Y < high_to) & (Z > 86), SATIN_DARK)
    for at in range(FRONT + behind + 6, high_to - 8, 10):
        s.paint((abs(X) > 2) & (Y > at) & (Y < at + 6) & (Z > 90) & (Z < 92), GROOVE)
    for at in range(FRONT + 5, low_to - 7, 9):
        s.paint((abs(X) > 3) & (Y > at) & (Y < at + 5) & (Z > 69) & (Z < 72), GROOVE)
        s.paint((abs(X) > 5) & (Y > at) & (Y < at + 5) & (Z > 82) & (Z < 84), GROOVE)
    s.paint(box(9, (low_to - 2, low_to), (60, 86)) | box(9, (FRONT, FRONT + 2), (60, 86)), SATIN_EDGE)
    s.wear([SATIN], SATIN_EDGE, 0.10, 81)
    teeth(s, count, start, (-4, 4), (63, 66), (abs(X) < 5) & (Z < 64))
    for way in (-1, 1):
        x = beside(way, 7, 10)
        teeth(s, count, start, x, (74, 82), block(beside(way, 9, 11), (FRONT, low_to), (73, 83)))
    return hollow(s, low_to, high_to, behind), dict(
        handguard=GUARD, support=(0, middle, 63), under=(0, middle, 63), left=(-10, middle + 2, 78), right=(10, middle + 2, 78))


def senitco_guard():
    return three_rails(164, 158, 12, 12)                          # above it ends where the gas block of the K9 begins


def senitco_guard_u():
    return three_rails(158, 158, 10, 8)


def around_the_gas(s, end):
    """Room for the barrel, the block that takes its gas and the rod below, along which the long ones go."""
    s.put(tube(4.6, (FRONT - 1, end + 1), BARREL), 0).put(tube(3.7, (FRONT - 1, end + 1), GAS), 0)
    s.put(box(4.8, (178, end + 1), (72, 95)), 0)
    return s.put(box(5.2, (FRONT - 1, FRONT + 12), (80, 95.5)), 0)                   # where the rear sight's block is


def senitco_long_guard():
    """Nearly up to the front sight, with a half above that has a rail as high as those of the covers, and in line with them."""
    s, low_to, high_to = Solid(), 212, 200
    s.put(box(7.4, (FRONT, low_to), (66, 86)) & (abs(X) + abs(Z - 78) < 15), SATIN)
    s.put(box(6.4, (118, high_to), (85, 97)) & (abs(X) + (Z - 85) * 0.5 < 9.4), SATIN)
    s.paint((abs(X) > 3) & (Y > 118) & (Y < high_to) & (Z > 85) & (Z < 86), GROOVE)
    for at in range(124, high_to - 8, 12):
        s.paint((abs(X) > 3) & (Y > at) & (Y < at + 8) & (Z > 89) & (Z < 92), GROOVE)
    for at in range(FRONT + 5, low_to - 7, 9):
        s.paint((abs(X) > 3) & (Y > at) & (Y < at + 5) & (Z > 69) & (Z < 72), GROOVE)
    s.paint(box(9, (low_to - 2, low_to), (60, 86)) | box(9, (high_to - 2, high_to), (86, 98)), SATIN_EDGE)
    s.wear([SATIN], SATIN_EDGE, 0.10, 86)
    around_the_gas(s, low_to)
    teeth(s, 24, 112, (-4, 4), (63, 66), (abs(X) < 5) & (Z < 64))
    for way in (-1, 1):
        teeth(s, 24, 112, beside(way, 7, 10), (74, 82), block(beside(way, 9, 11), (FRONT, low_to), (73, 83)))
    teeth(s, 20, 118, (-4, 4), (97, 100), (abs(X) < 5) & (Z > 99) & (Z < 100))
    return s, dict(handguard=GUARD, support=(0, 150, 63), under=(0, 158, 63), left=(-10, 164, 78), right=(10, 164, 78))


def senitco_long_guard_k9():
    """The long lower half on a gun whose barrel ends within it: what is on the muzzle begins inside, behind a sleeve all around."""
    s, end, block_ends = Solid(), 212, 168
    s.put(box(8.9, (FRONT, end), (66, 86)) & (abs(X) + abs(Z - 78) < 17), SATIN)
    s.put(box(8.9, (block_ends, end), (85, 90)) & (abs(X) + abs(Z - 78) < 17), SATIN)
    s.put((X ** 2 / 36 + (Z - 89) ** 2 / 42 < 1) & (Y > FRONT + 12) & (Y < 158) & (Z > 86), SATIN_DARK)
    for at in range(FRONT + 18, 150, 10):
        s.paint((abs(X) > 2) & (Y > at) & (Y < at + 6) & (Z > 90) & (Z < 92), GROOVE)
    for at in range(FRONT + 5, end - 7, 9):
        s.paint((abs(X) > 4) & (Y > at) & (Y < at + 5) & (Z > 69) & (Z < 72), GROOVE)
    for at in range(block_ends + 4, end - 8, 10):                                    # the hot can is seen through these
        s.put((abs(X) > 5) & (Y > at) & (Y < at + 7) & (Z > 84) & (Z < 86), 0)
    s.paint(box(12, (end - 2, end), (60, 92)) | box(12, (block_ends, block_ends + 1), (86, 92)), SATIN_EDGE)
    s.wear([SATIN], SATIN_EDGE, 0.10, 91)
    s.put(tube(4.6, (FRONT - 1, 170), BARREL), 0).put(tube(4.4, (FRONT - 1, 159), GAS), 0)
    s.put(box(5.2, (157, block_ends), (72, 100)), 0).put(box(5.2, (FRONT - 1, FRONT + 12), (80, 92)), 0)
    s.put(tube(8.5, (169, 189), BARREL), 0).put(tube(7.3, (188, end + 1), BARREL), 0)
    teeth(s, 24, 112, (-4, 4), (63, 66), (abs(X) < 5) & (Z < 64))
    for way in (-1, 1):
        teeth(s, 24, 112, beside(way, 8.5, 11), (74, 82), block(beside(way, 10, 12), (FRONT, end), (73, 83)))
    return s, dict(handguard=GUARD, support=(0, 150, 63), under=(0, 158, 63), left=(-11, 164, 78), right=(11, 164, 78))


def senitco_cover():
    """On a hinge where the long guard begins, so that one rail goes from the rear of the gun nearly to its front sight."""
    s = Solid().put(side(5.6, (0, 84), (0, 88), (8, 95), (88, 95), (88, 84)) & (abs(X) + (Z - 84) * 0.35 < 7.4), SATIN)
    s.put(box(4, (8, 118), (95, 98)), SATIN).put(box(5.6, (112, 118), (95, 97)), SATIN).put(cross(1.4, (-6.2, 6.2), 115, 96), STEEL_EDGE)
    s.put(cross(2.2, (-6.4, 6.4), 5, 87), STEEL_EDGE)
    for y in range(14, 48, 12):
        s.paint((abs(X) > 3) & (Z > 87) & (Z < 90) & (Y > y) & (Y < y + 8), GROOVE)
    open_port(s).wear([SATIN], SATIN_EDGE, 0.12, 87)
    teeth(s, 28, 6, (-4, 4), (97, 100), (abs(X) < 5) & (Z > 99) & (Z < 100))
    return s, dict(cover=COVER, sight=(0, 52, 100), **second(52, 120))


def midwife_long_guard():
    """Of one piece with slots on three sides, nearly up to the front sight, and open around the tube of the gas."""
    s, low_to = Solid(), 210
    halves(s, low_to, 178, POLY, 7.6, 12, METAL)
    for hole, left in ((slots("em_lock", 113, 6, Z - 77) & (abs(X) > 3), 5), (slots("em_lock", 113, 6, X) & (Z < 75), 0)):
        s.paint(hole, GROOVE).put(hole & ((abs(X) > 5) if left else (Z < 71)), 0)
    for at in range(FRONT + 16, 172, 11):
        s.paint((abs(X) > 3) & (Y > at) & (Y < at + 7) & (Z > 89) & (Z < 91), GROOVE)
    s.paint((Y > low_to - 2) & (Z < 86) | (Y > 176), POLY_LIGHT).wear([POLY], POLY_LIGHT, 0.08, 88)
    low = lambda y: int(under(METAL, y))
    return around_the_gas(s, low_to), dict(
        handguard=GUARD, support=(0, 150, low(150)), left=(-8, 158, 77), right=(8, 158, 77), under=(0, 158, low(158)))


def senitco_mount():
    """One plate up the left side with a long rail on it, low over the cover."""
    s = clamp(Solid(), (38, 78), SATIN, SATIN_DARK)
    s.put(block((-12, -10), (30, 84), (81, 98)) & outline((38, 81), (78, 81), (84, 98), (30, 98)), SATIN)
    for near, far in ((40, 50), (54, 64), (68, 76)):
        s.put(block((-13, -9), (near, far), (85, 94)), 0)
    s.put(block((-12, 4), (10, 86), (95, 97)), SATIN).put(box(4, (10, 86), (97, 99)), SATIN)
    s.wear([SATIN], SATIN_EDGE, 0.12, 82)
    teeth(s, 19, 10, (-4, 4), (98, 100), (abs(X) < 5) & (Z > 99) & (Z < 100))
    return s, dict(rail=RAIL_AT, sight=(0, 56, 100), **second(56, 84))


def hinge(s, color):
    """What a stock turns on at the left of the receiver, as that of the gun's own."""
    return s.put(box(4.4, (-7, 0), (68, 84)), color).put(((X + 6) ** 2 + (Y + 1) ** 2 < 6) & (Z > 69) & (Z < 83), STEEL_EDGE)


def senitco_stock():
    """A square tube that slides in another, with a pad for the cheek on it and a plate of rubber."""
    s = Solid().put(box(3.6, (-52, -6), (70, 82)), SATIN).put(box(2.8, (-88, -50), (71, 81)), SATIN_EDGE)
    for y in range(-84, -54, 6):                                                     # how far it is out
        s.paint((abs(X) > 2) & (Y > y) & (Y < y + 2) & (Z > 75) & (Z < 77), GROOVE)
    s.put(box(4.4, (-54, -47), (68, 84)), SATIN_DARK).put(cross(2.2, (-6, 6), -50, 72), STEEL_EDGE)
    for y in (-40, -28, -16):
        s.paint((abs(X) > 2) & (Y > y) & (Y < y + 7) & (Z > 74) & (Z < 78), GROOVE)
    # A strut from the plate to the tube, with nothing behind it.
    s.put(side(2.8, (-88, 48), (-88, 42), (-82, 42), (-54, 66), (-54, 71), (-60, 71)), SATIN)
    s.put(box(4.6, (-74, -34), (82, 87)) & (abs(X) + (Z - 83) < 6.4), RUBBER)
    s.put(box(4.4, (-92, -87), (41, 85)), SATIN).put(box(4.6, (-97, -92), (40, 86)), RUBBER)
    s.paint(box(5, (-97, -96), (40, 86)) & ((Z - 0.5) % 4 < 1), POLY_LIGHT).wear([SATIN], SATIN_EDGE, 0.12, 83)
    return hinge(s, SATIN_DARK), dict(stock=STOCK)


def bee_four_stock():
    """Plastic around one large window, on a short arm, and a lever below to slide it."""
    s = Solid().put(side(3.8, (-6, 84), (-88, 84), (-88, 44), (-80, 42), (-50, 62), (-36, 68), (-6, 69)), POLY)
    s.put(side(9, (-56, 73), (-79, 73), (-79, 53), (-74, 52), (-56, 64)), 0)
    s.put(box(4.8, (-84, -34), (76, 85)) & (abs(X) + (Z - 76) * 0.4 < 7), POLY)        # wide, where the cheek is
    s.paint((abs(X) > 3) & (Y > -80) & (Y < -38) & (Z > 76) & (Z < 77), POLY_DARK)
    for y in (-28, -16):                                                             # long slots, as in a handguard
        s.paint((abs(X) > 2.8) & (Y > y) & (Y < y + 9) & (Z > 75) & (Z < 78), GROOVE)
    s.put(side(2.4, (-54, 62), (-36, 68), (-36, 65), (-50, 58)), POLY_DARK)
    s.put(box(4.6, (-91, -88), (42, 85)), RUBBER).paint(box(5, (-91, -90), (42, 85)) & ((Z - 0.5) % 5 < 2), POLY_LIGHT)
    return hinge(s, POLY_DARK), dict(stock=STOCK)


def senitco_grip():
    """Metal with rubber around it, a hook above for the hand, and a wide foot."""
    s = Solid().put(side(4.8, (4, 68), (28, 68), (27, 60), (23, 48), (20, 30), (-3, 31), (1, 44), (4, 54), (1, 61)), SATIN)
    s.put((abs(X) > 3.8) & outline((-4, 46), (24, 46), (21, 34), (-4, 34)) & (abs(X) + abs(Z - 40) * 0.3 > 5.9), 0)
    rubber = outline((4, 57), (24, 57), (21, 34), (0, 35))
    s.paint(rubber, RUBBER).paint(rubber & ((Z - 0.5) % 4 < 1), POLY_LIGHT)
    s.put(side(5.4, (-5, 32), (21, 31), (20, 28), (-4, 28)), SATIN_EDGE)
    return s, dict(grip=GRIP)


def jaymack_grip():
    """Nothing but its edge, and one rib across."""
    s = Solid().put(side(3.8, (8, 68), (28, 68), (26, 58), (19, 29), (-1, 30), (5, 54)), SATIN)
    s.put(side(9, (11, 63), (22.5, 63), (21.5, 57), (19.5, 50), (8.5, 50), (10, 56)), 0)
    s.put(side(9, (7.5, 46), (18.5, 46), (15.5, 34), (4, 34)), 0)
    return s.wear([SATIN], SATIN_EDGE, 0.3, 84), dict(grip=GRIP)


def crabs_hider():
    """Three prongs, open to the front."""
    s = Solid().put(ring(5.2, (192, 222)), BLUED).paint(ring(6, (193, 195)) | ring(6, (201, 202)), BLUED_DARK)
    s.put(ring(6, (204, 223)) & turned(3, 0.3, 0.1), 0).put(ring(2.6, (203, 223)), 0).paint(ring(6, (221, 222)), BLUED_EDGE)
    return s.wear([BLUED], BLUED_EDGE, 0.2, 85), dict(muzzle=(0, END, BARREL), exit=(0, 222, BARREL)), 222


ALL = [senitco_guard, senitco_guard_u, senitco_long_guard, senitco_long_guard_k9, senitco_cover, midwife_long_guard, senitco_mount, senitco_stock, bee_four_stock, senitco_grip, jaymack_grip, crabs_hider]


if __name__ == "__main__":
    for make in ALL:
        write_part(Path(sys.argv[1]) / "items" / make.__name__, make.__name__, *made(make))
