"""What each of these guns has on the end of its barrel. All are drawn on one that ends at END."""
from shared import *

END = 200


def ring(r, y, x=0.0):
    return tube(r, y, BARREL, x)


def turned(count, share, turn=0.0):
    angle = np.arctan2(Z - BARREL, X + 0.0) / (2 * np.pi) + turn
    return (angle * count) % 1.0 < share


def k47_slant():
    """A short pipe, cut so that the gas pushes the muzzle down."""
    s = Solid().put(ring(4.6, (194, 205)) | ring(4.6, (204, 214)) & (Y < 205 + (BARREL + 4 - Z)), BLUED)
    return s.put(ring(2.4, (203, 215)), 0).paint(ring(5, (194, 195)), BLUED_DARK), 214


def k74_brake():
    """Long, with a wide window on each side in front and three small holes on top."""
    s = Solid().put(ring(5.2, (192, 226)), BLUED).paint(ring(5.6, (194, 195)), BLUED_DARK).paint(ring(5.6, (207, 208)), BLUED_DARK)
    s.put((abs(X) > 2) & (Y > 212) & (Y < 220) & (abs(Z - BARREL) < 3), 0).paint((abs(X) < 2.4) & (Y > 212) & (Y < 220) & (abs(Z - BARREL) < 3), GROOVE)
    for y in (199, 202, 205):
        s.paint(((X - 1.5) ** 2 + (Y - y - 0.5) ** 2 < 1.4) & (Z > BARREL + 3), GROOVE)
    return s.wear([BLUED], BLUED_EDGE, 0.25, 62), 226


def k74u_booster():
    """A chamber that holds the gas back for a moment, without which so short a gun would not work, and a cone at its end."""
    s = Solid().put(ring(5.6, (196, 219)), BLUED).paint(ring(6, (199, 200)) | ring(6, (207, 208)), BLUED_DARK).paint(ring(6, (217, 219)), BLUED_EDGE)
    wide = 3.2 + np.clip((Y - 221) / 11, 0, 1) * 2.8
    s.put((X ** 2 + (Z - BARREL) ** 2 < wide ** 2) & (Y > 218) & (Y < 232), BLUED).put((X ** 2 + (Z - BARREL) ** 2 < (wide - 1.6) ** 2) & (Y > 223) & (Y < 233), 0)
    return s, 232


def k9_hider():
    """Slotted, and what its silencer locks onto. It goes over the bare end of the barrel up to the front sight."""
    s = Solid().put(ring(4.6, (198, 217)), BLUED).paint(ring(5, (199, 201)), BLUED_DARK)
    slots = ring(5.2, (208, 215)) & turned(6, 0.4, 1 / 30)
    s.put(slots & ~ring(2.6, (208, 215)), 0).paint(slots, GROOVE)
    return s, 217


def k9_can():
    """Long and plain, with a wide ring behind that locks it to the hider. The barrel is seen between it and the gun."""
    s = Solid().put(ring(6.9, (215, 287)), BLUED).put(ring(8, (207, 217)), BLUED).paint(ring(8.4, (208, 216)) & turned(18, 0.5), BLUED_DARK)
    s.paint(ring(8, (219, 220)) | ring(8, (238, 239)), BLUED_DARK).paint(ring(8, (286, 287)), BLUED_EDGE)
    return s, 287


OWN = [k47_slant, k74_brake, k74u_booster, k9_hider, k9_can]
OVER = [k9_can]                                                                      # what goes over another
UNDER = [k9_hider]
STUB = 8                                                                             # so far does the barrel reach into it


def made(make):
    s, end = make()
    s.put(ring(1.7, (end - 6, end + 1)), 0).paint(ring(2.3, (end - 7, end - 6)), GROOVE)
    at = (0, END, BARREL)
    points = {"silencer" if make in OVER else "muzzle": at, "exit": (0, end, BARREL)}
    if make in UNDER:
        points["muzzle"] = (0, END + STUB, BARREL)
        points["silencer"] = at
    return s, points
