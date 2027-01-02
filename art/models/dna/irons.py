"""Folding sights for a rail, in two pieces like those of the AR-15s: the game puts the front one furthest ahead.
Each has a leaf that the clip `flip` lays flat."""
from shared import *
from sights import DOWN, turning

WHITE = ink("#c9c9c0")


def dna_irons():
    rear, front = Solid(), Solid()
    for s, y in ((rear, 0), (front, 60)):
        s.put(box(5, (y - 6, y + 7), (RAIL, 95)), BLACK).put(box(5, (y - 6, y + 7), (RAIL - 2, RAIL)) & (abs(X) > 4), BLACK)
        s.put(cross(1.7, (4, 7), y, 93), STEEL_EDGE).put(cross(2, (-5, 5), y + 1, 95.5), STEEL)
    rear.put(side(2, (-1, 95), (3, 95), (2, 103), (0, 103)), BLACK)
    ring = X ** 2 + (Z - LINE) ** 2
    rear.put((ring < 18) & (Y > 0) & (Y < 2), BLACK).put((ring < 6.2) & (Y > -1) & (Y < 3), 0)
    front.put(box(4.4, (59, 62), (95, 98)), BLACK).put((abs(X) > 3) & side(4.4, (58, 96), (63, 96), (61.6, 109), (59, 109)), BLACK)
    front.put(box(1, (59, 61), (95, LINE)), BLACK_EDGE).paint(box(1, (59, 60), (LINE - 1, LINE)), WHITE)
    rear.wear([BLACK], BLACK_EDGE, 0.2, 71), front.wear([BLACK], BLACK_EDGE, 0.2, 72)
    leaves = [cut_off(s, (Z > 95) & (s.v != STEEL)) for s in (rear, front)]
    return ({"rear": (rear, (0, 0, RAIL), dict(sight=(0, 0, RAIL))), "front": (front, (0, 60, RAIL), dict(front=(0, 60, RAIL))),
             "rear_leaf": (leaves[0], (0, 1, 95.5), dict(aim=(0, -2, LINE))), "front_leaf": (leaves[1], (0, 61, 95.5), {})},
            {"rear_leaf": "rear", "front_leaf": "front"}, {"flip": turning(1, **DOWN)})
