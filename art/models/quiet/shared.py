"""What the quiet guns in 9x39 are made of. All are in the coordinates of the AR-15s: y towards the muzzle, z up, and the
barrel at BORE."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).parent.parent / "ar15"))
from voxels import *

BLUED, BLUED_EDGE, BLUED_DARK = ink("#26282c"), ink("#474b51"), ink("#181a1d")
POLY, POLY_LIGHT, POLY_DARK = ink("#2a2b2d"), ink("#3b3d40"), ink("#1a1b1c")
WOOD, WOOD_LIGHT, WOOD_DARK = ink("#6d3f22"), ink("#875230"), ink("#4c2a16")
RUBBER, RUBBER_EDGE = ink("#1c1d1e"), ink("#303234")
OLIVE, OLIVE_EDGE, OLIVE_DARK = ink("#484c3a"), ink("#666b52"), ink("#33362a")
WHITE, GLASS = ink("#c9c9c0"), ink("#a8b0a0")
RAIL_TOP = 96                                                       # of a rail that lies on a cover


def pins(s, *at, w=6, r=1.8):
    for y, z in at:
        s.put(cross(r, (-w, w), y, z), BLUED_DARK).paint(cross(r - 0.9, (-w, w), y, z), BLUED_EDGE)
    return s


def slotted(s, y, top, color):
    """A rail along the top."""
    slots = box(4, y, (top - 2, top)) & every(4, 2, y[0] + 1)
    s.put(box(3, y, (top - 4, top - 2)), color).put(box(4, y, (top - 2, top)), color)
    return s.put(slots & (Z > top - 1), 0).paint(slots, GROOVE)


def capsule(r, low, high, y):
    """Round above and below, with straight sides between."""
    away = np.maximum(np.maximum(low - Z, Z - high), 0)
    return (X ** 2 + away ** 2 < r * r) & (Y > y[0]) & (Y < y[1])


def side_rail(s, y, z, x=-6):
    """The dovetail on the left of a gun, that scopes slide onto."""
    s.put(block((x - 2, x), y, z), BLUED)
    s.put(block((x - 2, x - 1), y, (z[0], z[0] + 1)) | block((x - 2, x - 1), y, (z[1] - 1, z[1])), 0)
    return s.paint(block((x - 2, x), y, (z[1] - 2, z[1] - 1)), BLUED_EDGE)


def trigger(y, z):
    s = Solid().put(side(1.6, (y - 2, z + 2), (y + 3, z + 2), (y + 2, z - 4), (y + 4.6, z - 10), (y + 2.6, z - 11), (y - 0.6, z - 4)), BLUED)
    return s.paint(outline((y + 1, z + 2), (y + 3, z + 2), (y + 2, z - 4), (y + 4.6, z - 10), (y + 3, z - 11), (y + 0.8, z - 4)), BLUED_EDGE)


def cartridge(y, z):
    """Short, and nearly all of it is bullet."""
    s = Solid().put(tube(2.4, (y, y + 14), z), BRASS).put(tube(2, (y + 14, y + 16), z), BRASS)
    return s.put(tube(1.8, (y + 16, y + 20), z), COPPER).put(tube(1.1, (y + 20, y + 23), z), COPPER).paint(tube(3, (y, y + 1), z), BRIGHT)


def box_magazine(y, top, foot, lean, color, light, dark):
    """Of polymer, with cuts across it, that one can tell from an AK's in the dark. `lean` is how far the foot is ahead."""
    back, front = y
    at = lambda z, by: by + lean * ((top - z) / (top - foot)) ** 1.6
    s, heights = Solid(), np.linspace(top, foot, 7)
    s.put(side(4.8, *[(at(z, back), z) for z in heights], *[(at(z, front), z) for z in heights[::-1]]), color)
    for z in range(int(foot) + 5, int(top) - 14, 5):
        s.paint((abs(X) > 3) & (abs(Z - z) < 1) & (Y > at(z, back) + 3) & (Y < at(z, front) - 3), dark)
        s.paint((abs(X) > 3) & (abs(Z - z - 1.5) < 0.6) & (Y > at(z, back) + 3) & (Y < at(z, front) - 3), light)
    s.put(box(5.4, (back + lean - 1, front + lean + 1), (foot - 2, foot + 1)), dark)
    return s.put(box(3.4, (back + 2, front - 2), (top - 3, top + 1)), 0).put(box(3, (back + 2, front - 3), (top - 5, top - 3)), light)
