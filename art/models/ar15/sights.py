"""Iron sights. Each is two pieces: the rear one, which has the hole to look through, and `front`, with the post.
The game puts that one on whatever goes furthest ahead. What folds down is on them, `rear_leaf` and
`front_leaf`, and the clip `flip` lays both flat, towards each other."""
import sys
from pathlib import Path

from voxels import *

sys.path.append(str(Path(__file__).resolve().parent.parent))
from joints import turning

WHITE = ink("#c9c9c0")
REAR, FRONT = (0, 0, RAIL), (0, 60, RAIL)


def post(s, y, color):
    """Its tip is in the line that one looks along."""
    s.put(box(1, (y - 1, y + 1), (RAIL, LINE)), color)
    return s.paint(box(1, (y - 1, y), (LINE - 1, LINE)), WHITE)


def ears(s, color, w=5):
    """They stand around the post, open at the top."""
    s.put((abs(X) > w - 2) & side(w, (55, 94), (65, 94), (63, 109), (58, 109)), color)
    return s.put(box(w, (54, 66), (RAIL, 95)), color)


def hole(s, y, r, color):
    """A ring around the line that one looks along."""
    s.put(((X ** 2 + (Z - LINE) ** 2) < (r + 1.6) ** 2) & (Y > y) & (Y < y + 2), color)
    return s.put(((X ** 2 + (Z - LINE) ** 2) < r * r) & (Y > y - 1) & (Y < y + 3), 0)


def clamp(s, y, color, dark):
    s.put(box(5, y, (RAIL, 96)), color).put(box(5, y, (RAIL - 2, RAIL)) & (abs(X) > 4), color)
    return s.put(cross(1.8, (4, 7), (y[0] + y[1]) / 2, 93), dark)


def mk4_irons():
    rear = clamp(Solid(), (-6, 10), STEEL, STEEL_EDGE)
    rear.put((abs(X) > 3) & side(5, (-3, 95), (7, 95), (4, 110), (-1, 110)), STEEL)
    rear.put(box(3, (0, 2), (95, 104)), STEEL_DARK).put(cross(2.4, (5, 7), 2, 102), STEEL_EDGE)
    hole(rear, 0, 2.2, STEEL_DARK)
    front = post(ears(Solid(), STEEL), 60, STEEL_EDGE)
    return rear, front


def mk16_handle():
    """The handle that the old ones were carried by. One looks along the top of it."""
    rear = clamp(Solid(), (-24, 34), STEEL, STEEL_EDGE)
    rear.put(side(2.6, (26, 95), (33, 95), (29, 102), (20, 102)), STEEL).put(side(4, (-24, 95), (-8, 95), (-10, 102), (-23, 102)), STEEL)
    rear.put(box(2.6, (-22, 28), (99, 102)), STEEL).put(box(1, (-20, 27), (101, 102)), STEEL_DARK)
    # The hole is on top of its rear end, between two ears.
    rear.put((abs(X) > 3) & side(4.4, (-23, 101), (-13, 101), (-15, 109), (-21, 109)), STEEL)
    rear.put(box(3, (-19, -17), (101, 104)), STEEL_DARK)
    hole(rear, -19, 2.4, STEEL_DARK)
    rear.put(cross(2.8, (4, 6.4), -17, 103), STEEL_EDGE).paint(cross(1.2, (4, 7), -17, 103), GROOVE).put(tube(3.4, (-14, -11), 98), STEEL_EDGE)
    front = Solid().put((abs(X) > 2) & side(4, (55, 92), (65, 92), (62, 110), (58, 110)), STEEL).put(box(4, (55, 65), (RAIL, 96)), STEEL)
    return rear, post(front.wear([STEEL], STEEL_EDGE, 0.4, 61), 60, STEEL_EDGE)


def folding(color, edge, w):
    """They can be laid flat."""
    rear = clamp(Solid(), (-5, 8), STEEL_DARK, STEEL_EDGE)
    rear.put(side(3, (-1, 95), (4, 95), (3, 104), (0, 104)), color)
    hole(rear, 0, 2.4, color)
    front = clamp(Solid(), (54, 66), STEEL_DARK, STEEL_EDGE)
    front.put(box(w, (58, 62), (95, 98)), color).put((abs(X) > w - 1.4) & box(w, (58, 62), (96, 109)), color)
    return rear.wear([color], edge, 0.3, 5), post(front.wear([color], edge, 0.3, 6), 60, STEEL_EDGE)


SIGHTS = {
    "mk4_irons": mk4_irons, "mk16_handle": mk16_handle,
    "novacain_irons": lambda: folding(STEEL, STEEL_EDGE, 4.6), "giselle_irons": lambda: folding(SAND, SAND_EDGE, 4)}
AIM = {"mk4_irons": -2, "mk16_handle": -21, "novacain_irons": -2, "giselle_irons": -2}

NEARER = {"mk4_irons": 38, "mk16_handle": 14, "novacain_irons": 42, "giselle_irons": 42}


# In degrees around x. Each goes down towards the other.
DOWN = dict(rear_leaf=[(0, 0, 0), (-90, 0, 0)], front_leaf=[(0, 0, 0), (90, 0, 0)])


def pieces(name):
    rear, front = SIGHTS[name]()
    # Nearer to each other than on a rifle, as that is how they lie on their tile.
    front.v = np.roll(front.v, -NEARER[name], 1)
    near = -NEARER[name]
    foot = (0, FRONT[1] + near, RAIL)
    made = {"rear": (rear, REAR, dict(sight=REAR)), "front": (front, foot, dict(front=foot))}
    aim = dict(aim=(0, AIM[name], LINE))
    if name == "mk16_handle":
        made["rear"][2].update(aim)
        return made, {}, None
    if name == "mk4_irons":                                                         # its front one is fixed
        made["rear_leaf"] = (cut_off(rear, (Z > 96) & (rear.v == STEEL_DARK)), (0, 1, 96), aim)
        return made, {"rear_leaf": "rear"}, {"flip": turning(1, rear_leaf=DOWN["rear_leaf"])}
    made["rear_leaf"] = (cut_off(rear, (Z > 95) & (rear.v != STEEL_DARK)), (0, 1.5, 96), aim)
    made["front_leaf"] = (cut_off(front, (Z > 95) & (front.v != STEEL_DARK)), (0, 60 + near, 96), {})
    return made, {"rear_leaf": "rear", "front_leaf": "front"}, {"flip": turning(1, **DOWN)}
