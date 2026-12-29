"""What closes the receivers from above. How the real ones are held is in docs/research/2026-12-28-new-guns.md.

A plain one hooks in at the front and snaps over the end of the spring. The leaf of the rear sight comes and goes with it, as a
cover on a hinge takes its place."""
from shared import *


def shell(color, edge, to=88):
    """Pressed sheet metal, with a hole for the port."""
    s = Solid().put(side(5.8, (0, 84), (3, 89), (12, 95), (to, 95), (to, 84)) & (X ** 2 / 34 + (Z - 82) ** 2 / 172 < 1), color)
    s.paint(side(6, (0, 84), (3, 89), (4, 89), (1, 84)), edge).paint(box(6, (to - 2, to), (84, 96)), edge)
    return s


def open_port(s):
    s.put(block((2, 8), (54, 90), (80, 89)), 0).paint(block((1, 2), (54, 90), (80, 89)), GROOVE)
    return s.put(box(1.6, (0, 90), (83, 87)), 0).put(box(2.6, (-2, 2), (83, 90)), 0)                                     # the spring and its button


def smooth_cover():
    s = shell(BLUED, BLUED_EDGE).paint((abs(X) < 1) & (Y > 14) & (Y < 84) & (Z > 94), BLUED_EDGE)
    return open_port(s).wear([BLUED], BLUED_EDGE, 0.10, 12)


def ribbed_cover():
    """With ribs pressed across it, so that thinner metal will do."""
    s = shell(BLUED, BLUED_EDGE)
    for y in range(18, 84, 10):
        s.paint((abs(X) < 6) & (Y > y) & (Y < y + 2) & (Z > 87), BLUED_EDGE).paint((abs(X) < 6) & (Y > y + 2) & (Y < y + 3) & (Z > 87), BLUED_DARK)
    return open_port(s).wear([BLUED], BLUED_EDGE, 0.10, 13)


def k47_cover():
    return leaf(smooth_cover(), NOTCH)


def k74_cover():
    return leaf(ribbed_cover(), NOTCH)


def k74u_cover():
    """It has the rear sight on it, and does not come off by itself: it turns up around a hinge."""
    return flip(ribbed_cover(), 62)


def k9_cover():
    return leaf(smooth_cover(), NOTCH)


def second(sight, front):
    """Where a second sight goes, behind the first one or, with a magnifier there, ahead of it."""
    return dict(magnifier=(0, sight - 28, 100), canted=(0, sight - 32, 100), canted_front=(0, front - 9, 100))


def rail(s, back, front, color):
    s.put(box(4, (back, front), (94, 100)), color)
    return s.put(box(5, (back, front), (99, 100)) & every(4, 2), 0).paint(box(4, (back, front), (98, 99)) & every(4, 2), GROOVE)


def fib_cover():
    """Held as a plain one is, with a small wheel at its end that takes the play out of it. The gun keeps its sights."""
    s = rail(shell(POLY, POLY_LIGHT), 10, 84, POLY)
    s.paint((abs(X) > 3) & (Z > 87) & (Z < 89) & (Y > 14) & (Y < 50), POLY_DARK).put(cross(2.4, (-6.4, 6.4), 7, 88), STEEL_EDGE)
    open_port(s).wear([POLY], POLY_LIGHT, 0.08, 75)
    return leaf(s, NOTCH), dict(cover=COVER, sight=(0, 56, 100), **second(56, 84))


def hinged(back, front, pin, notch):
    """Milled, straight and full of holes. A fork takes the place of the rear sight, and a cam behind pulls it tight."""
    s = Solid().put(side(5.6, (0, 84), (0, 88), (8, 96), (88, 96), (88, 84)) & (abs(X) + (Z - 84) * 0.35 < 7.4), POLY)
    s.put(box(5.6, (86, pin + 4), (91, 96)), POLY).put(box(3.6, (86, front), (95, 97)), POLY)
    s.put(cross(2.2, (-6.4, 6.4), pin, 93), STEEL_EDGE).put(cross(2.6, (-6.4, 6.4), 5, 87), STEEL).paint(cross(1, (-7, 7), 5, 87), GROOVE)
    rail(s, back, front, POLY)
    for y in range(16, 46, 10):
        s.paint((abs(X) > 3) & (Z > 87) & (Z < 91) & (Y > y) & (Y < y + 6), GROOVE)
    # Low, for when nothing is on the rail or its light is out.
    s.put(box(4, (notch, notch + 3), (99, LINE + 1)), POLY_DARK).put(box(1.6, (notch - 1, notch + 4), (LINE - 3, LINE + 2)), 0)
    return open_port(s).wear([POLY], POLY_LIGHT, 0.12, 76)


def hind_leg_cover():
    return hinged(6, 106, 104, NOTCH + 8), dict(cover=COVER, sight=(0, 52, 100), **second(52, 104))


def hind_leg_u_cover():
    """The same on the hinge that the short one has anyway, further back and with a rail as short as the gun."""
    return hinged(6, 92, 101, 86), dict(cover=COVER, sight=(0, 50, 100), **second(50, 92))


OWN = {"k47": k47_cover, "k74": k74_cover, "k74u": k74u_cover, "k9": k9_cover}
ALL = [fib_cover, hind_leg_cover, hind_leg_u_cover]
