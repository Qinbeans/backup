"""Short pieces of rail that are screwed into the slots of a handguard, with the same teeth as any other rail. Usage: make.py PACK

A handguard has Em-lock or Keymood slots (../ar15/slots.py). Each section is drawn below a handguard, where its point `under` is the
rear end of the first slot that it takes, on the surface. In `left` and `right` are the same ones turned to the sides.
The real ones: 63 and 124 mm for five and eleven slots of rail, and 51 mm and more for the older kind."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ar15"))
from slots import EVERY
from voxels import *

BLACK, BLACK_EDGE, BLACK_DARK = ink("#2b2d30"), ink("#45484d"), ink("#1a1b1d")
ASH, ASH_EDGE, ASH_DARK = ink("#4f5358"), ink("#74797f"), ink("#33363a")
# The surface that they lie on, and how thick they are.
AT, THICK = 76, 4
# Where each begins and ends along the gun, from the rear end of its first slot, and in which of the slots it has a screw.
SECTIONS = {
    "em_lock_short_rail": ("em_lock", (1, 27), (0, 1)), "em_lock_long_rail": ("em_lock", (-3, 47), (0, 1, 2)),
    "keymood_short_rail": ("keymood", (0, 22), (0, 2)), "keymood_long_rail": ("keymood", (-2, 40), (0, 2, 4))}


def section(kind, y, screws):
    s, is_new = Solid(), kind == "em_lock"
    plain, edge, dark = (BLACK, BLACK_EDGE, BLACK_DARK) if is_new else (ASH, ASH_EDGE, ASH_DARK)
    s.put(box(4, y, (AT - 1, AT)), plain).put(box(3, y, (AT - 2, AT - 1)), dark).put(box(4, y, (AT - THICK, AT - 2)), plain)
    teeth = (Y - y[0]) % 4 < 2
    s.put(~teeth & (Z < AT - THICK + 1), 0).paint(~teeth & (Z < AT - 2), dark).paint(teeth & (Z < AT - THICK + 1) & (abs(X) > 3), edge)
    if is_new:                                                                      # slanted at its ends, so that nothing catches on it
        for end in y:
            s.put((abs(Y - end) < 1) & (abs(X) > 3) & (Z < AT - 2), 0)
    for at in screws:
        first = EVERY[kind] * at
        middle = first + (6.5 if is_new else 3)
        # What is inside the slot: a bar that turns across it, or a round nut that slides ahead.
        if is_new:
            s.put(box(2, (first + 2, first + 11), (AT, AT + 2)), STEEL_DARK)
        else:
            s.put(box(1, (first + 1, first + 6), (AT, AT + 1)), STEEL).put(box(1, (first + 1, first + 3), (AT + 1, AT + 2)), STEEL)
        s.paint((X ** 2 + (Y - middle) ** 2 < 5) & (Z < AT - 2), GROOVE).paint((X ** 2 + (Y - middle) ** 2 < 2) & (Z < AT - 2), BRIGHT)
    return s


def turned(s, way):
    """From below to the right (1) or to the left (-1): what was down is out. The point is then at (0, 0, AT)."""
    cells, (x, y, z) = s.cells()
    # Across it becomes up and down, and what is below the surface goes out to the side.
    cells = cells.transpose(2, 1, 0)
    out = z - AT
    if way > 0:
        cells, out = cells[::-1], -(out + cells.shape[0])
    own = Solid()
    low = np.array([out, y, AT + x]) - LOW
    own.v[tuple(slice(a, a + n) for a, n in zip(low, cells.shape))] = cells
    return own


def main(pack):
    for name, made in SECTIONS.items():
        folder, s = Path(pack) / "items" / name, section(*made)
        write_part(folder, name, s, dict(under=(0, 0, AT)))
        for side, way in (("left", -1), ("right", 1)):
            write_part(folder / side, side, turned(s, way), {side: (0, 0, AT)})


if __name__ == "__main__":
    main(sys.argv[1])
