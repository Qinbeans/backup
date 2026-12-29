"""What goes on the end of a barrel, of 5.56 or .300. All are drawn on one that ends at END."""
from shared import *

END = 220
SAND_CAN, SAND_CAN_DARK, SAND_CAN_EDGE = ink("#7d6a48"), ink("#5f5037"), ink("#9b8661")


def silentco_hider():
    """Three thick prongs, and teeth around its foot for a silencer that locks on."""
    s = Solid().put(tube(4.9, (213, 224)), STEEL).paint(tube(5, (217, 220)) & around(12, 0.5), STEEL_DARK).put(tube(5.4, (221, 224)), STEEL_EDGE)
    s.put(tube(4.8, (224, 239)) & ~tube(2.8, (224, 240)) & around(3, 0.7, 0.4), STEEL)
    return s.paint(tube(5, (237, 239)), STEEL_EDGE), 239


def jaymack_brake():
    """Two wide mouths to the sides, cut slanted, and a cone behind them."""
    s = Solid().put(tube(5, (213, 220)), GREY).put(tube(5.8, (219, 241)) & (abs(Z - BORE) < 5), BLACK_EDGE)
    for y in (223, 231):
        s.put((abs(X) > 1.8) & (abs(Y - y - 2.5 + (abs(X) - 3) * 0.5) < 2.4) & (abs(Z - BORE) < 3.4), 0)
        s.paint((abs(X) < 2) & (abs(Y - y - 2.5) < 2.6) & (abs(Z - BORE) < 3.4), GROOVE)
    return s.paint(tube(6, (239, 241)), BRIGHT).paint(tube(6, (215, 216)), GROOVE), 241


def sandbag_can():
    """Short and as thick as a bean tin."""
    s = Solid().put(tube(8.2, (216, 280)), SAND_CAN).put(tube(7.2, (211, 217)), STEEL_DARK).put(tube(7.4, (279, 283)), STEEL)
    s.paint(tube(9, (217, 227)) & around(16, 0.42), SAND_CAN_DARK).paint(tube(9, (229, 230)) | tube(9, (272, 273)), SAND_CAN_DARK)
    for y in range(236, 268, 8):                                                    # flats along it
        s.put((abs(X) > 7) & (abs(X) < 9) & (Y > y) & (Y < y + 5) & (abs(Z - BORE) < 3), SAND_CAN_DARK)
    return s.wear([SAND_CAN], SAND_CAN_EDGE, 0.2, 61).paint(tube(8, (281, 283)) & around(3, 0.4), GROOVE), 283


MUZZLES = [silentco_hider, jaymack_brake, sandbag_can]


def made(make):
    s, exit = make()
    s.put(tube(1.8, (exit - 5, exit + 1)), 0).paint(tube(2.4, (exit - 6, exit - 5)), GROOVE)
    points = dict(muzzle=(0, END, BORE), exit=(0, exit, BORE))
    if make is sandbag_can:                                                         # it goes over the brake
        points["silencer"] = points.pop("muzzle")
    elif make is jaymack_brake:
        points["silencer"] = points["muzzle"]
    return s, points
