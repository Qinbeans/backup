"""What goes on the end of either barrel. All are drawn on one that ends at END, and are wide enough for both rounds."""
from shared import *

END = 220


def mk7_hider():
    """Three open prongs, and a cone behind them for its silencer."""
    s = Solid().put(tube(5, (212, 222)), STEEL).paint(tube(5.4, (214, 218)) & around(6, 0.6), STEEL_DARK).put(tube(5.6, (220, 224)), STEEL_EDGE)
    s.put(tube(5, (224, 240)) & ~tube(2.8, (224, 241)) & around(3, 0.74, 0.35), STEEL)
    return s.paint(tube(5.4, (238, 240)), STEEL_EDGE), 240


def slacks_can():
    """Coyote as the rifle, with a dark sleeve that gets hot first."""
    s = Solid().put(tube(8.4, (218, 284)), COYOTE).put(tube(6.6, (211, 219)), STEEL_DARK).put(tube(7.4, (283, 287)), STEEL_EDGE)
    s.paint(tube(9, (218, 230)) & around(12, 0.5), COYOTE_DARK).paint(tube(9, (232, 233)) | tube(9, (276, 277)), COYOTE_DARK)
    s.paint(tube(9, (240, 270)) & (abs(X) > 4) & (((Y - 0.5) + (Z - 0.5)) % 6 < 1), COYOTE_EDGE)
    for angle in range(4):                                                          # it breathes out ahead, not back
        a = angle * np.pi / 2 + 0.6
        s.paint(((X - 4.6 * np.cos(a)) ** 2 + (Z - BORE - 4.6 * np.sin(a)) ** 2 < 2.4) & (Y > 285), GROOVE)
    return s.wear([COYOTE], COYOTE_EDGE, 0.16, 91), 287


def huntx_brake():
    """Three pairs of wide mouths, slanted back: whoever lies beside it knows."""
    s = Solid().put(tube(5.4, (211, 220)), BLACK).put(box(8.4, (219, 252), (74.6, 85.4)) & (abs(X) + abs(Z - BORE) < 11.6), BLACK)
    for y in (223, 232, 241):
        s.put((abs(X) > 2.2) & (abs(Y - y - 3 + (abs(X) - 4) * 0.5) < 2.4) & (abs(Z - BORE) < 3.8), 0)
        s.paint((abs(X) < 2.4) & (abs(Y - y - 3) < 2.8) & (abs(Z - BORE) < 3.8), GROOVE)
    s.paint(box(9, (251, 252), (70, 90)), BLACK_EDGE).paint(tube(6, (213, 215)), STEEL_EDGE)
    return s.wear([BLACK], BLACK_EDGE, 0.3, 92), 252


def huntx_can():
    """As long as a forearm, and it needs both hands to put on."""
    s = Solid().put(tube(8.8, (216, 302)), OLIVE).put(tube(7, (210, 217)), STEEL_DARK).put(tube(7.8, (301, 305)), STEEL_EDGE)
    for y in (224, 262, 294):
        s.paint(tube(9, (y, y + 2)), OLIVE_DARK)
    s.paint(tube(9, (228, 258)) & around(10, 0.3), OLIVE_DARK)
    return s.wear([OLIVE], OLIVE_EDGE, 0.16, 93), 305


MUZZLES = [mk7_hider, slacks_can, huntx_brake, huntx_can]


def made(make):
    s, exit = make()
    s.put(tube(2, (exit - 5, exit + 1)), 0).paint(tube(2.6, (exit - 6, exit - 5)), GROOVE)
    points = dict(muzzle=(0, END, BORE), exit=(0, exit, BORE))
    if make in (slacks_can, huntx_can):                                             # it goes over the hider or brake
        points["silencer"] = points.pop("muzzle")
    elif make in (mk7_hider, huntx_brake):
        points["silencer"] = points["muzzle"]
    return s, points
