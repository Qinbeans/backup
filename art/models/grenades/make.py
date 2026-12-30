"""make.py PACK: the grenades, as large as docs/research/2026-12-30-explosives.md says."""
import sys
from pathlib import Path

from shapes import *

STEEL, STEEL_DARK, STEEL_EDGE = "#6d7076", "#4a4c51", "#94989e"
BLACK, YELLOW, YELLOW_DARK = "#1b1c1c", "#d8ac38", "#a98228"


def fuse(thing, neck, top, wide=4.0):
    """What sits on top of all of them."""
    thing.add(rod(wide, neck, top), STEEL, STEEL_DARK)
    thing.add(rod(wide + 1.0, neck, neck + 2), STEEL_DARK)


def lever(thing, points, shades, wide=3.0):
    thing.add(line(points, 1.1, wide) & (thing.state != LIVE), *shades)


def pin(thing, at, r=5.0):
    is_in = thing.state == WHOLE
    thing.add(is_in & block((-6.5, 6.5), (at[0] - 0.8, at[0] + 0.8), (at[1] - 0.8, at[1] + 0.8)), STEEL_EDGE)
    thing.add(is_in & ring(r, 0.95, (at[0], at[1] - r), 6.6), STEEL_EDGE, STEEL)


def mk2(state=WHOLE):
    """Cast iron in deep squares, olive, with a yellow ring at the neck."""
    one = Thing(state, 1)
    green, dark = ("#59643a", "#525c35", "#606b40"), ("#333a22", "#2e3520")
    one.add(ball(18.5, 11.6, 18.5, 2.4), *green)
    rows, columns = (Z - 1.5) % 6.4 < 1.7, (TURN * 8 + 0.5) % 1.0 < 0.2
    shell = OUT > 9.4 * np.sqrt(np.clip(1 - abs((Z - 18.5) / 18.5) ** 2.4, 0, 1))
    one.cut((rows | columns) & shell & (Z < 34) & (OUT > 3))
    one.paint((rows | columns) & (Z < 34), *dark)
    one.add(rod(5.6, 34, 37.5), YELLOW, YELLOW_DARK)
    fuse(one, 37, 44)
    lever(one, [(-3.5, 44.6), (5, 44.6), (10.6, 38), (12.8, 26), (12.8, 12)], green)
    pin(one, (-2.5, 41.5))
    return one


def mk67(state=WHOLE):
    """A smooth ball with yellow letters."""
    one = Thing(state, 2)
    green, dark = ("#54613c", "#4e5a37", "#5a6741"), ("#39432a",)
    one.add(ball(12.8, 12.8, 12.8, 2.1), *green)
    one.paint(abs(Z - 13) < 0.6, *dark)
    letters = (abs(Z - 17.5) < 1.6) & ((TURN * 40) % 1.0 < 0.55) & ((TURN * 40 // 1) % 5 != 0)
    one.paint(letters & (OUT > 9), YELLOW)
    one.shaded(dark, 0.18, 7)
    fuse(one, 24.5, 33, 4.4)
    lever(one, [(-4, 33.6), (5, 33.6), (11.5, 28.5), (14, 20), (14.2, 6)], ("#6a7059", "#5f6550"))
    pin(one, (-3, 29.8), 5.4)
    return one


def g5(state=WHOLE):
    """A plain egg of two halves of thin steel, with a tall thin fuse."""
    one = Thing(state, 3)
    green, dark = ("#4c5f3b", "#475a37", "#526540"), ("#303d26",)
    one.add(ball(15.5, 11.6, 15.5, 2.3), *green)
    one.add(ball(1.4, 12.4, 15.5, 6), "#3e4d30")
    one.shaded(dark, 0.2, 8)
    one.add(rod(5.2, 29.5, 32), "#3e4d30")
    fuse(one, 32, 43, 3.3)
    one.add(rod(2.2, 43, 46.5), STEEL_DARK)
    lever(one, [(-3, 43.5), (4.5, 43.5), (7.5, 38), (12.4, 26), (13, 8)], ("#8b8f86", "#7d8179"), 2.6)
    pin(one, (-2, 38.5))
    return one


def impact(one, metal, dark):
    """The wide fuse of those that go off on impact."""
    one.add(rod(6.6, 32, 38), *metal)
    one.paint(rod(8, 32, 38) & ((TURN * 14) % 1.0 < 0.35) & (OUT > 5.4), *dark)
    one.add(rod(4.6, 38, 43.5), STEEL_DARK, "#53565b")
    lever(one, [(-4, 44.2), (4.5, 44.2), (8.6, 38), (13.6, 27), (14, 12)], ("#a3a69f", "#93968f"), 2.8)
    pin(one, (-3, 40.6), 4.6)


def gn(state=WHOLE):
    """Light metal, smooth, with one belt."""
    one = Thing(state, 4)
    metal, dark = ("#8d958a", "#868e83", "#959d92"), ("#5d645b", "#565d55")
    one.add(ball(16.3, 11.9, 16.3, 2.5), *metal)
    one.paint(abs(Z - 16.3) < 1.1, *dark)
    one.paint(abs(Z - 24.4) < 1.0, "#b0482e")
    one.shaded(dark, 0.14, 8)
    impact(one, ("#7b837a", "#737b72"), dark)
    return one


def go(state=WHOLE):
    """The heavy one: two shells of steel that are notched all over."""
    one = Thing(state, 5)
    metal, dark = ("#4f5c42", "#49553d", "#566347"), ("#2d3526", "#293022")
    one.add(ball(16.3, 12.3, 16.3, 3.0), *metal)
    notch = ((Z + 0.4) % 4.4 < 1.3) | ((TURN * 14 + (Z // 4.4) * 0.5) % 1.0 < 0.22)
    one.paint(notch & (OUT > 6), *dark)
    one.cut(notch & (OUT > 11.5))
    one.add(ball(1.7, 13.0, 16.3, 8), "#39432f")
    impact(one, ("#434e39", "#3e4835"), dark)
    return one


def mk11(state=WHOLE):
    """A tin of plastic without anything around it that could fly, black with yellow stripes."""
    one = Thing(state, 6)
    plastic, dark = ("#30332f", "#2b2e2a", "#353834"), ("#1e201d",)
    one.add(rod(10.6, 0, 37), *plastic)
    one.add(rod(9.4, 37, 39), *plastic)
    one.paint(((TURN * 18) % 1.0 < 0.3) & (Z > 3) & (Z < 24) & (OUT > 9.6), *dark)
    one.add(rod(11.4, 0, 2.2) | rod(11.4, 34, 36.4), *dark)
    one.paint(((abs(Z - 27) < 1.1) | (abs(Z - 31) < 1.1)) & (OUT > 9.4), YELLOW, YELLOW_DARK)
    fuse(one, 39, 47, 4.2)
    lever(one, [(-4, 47.6), (5, 47.6), (10.6, 42), (13, 33), (13, 16)], ("#6a7059", "#5f6550"))
    pin(one, (-3, 44))
    return one


ALL = (mk2, mk67, g5, gn, go, mk11)

if __name__ == "__main__":
    items = Path(sys.argv[1]) / "items"
    for make in ALL:
        name = make.__name__
        make().save(items / name, name)
        # In a hand that holds the lever down, and as it flies: that has sprung off.
        make(PULLED).save(items / name / "pulled", "pulled")
        make(LIVE).save(items / name / "live", "live")
