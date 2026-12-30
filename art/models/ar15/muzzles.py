"""What goes on the end of a barrel. All are drawn on one that ends at END."""
from voxels import *

SHELL, SHELL_DARK, SHELL_EDGE = ink("#6b5f4c"), ink("#4e4537"), ink("#8b7d66")
END = 220


def gate_birdcage():
    s = Solid().put(tube(4.4, (215, 232)), STEEL).put(tube(4.7, (215, 219)), STEEL_EDGE)
    slots = tube(9, (221, 230)) & around(5, 0.42, 0.05) & (Z > BORE - 2.4)           # none at the bottom, for the dust
    return s.put(slots & ~tube(2.6, (221, 230)), 0).paint(tube(2.7, (221, 230)), GROOVE), 232


def novacain_pig():
    """A tin that throws everything ahead."""
    s = Solid().put(tube(6.4, (218, 242)), STEEL).put(tube(4.8, (214, 219)), STEEL_EDGE)
    s.paint(tube(7, (222, 223)) | tube(7, (226, 227)), GROOVE).paint(tube(7, (240, 242)), STEEL_EDGE)
    s.put(tube(4.8, (230, 243)), 0).paint(tube(4.8, (228, 230)), GROOVE)
    return s.put(tube(3.4, (230, 238)) & ~tube(2, (230, 238)), COPPER), 242          # the cone in it, burnt


def shurfire_prong():
    s = Solid().put(tube(4.6, (214, 224)), STEEL_DARK).paint(tube(5, (216, 218)), STEEL_EDGE).put(tube(5.2, (220, 223)), STEEL_DARK)
    s.put(tube(4.4, (223, 238)) & ~tube(2.4, (223, 239)) & around(3, 0.62, 0.02), STEEL_DARK)
    return s.paint(tube(5, (236, 238)), STEEL_EDGE), 238


def titanic_brake():
    """Three chambers that are open to the sides."""
    s = Solid().put(tube(5, (214, 219)), STEEL_DARK).put(box(4.6, (218, 242), (75, 85)), GREY)
    for y in (221, 228, 235):
        s.put(box(9, (y, y + 4), (77, 83)) & (abs(X) > 1.6), 0).put(box(2.6, (y, y + 4), (83, 90)), 0)
        s.paint(box(1.7, (y, y + 4), (77, 83)), GROOVE)
    return s.paint(box(5, (240, 242), (70, 90)) | box(5, (218, 219), (70, 90)), BRIGHT), 242


def shurfire_hush():
    s = Solid().put(tube(7.6, (212, 276)), SHELL).put(tube(6.8, (209, 278)), STEEL_DARK)
    s.paint(tube(8, (212, 222)) & around(14, 0.4), SHELL_DARK).paint(tube(8, (222, 224)) | tube(8, (270, 271)), SHELL_DARK)
    return s.paint(tube(8, (225, 226)), SHELL_EDGE).paint(tube(7, (276, 278)) & around(8, 0.35), GREY), 278


MUZZLES = [gate_birdcage, novacain_pig, shurfire_prong, titanic_brake, shurfire_hush]


def made(make):
    s, exit = make()
    s.put(tube(1.5, (exit - 5, exit + 1)), 0).paint(tube(2, (exit - 6, exit - 5)), GROOVE)
    points = dict(muzzle=(0, END, BORE), exit=(0, exit, BORE))
    if make is shurfire_hush:                                                       # it goes over the prong
        points["silencer"] = points.pop("muzzle")
    elif make is shurfire_prong:
        points["silencer"] = points["muzzle"]
    return s, points
