"""The same for the rifles, drawn like those in `../ar15`."""
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent / "ar15"))
import stocks
from voxels import *

BRONZE, BRONZE_DARK, BRONZE_EDGE = ink("#6b5a33"), ink("#4c4025"), ink("#94804c")
END = 220


def luther_stock():
    """For the long tube only: a frame, with a rest for the cheek and a pad that both move."""
    s = Solid()
    s.put(tube(7.6, (-70, -4)), stocks.POLY).put(side(4, (-70, 87), (-98, 87), (-98, 44), (-88, 44), (-60, 70)), stocks.POLY)
    s.put(side(9, (-76, 74), (-92, 74), (-92, 56), (-86, 56)), 0)
    s.put(side(5.4, (-34, 88), (-84, 88), (-84, 93), (-38, 93)), stocks.POLY_LIGHT)                 # for the cheek
    for y in (-46, -72):
        s.put(cross(1.8, (-9, 9), y, 80) & (abs(X) > 6), BRIGHT)
    s.paint((abs(X) > 6) & tube(8, (-66, -10)) & every(10, 5), stocks.POLY_DARK).put(box(3, (-60, -24), (68, 73)), stocks.POLY_DARK)
    s.put(box(3, (-103, -98), (50, 54)) | box(3, (-103, -98), (74, 78)), BRIGHT)                       # the rods of the pad
    return stocks.butt(stocks.bored(s, -73), -107, (38, 90), 5, 5)


def silentco_hider_300():
    """A wider bore, and bronze so that nobody mixes them up."""
    s = Solid().put(tube(5.2, (213, 224)), BRONZE).paint(tube(6, (217, 220)) & around(12, 0.5), BRONZE_DARK).put(tube(5.6, (221, 224)), BRONZE_EDGE)
    s.put(tube(5.2, (224, 241)) & ~tube(3.2, (224, 242)) & around(3, 0.7, 0.4), BRONZE)
    return s.paint(tube(6, (239, 241)), BRONZE_EDGE), 241


def jaymack_brake_300():
    s = Solid().put(tube(5.2, (213, 220)), BRONZE_DARK).put(tube(6, (219, 243)) & (abs(Z - BORE) < 5), BRONZE)
    for y in (223, 232):
        s.put((abs(X) > 2.2) & (abs(Y - y - 2.5 + (abs(X) - 3) * 0.5) < 2.6) & (abs(Z - BORE) < 3.4), 0)
        s.paint((abs(X) < 2.4) & (abs(Y - y - 2.5) < 2.8) & (abs(Z - BORE) < 3.4), GROOVE)
    return s.paint(tube(6.2, (241, 243)), BRONZE_EDGE).paint(tube(6, (215, 216)), GROOVE), 243


def made(make):
    s, exit = make()
    s.put(tube(2.2, (exit - 5, exit + 1)), 0).paint(tube(2.8, (exit - 6, exit - 5)), GROOVE)
    points = dict(muzzle=(0, END, BORE), exit=(0, exit, BORE))
    # The silencer that locks on goes over all of it.
    return s, points | (dict(silencer=(0, END, BORE)) if "brake" in make.__name__ else {})
