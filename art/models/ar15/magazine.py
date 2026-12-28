"""The magazine that fits all of them, and the round on top of it."""
from voxels import *

JOINT = (0, 62, 50)
ALU, ALU_EDGE, ALU_DARK = ink("#4b4f52"), ink("#6b7073"), ink("#3a3d40")


def magazine():
    """Straight in the gun, and bent forward below."""
    s = Solid()
    s.put(side(4.4, (50.6, 72), (73.4, 72), (73.4, 40), (76, 22), (80, 5), (58, 1), (53, 20), (50.6, 40)), ALU)
    for y in (56, 62, 68):                                                          # pressed ribs
        s.paint((abs(X) > 3) & outline((y - 1, 46), (y + 1, 46), (y + 1.4, 38), (y + 3.6, 22), (y + 7, 8), (y + 5, 7.6), (y + 1.4, 22), (y - 1, 38)), ALU_EDGE)
        s.paint((abs(X) > 3) & outline((y + 1, 46), (y + 2, 46), (y + 2.4, 38), (y + 4.6, 22), (y + 8, 8), (y + 7, 7.8), (y + 3.6, 22), (y + 1.4, 38)), ALU_DARK)
    s.put(side(5, (81, 5), (81.6, 2.4), (57.4, -2), (57, 1)), ALU_DARK)              # the floor plate
    s.put(box(3, (52, 73), (69, 73)), 0).put(box(2.6, (52, 72), (67, 69)), GREEN)    # what lifts the rounds
    return s.wear([ALU], ALU_EDGE, 0.3, 30)


def cartridge():
    s = Solid().put(tube(1.9, (52, 65), 71), BRASS).put(tube(1.4, (64, 68), 71), BRASS).put(tube(1, (68, 72), 71), COPPER)
    return s.paint(tube(2, (52, 53), 71), COPPER)


ROUND = (0, 52, 71)
