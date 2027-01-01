"""Slots in handguards that rails are screwed to, as on real ones at 2.5 mm a voxel.

- Em-lock: 32 mm long, and one every 40 mm. That is 13 voxels of 16. Four wide, as the real 7 mm would be three, which have no middle.
- Keymood: a round hole of 9.7 mm that goes on ahead as a narrow slot, and one every 20 mm. That is 6 voxels of 8."""
from voxels import Y, np

EVERY, LONG = {"em_lock": 16, "keymood": 8}, {"em_lock": 13, "keymood": 6}


def slots(kind, first, count, off):
    """Where there is a hole. `off` is how far something is from the middle line of the row, to either side."""
    along, off = (Y - first) % EVERY[kind], abs(off)
    here = (Y > first) & (Y < first + EVERY[kind] * count)
    if kind == "em_lock":
        ends = (along < 1) | (along > LONG[kind] - 1)
        return here & (along < LONG[kind]) & (off < 2) & ~(ends & (off > 1))
    ends = (along < 1) | ((along > 3) & (along < 4))
    return here & (((along < 4) & (off < 2) & ~(ends & (off > 1))) | ((along < LONG[kind]) & (off < 1)))
