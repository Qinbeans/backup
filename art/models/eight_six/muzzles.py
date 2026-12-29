"""What goes on the end of a barrel for 8.6. All are drawn on one that ends at END."""
from common import *

END = 220


def bomb(main, edge):
    """Round and short, with a cone that a silencer sits on, and holes all around."""
    s = Solid().put(tube(4.2, (212, 217)), main)
    for y in range(217, 224):
        s.put(tube(4.2 + (y - 216) * 0.26, (y, y + 1)), main)
    s.put(tube(5.6, (224, 235)), main).paint(tube(6, (234, 235)) | tube(6, (224, 225)), edge)
    for y in (227.5, 231.5):
        s.paint(tube(6, (y - 1.4, y + 1.4)) & ~tube(4.4, (0, 300)) & around(6, 0.5, 0.25 if y > 230 else 0), GROOVE)
    return s, 235


def sherry_bomb():
    return bomb(STAINLESS_DARK, STAINLESS_EDGE)


def sherry_bomb_xrc():
    return bomb(STEEL_EDGE, BRIGHT)


def pork_shop():
    """As thick as a wrist, and lighter than it looks."""
    s = Solid().put(tube(8.8, (216, 299)), BLACK).put(tube(6.6, (211, 217)), STEEL_DARK)
    for y in range(226, 292, 13):
        s.paint(tube(9, (y, y + 1)), BLACK_DARK)
    s.paint(tube(9, (217, 224)) & around(14, 0.5), BLACK_DARK).paint(tube(9, (297, 299)), VIOLET)
    return s.wear([BLACK], BLACK_EDGE, 0.2, 191), 299


MUZZLES = [sherry_bomb, sherry_bomb_xrc, pork_shop]


def made(make):
    s, exit = make()
    s.put(tube(2, (exit - 5, exit + 1)), 0).paint(tube(2.6, (exit - 6, exit - 5)), GROOVE)
    points = dict(muzzle=(0, END, BORE), exit=(0, exit, BORE))
    if make is pork_shop:
        points["silencer"] = points.pop("muzzle")
    else:
        points["silencer"] = points["muzzle"]
    return s, points
