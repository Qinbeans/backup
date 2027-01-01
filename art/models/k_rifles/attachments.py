"""What others make for these guns. Each goes only on the ones that docs/research/2026-12-28-new-guns.md says it does.

Drawn on the K47, those for the short one on the K74U. What goes on a muzzle is drawn on a barrel that ends at END."""
from muzzles import END, ring, turned
from shared import *
from slots import slots

PEAR, PEAR_LIGHT, PEAR_DARK = ink("#5a6150"), ink("#767d69"), ink("#444a3c")
BRASSY = ink("#9a7c3e")


def clamp(s, y, color, dark):
    """Around the rail on the left, with a lever that locks it."""
    s.put(block((-12, -9), y, (69, 82)), color).put(block((-10, -7), y, (69, 71)) | block((-10, -7), y, (80, 82)), color)
    s.put(cross(3, (-14, -12), y[0] + 8, 75), STEEL).put(block((-14, -12), (y[0] + 8, y[0] + 24), (74, 77)), STEEL_EDGE)
    return s.paint(block((-13, -11), (y[1] - 4, y[1] - 2), (69, 82)), dark)


def midwife_mount():
    """An arm up the left side, and a rail over the cover, low enough that the gun's own sights work above it."""
    s = clamp(Solid(), (38, 78), BLUED, BLUED_DARK)
    s.put(block((-12, -10), (42, 74), (81, 98)), BLUED).put(block((-13, -9), (50, 66), (85, 93)), 0)
    s.put(block((-12, 4), (28, 88), (95, 98)), BLUED).put(box(4, (28, 88), (98, 100)), BLUED)
    s.put(box(5, (28, 88), (99, 100)) & every(4, 2), 0).paint(box(4, (28, 88), (98, 99)) & every(4, 2), GROOVE)
    return s.wear([BLUED], BLUED_EDGE, 0.12, 71), dict(rail=RAIL_AT, sight=(0, 48, 100))


def kobold_dot():
    """A small roof over a window, on an arm that reaches over the gun."""
    s = clamp(Solid(), (38, 78), PEAR, PEAR_DARK)
    s.put(block((-12, -9), (44, 72), (81, 99)), PEAR).put(block((-12, 6), (40, 80), (96, 101)), PEAR)
    s.paint(block((-12, 7), (40, 80), (100, 101)), PEAR_LIGHT).put(cross(3, (6, 9), 48, 98), PEAR_DARK)                    # its battery
    s.put(box(6, (62, 82), (101, 114)), PEAR).put(box(4, (60, 84), (101, 111)), 0)
    s.put(outline((60, 101), (68, 101), (62, 114), (60, 114)) & (abs(X) < 7), 0)
    s.paint(box(6, (62, 82), (113, 114)), PEAR_LIGHT).put(box(4, (76, 77), (101, 111)), GLASS)
    return s.wear([PEAR], PEAR_LIGHT, 0.12, 72), dict(rail=RAIL_AT, aim=(0, 76, 106))


def peso_scope():
    """Four times, for a rifle of that country: a long rubber cup behind and one knob on top."""
    s, z = clamp(Solid(), (38, 78), PEAR, PEAR_DARK), 111
    at = lambda r, y: tube(r, y, z)
    s.put(block((-12, -8), (44, 72), (81, 106)), PEAR).put(block((-12, 0), (44, 72), (99, 106)), PEAR)
    s.put(at(6, (20, 104)), PEAR).put(at(7.6, (4, 26)), RUBBER).put(at(8, (0, 6)), RUBBER).put(at(7.4, (26, 36)), PEAR)
    for y in (10, 14, 18, 22):
        s.paint(at(9, (y, y + 1)), POLY_LIGHT)
    s.put(box(7, (48, 66), (104, 117)), PEAR).put((X ** 2 + (Y - 57) ** 2 < 26) & (Z > 116) & (Z < 120), PEAR_DARK)
    s.paint((X ** 2 + (Y - 57) ** 2 < 5) & (Z > 119), WHITE).put(cross(4.4, (6, 11), 57, z), PEAR_DARK)
    s.put(at(7.1, (84, 116)), PEAR).paint(at(8, (113, 116)), PEAR_DARK).put(block((3, 7), (38, 48), (99, 106)), PEAR_DARK)  # its lamp
    s.put(at(5.9, (110, 117)), 0).put(at(5.9, (109, 110)), GROOVE).put(at(6.6, (-1, 3)), 0).put(at(6.6, (2, 3)), GROOVE)
    return s, dict(rail=RAIL_AT, aim=(0, 12, z))


def woolverine_can():
    """Straight and plain with a thick foot, as on the ones that these guns had first."""
    s = Solid().put(ring(7.6, (192, 266)), BLUED).put(ring(9.4, (194, 206)), BLUED).paint(ring(10, (195, 205)) & turned(16, 0.5), BLUED_DARK)
    s.put(ring(6.6, (265, 268)), BLUED_EDGE).paint(ring(8, (240, 241)) | ring(8, (244, 245)), BLUED_DARK)
    return s.wear([BLUED], BLUED_EDGE, 0.14, 73), dict(muzzle=(0, END, BARREL), exit=(0, 268, BARREL)), 268


def two_mouths(collar):
    """The brake with two large mouths on each side. The collar is for a can, or plain."""
    s = Solid().put(ring(5, (192, 224)), STEEL).put(ring(5.8, (203, 224)), STEEL).paint(ring(6, (223, 224)), STEEL_EDGE)
    s.paint(ring(6, (192, 200)) & every(2, 1), STEEL_EDGE if collar else STEEL_DARK)
    for y in (207, 215):
        s.put((abs(X) > 1.6) & (Y > y) & (Y < y + 5) & (abs(Z - BARREL) < 3.6), 0).paint((abs(X) < 2.4) & (Y > y) & (Y < y + 5) & (abs(Z - BARREL) < 3.6), GROOVE)
    at = (0, END, BARREL)
    return s, dict(muzzle=at, exit=(0, 224, BARREL)) | (dict(silencer=at) if collar else {}), 224


def jaymack_brake_k47():
    return two_mouths(True)


def jaymack_brake_k74():
    return two_mouths(False)


def railed(low_to, high_to, first, count, shape=halves, behind=12):
    """Metal in two halves with slots, for a hand and for what hangs on it."""
    s, middle = shape(Solid(), low_to, high_to, POLY, 7.6, behind, METAL), (FRONT + low_to) // 2
    for hole, left in ((slots("em_lock", first, count, Z - 77) & (abs(X) > 3), 5), (slots("em_lock", first, count, X) & (Z < 75), 0)):
        s.paint(hole, GROOVE).put(hole & ((abs(X) > 5) if left else (Z < 71)), 0)
    for at in range(FRONT + 16, high_to - 6, 11):
        s.paint((abs(X) > 3) & (Y > at) & (Y < at + 7) & (Z > 89) & (Z < 91), GROOVE)
    s.paint((Y > low_to - 2) & (Z < 86) | (Y > high_to - 2), POLY_LIGHT).wear([POLY], POLY_LIGHT, 0.08, 74)
    low = lambda y: int(under(METAL, y))
    return hollow(s, low_to, high_to, behind), dict(
        handguard=GUARD, support=(0, middle, low(middle)), left=(-8, middle + 8, 77), right=(8, middle + 8, 77), under=(0, middle + 4, low(middle + 4)))


def midwife_guard():
    return railed(164, 165, 113, 3)


def jaymack_guard():
    """Two slots in a row, as on the real one."""
    return railed(159, 159, 118, 2, closed, 8)


def marshall_stock():
    """Hollow plastic that slides in and out, on a hinge that takes it to the right."""
    s = Solid().put(side(3.8, (-8, 84), (-86, 82), (-86, 43), (-78, 42), (-62, 62), (-8, 69)), POLY)
    s.put(side(9, (-20, 76), (-54, 75), (-54, 71), (-20, 74)), 0).put((abs(X) > 2.8) & outline((-60, 78), (-80, 77), (-80, 51), (-64, 68)), 0)
    s.put(box(4.6, (-10, 0), (68, 85)), POLY_DARK).put(((X - 6) ** 2 + (Y + 1) ** 2 < 6) & (Z > 69) & (Z < 83), STEEL_EDGE)
    s.put(box(4.4, (-90, -85), (41, 83)), RUBBER).paint(box(5, (-90, -89), (41, 83)) & ((Z - 0.5) % 4 < 1), POLY_LIGHT)
    s.paint((abs(X) > 3) & (Y > -58) & (Y < -10) & (Z > 79) & (Z < 80), POLY_LIGHT)
    return s, dict(stock=STOCK)


def algae_trigger():
    return Solid().put(side(1.6, (40, 70), (45, 70), (44, 63), (46, 59), (43.6, 57), (41, 62)), BRIGHT), dict(trigger=TRIGGER)


def dtt_k47():
    return trigger(RED, True), dict(trigger=TRIGGER)


ALL = [midwife_mount, kobold_dot, peso_scope, woolverine_can, jaymack_brake_k47, jaymack_brake_k74, midwife_guard, jaymack_guard,
       marshall_stock, algae_trigger, dtt_k47]


def made(make):
    s, points, *end = make()
    for end in end:
        s.put(ring(2, (end - 6, end + 1)), 0).paint(ring(2.6, (end - 7, end - 6)), GROOVE)
    return s, points
