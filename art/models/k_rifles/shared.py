"""What the K47, K74, K74U and K9 are made of: one receiver with its cover, bolt, lever and trigger, and what goes on it.
x to the right, y to the muzzle with 0 at the rear of the receiver, z up. 2.5 mm a voxel.

Where things are is measured on photos from the side: an AKM (880 mm long) and an AKS-74U (730 mm) on Wikimedia Commons, and an
AK-9 (881 mm with its silencer) at modernfirearms.net.
The barrel is only some 11 voxels above the underside of the receiver, so that the lower handguard hangs below that where they meet,
and the upper one is as high as the cover.
The shapes and files are those of the AR-15s, whose scripts have to be beside this folder."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).parent.parent / "ar15"))
from voxels import *

# The middle of the barrel and of the tube over it, and where one looks along.
BARREL, GAS, LINE = 79, 90, 103
FRONT = 108                                                                          # where the receiver ends
LOW_EDGE, NOTCH = 68, 91                                                             # below the receiver, and the rear sight
GRIP, TRIGGER, STOCK, GUARD = (0, 14, 49), (0, 43, 68), (0, 0, 76), (0, FRONT, BARREL)
RAIL_AT, SELECTOR, BOLT, MAGAZINE = (-7, 58, 75), (6, 26, 77), (5, 70, 84), (0, 86, 72)

BLUED, BLUED_EDGE, BLUED_DARK = ink("#26282c"), ink("#474b52"), ink("#1a1b1e")
WOOD, WOOD_LIGHT, WOOD_DARK = ink("#7a4522"), ink("#96592e"), ink("#5c3218")
PALE, PALE_LIGHT, PALE_DARK = ink("#8c5a2c"), ink("#a87040"), ink("#6c4320")
RUST, RUST_LIGHT, RUST_DARK = ink("#7c3a1e"), ink("#96502c"), ink("#5a2812")
POLY, POLY_DARK, POLY_LIGHT = ink("#292b2e"), ink("#1d1e20"), ink("#3a3d41")
RUBBER, RED, WHITE = ink("#1c1d1e"), ink("#b02a22"), ink("#c9c9c0")
GLASS = ink("#c8863a")                                                               # the game leaves this away


def grain(s, of, light, dark, seed):
    """Long streaks along wood."""
    rows = np.random.default_rng(seed).random((SIZE[0], SIZE[1] // 16 + 1, SIZE[2])).repeat(16, 1)[:, :SIZE[1]]
    wood = s.v == of
    s.v[wood & (rows < 0.16)] = light
    s.v[wood & (rows > 0.86)] = dark
    return s


def rivet(s, y, z, color=BLUED_EDGE, r=1.5):
    return s.paint(cross(r, (-9, 9), y, z) & (abs(X) > 5), color)


def receiver(ribs, rear_sight, notch=NOTCH):
    """Folded sheet metal, open at the top, with a cover over it. `notch` is where one looks through."""
    s = Solid()
    s.put(side(6.4, (0, LOW_EDGE), (FRONT, LOW_EDGE), (FRONT, 84), (0, 84)), BLUED)
    s.put(side(5.8, (0, 82), (3, 89), (12, 95), (88, 95), (88, 82)) & (X ** 2 / 34 + (Z - 82) ** 2 / 172 < 1), BLUED)
    s.paint(side(6, (0, 82), (3, 89), (4, 89), (1, 82)), BLUED_EDGE).paint(box(6, (86, 88), (84, 96)), BLUED_EDGE)
    s.put(box(2.4, (-1, 1), (85, 89)), STEEL_EDGE)                                   # the button that lets the cover go
    s.put(box(5.6, (88, FRONT), (80, 90)), BLUED).paint(box(7, (88, 89), (68, 96)), BLUED_DARK)
    s.paint(box(7, (0, FRONT), (83, 84)), BLUED_EDGE)                                   # the edge the cover lies on
    if ribs:                                                                         # pressed across it
        for y in range(18, 84, 10):
            s.paint((abs(X) < 6) & (Y > y) & (Y < y + 2) & (Z > 87), BLUED_EDGE).paint((abs(X) < 6) & (Y > y + 2) & (Y < y + 3) & (Z > 87), BLUED_DARK)
    else:                                                                            # smooth, and worn along its middle
        s.paint((abs(X) < 1) & (Y > 14) & (Y < 84) & (Z > 94), BLUED_EDGE)
    # The port, and the slot behind it that the handle runs in.
    s.put(block((2, 8), (54, 90), (80, 89)), 0).paint(block((1, 2), (54, 90), (80, 89)), GROOVE)
    s.put(block((4, 8), (30, 54), (80, 83)), 0).paint(block((3, 4), (30, 54), (80, 83)), GROOVE)
    # A dent on each side over the magazine, and rivets.
    s.paint((abs(X) > 6) & outline((66, 77), (78, 77), (78, 73), (66, 73)), BLUED_DARK)
    for y, z in ((6, 72), (6, 79), (52, 71), (96, 72), (104, 79), (90, 79)):
        rivet(s, y, z)
    for y in (40, 48):                                                               # pins of trigger and hammer
        rivet(s, y, 72, STEEL_EDGE, 1.2)
    # The rail on the left that sights clamp to.
    s.put(block((-8, -6), (36, 80), (72, 79)), BLUED_DARK).put(block((-9, -8), (36, 80), (72, 73)) | block((-9, -8), (36, 80), (78, 79)), BLUED_DARK)
    # The guard around the trigger, and the catch of the magazine in front of it.
    s.put(box(2, (27, 58), (55, 57)), BLUED).put(box(2, (27, 29), (55, 69)), BLUED).put(box(2, (56, 58), (56, 69)), BLUED)
    s.put(box(1.5, (58, 60), (58, 68)), BLUED_EDGE).put(box(1.5, (60, 62), (58, 60)), BLUED_EDGE)
    s.put(box(4.6, (60, 86), (68, 79)), 0).paint(box(5.4, (59, 87), (68, 79)), BLUED_DARK)
    rear_sight(s, notch)
    s.wear([BLUED], BLUED_EDGE, 0.10, 11)
    return s


def leaf(s, notch):
    """The rear sight on its block at the front of the receiver: a long leaf with a slide on it."""
    s.put(box(5, (notch - 3, notch + 28), (80, 95)) & (abs(X) + (Z - 90) < 8), BLUED)
    s.put(box(3, (notch, notch + 25), (95, 97)), BLUED_EDGE).paint(box(3, (notch, notch + 25), (96, 97)) & every(3, 1), GROOVE)
    s.put(box(4, (notch + 8, notch + 12), (94, 98)), BLUED_DARK)
    eyes(s, notch, 96)
    return s


def flip(s, notch):
    """A small one that turns over, on the cover, between two round ears."""
    s.put(box(5, (notch - 4, notch + 12), (92, 97)) & (abs(X) + (Z - 90) < 9.6), BLUED_DARK)
    s.put((abs(X) > 3) & (abs(X) < 5) & ((Y - notch - 4) ** 2 / 60 + (Z - 94) ** 2 / 130 < 1) & (Z > 92), BLUED)
    s.put(box(3, (notch, notch + 3), (94, LINE)), BLUED_DARK)
    return s.put(box(2, (notch - 6, notch + 14), (LINE - 4, LINE + 4)), 0)


def eyes(s, y, low):
    s.put(box(5, (y, y + 3), (low, LINE + 1)), BLUED_DARK).put(box(2, (y - 1, y + 4), (LINE - 4, LINE + 2)), 0)
    return s.paint(box(5, (y, y + 1), (LINE, LINE + 1)), BLUED_EDGE)


def post(s, y, low, high=LINE + 5):
    """The front sight between two ears. The ends of those are bent apart."""
    s.put(box(3.6, (y - 3, y + 4), (low, LINE - 5)), BLUED)
    s.put((abs(X) > 2.4) & box(4.4, (y - 2, y + 3), (LINE - 6, high)), BLUED).put(box(1, (y, y + 2), (LINE - 6, LINE)), BLUED_DARK)
    s.paint(box(1, (y, y + 1), (LINE - 1, LINE)), WHITE)
    return s.paint((abs(X) > 2) & box(5, (y - 2, y + 3), (high - 1, high)), BLUED_EDGE)


def pipe(s, end, gas, sight, tube_from=FRONT + 8, rod=True):
    """The barrel with the block that takes its gas, the tube of that, and the front sight. `gas` is where that block begins on the tube."""
    s.put(tube(3.3, (FRONT, end), BARREL), BLUED).put(tube(4.4, (FRONT, FRONT + 20), BARREL), BLUED)
    s.put(tube(3.6, (tube_from, gas + 2), GAS), BLUED).paint(tube(4, (gas - 3, gas - 1), GAS), BLUED_DARK)
    s.put(side(4.4, (gas, GAS - 4), (gas, GAS + 4), (gas + 13, GAS + 4), (gas + 25, BARREL + 4), (gas + 25, BARREL - 5), (gas + 9, BARREL - 5), (gas + 9, BARREL + 4)), BLUED)
    s.paint(box(5, (gas + 11, gas + 12), (BARREL - 6, BARREL + 6)), BLUED_DARK).paint(cross(1.2, (-5, 5), gas + 17, BARREL), BLUED_EDGE)
    if sight:
        s.put(box(4.4, (sight - 5, sight + 6), (BARREL - 5, BARREL + 5)) & (abs(X) + abs(Z - BARREL) < 7.4), BLUED).put(box(2.4, (sight - 4, sight + 4), (BARREL + 4, 99)), BLUED)
        post(s, sight, 94)
    if rod:                                                                          # for cleaning, below the barrel
        s.put(tube(1.2, (gas - 20, end - 5), BARREL - 5.5), STEEL_EDGE)
    s.put(tube(1.5, (end - 3, end + 1), BARREL), 0).paint(tube(2.1, (end - 4, end - 3), BARREL), GROOVE)
    s.paint(tube(4, (end - 6, end), BARREL) & every(2, 1), BLUED_EDGE)
    return s


def short_pipe(s, end, block):
    """Of the short ones: the front sight is on the block that takes the gas, right in front of the handguard."""
    s.put(tube(3.3, (FRONT, end), BARREL), BLUED).put(tube(4.4, (FRONT, block), BARREL), BLUED).put(tube(4.2, (FRONT + 6, block + 2), GAS), BLUED)
    s.put(box(4.6, (block, block + 9), (BARREL - 5, 99)) & (abs(X) + abs(Z - BARREL) < 8 + 9 * (Z > BARREL)), BLUED).put(tube(4.8, (block - 1, block + 9), GAS), BLUED)
    s.paint(box(5, (block + 1, block + 2), (BARREL - 6, 99)), BLUED_DARK).paint(cross(1.2, (-5, 5), block + 5, BARREL + 3), BLUED_EDGE)
    post(s, block + 5, 95)
    s.put(tube(1.5, (end - 3, end + 1), BARREL), 0).paint(tube(2.1, (end - 4, end - 3), BARREL), GROOVE)
    return s.paint(tube(4, (end - 2, end), BARREL) & every(2, 1), BLUED_EDGE)


def lever():
    """Long, on the right. Drawn in the middle, on automatic: up is safe, and down is single."""
    s = Solid().put(block((6.4, 8), (24, 76), (75, 78)), BLUED_EDGE).put(cross(3.6, (6, 8), 26, 77), BLUED_EDGE)
    s.put(block((6.4, 9), (68, 74), (74, 76)), STEEL_EDGE)
    return s.paint(cross(1.4, (7, 9), 26, 77), BRIGHT)


def bolt():
    """What is seen of it in the port, with the handle that is a part of it."""
    s = Solid().put(block((2, 5), (54, 90), (80, 89)), GREY).paint(block((2, 6), (54, 90), (80, 81)) | block((2, 6), (54, 90), (87, 89)), STEEL)
    s.paint(block((2, 6), (76, 77), (80, 89)), STEEL_DARK).paint(block((4, 6), (78, 88), (83, 86)), BRIGHT)
    s.put(block((4, 13), (54, 58), (80, 83)), GREY).put(block((9, 15), (53, 57), (80, 84)), BRIGHT)
    return s


def trigger(color=STEEL_EDGE, straight=False):
    if straight:
        return Solid().put(side(1.6, (40, 70), (45, 70), (45.5, 58), (43, 57.5), (41, 64)), color)
    return Solid().put(side(1.6, (40, 70), (45, 70), (43.5, 63), (45.5, 58), (43, 57), (40.6, 62)), color)


def grip(main, light, dark):
    s = Solid().put(side(4.8, (8, 68), (27, 68), (25, 58), (19, 28), (0, 30), (6, 56)), main)
    s.put(side(4.8, (-1, 31), (20, 29), (19, 27), (0, 28)), dark)
    s.paint((abs(X) > 3.6) & (X * 0 + 1 > 0) & outline((10, 58), (22, 58), (17, 34), (5, 34)) & (((Y - 0.5) + (Z - 0.5)) % 4 < 1), dark)
    return s.paint((abs(X) < 2) & (Z > 32) & outline((0, 30), (4, 30), (11, 66), (6, 66)), light)


# The underside of a lower handguard: how far ahead of the receiver, and how high. It hangs below that where they meet, and rises to its front.
WOODEN, METAL = ((0, 66), (3, 64.6), (13, 65), (27, 68.6), (60, 71)), ((0, 65.4), (18, 66), (30, 69), (60, 70.4))


def under(of, y):
    ahead, high = zip(*of)
    return np.interp(np.asarray(y, float) - FRONT, ahead, high)


def lower(s, to, color, swell, of, slim=0.0):
    """Around the barrel. `slim` is how much narrower each side is at its front."""
    below, wide = under(of, Y), swell - slim * np.clip((Y - FRONT) / (to - FRONT), 0, 1)
    round_off = np.clip(below + 4 - Z, 0, 9) * 0.8 + np.clip(Z - 82, 0, 9) * 0.7
    return s.put((abs(X) + round_off < wide) & (Y > FRONT) & (Y < to) & (Z > below) & (Z < 85), color)


def halves(s, low_to, high_to, color, swell, behind=12, of=WOODEN, slim=0.0):
    """The lower half around the barrel, which begins at the receiver, and the upper one around the tube, `behind` which is the rear sight."""
    lower(s, low_to, color, swell, of, slim)
    return s.put((X ** 2 + (Z - GAS) ** 2 < 33) & (Y > FRONT + behind) & (Y < high_to) & (Z > 86), color)


def closed(s, low_to, high_to, color, swell, behind=8, of=WOODEN, slim=0.0):
    """As those, but with only a line between the two: on the short guns they go up to the gas block."""
    lower(s, low_to, color, swell, of, slim)
    narrow = slim * 0.6 * np.clip((Y - FRONT) / (high_to - FRONT), 0, 1)
    s.put((X ** 2 / (6.4 - narrow) ** 2 + (Z - 89) ** 2 / (6.8 - narrow) ** 2 < 1) & (Y > FRONT + behind) & (Y < high_to) & (Z > 84), color)
    return s.paint((abs(X) > 3) & (Y > FRONT + behind) & (Y < high_to) & (Z > 84) & (Z < 86), GROOVE)


def hollow(s, low_to, high_to, behind=12):
    s.put(tube(3.4 if behind == 12 else 4.5, (FRONT - 1, low_to + 4), BARREL), 0).put(tube(3.7 if behind == 12 else 4.3, (FRONT - 1, high_to + 1), GAS), 0)
    return s.put(box(5.2, (FRONT - 1, FRONT + behind), (80, 92)), 0)                  # where the rear sight's block is


def guard_wood(low_to, high_to, main, light, dark, seed, swell=8):
    """Of wood, with metal at its ends."""
    s = halves(Solid(), low_to, high_to, main, swell)
    s.paint((abs(X) > swell - 1) & (Y > FRONT + 8) & (Y < low_to - 6) & (Z > 77) & (Z < 79), dark)
    grain(s, main, light, dark, seed)
    s.paint((Z > 86) & (Y > FRONT + 12) & (Y < FRONT + 14), BLUED).paint((Z > 86) & (Y > high_to - 2), BLUED)
    s.put(box(swell - 1, (low_to, low_to + 3), (under(WOODEN, low_to), 85)) & (abs(X) + abs(Z - 78) < swell + 4), BLUED)
    held = (FRONT + low_to) // 2
    return hollow(s, low_to, high_to), dict(support=(0, held, int(under(WOODEN, held))))


def curved(radius, wide, angle, half, z=72, y=73):
    """A magazine bent around something far ahead: where it is, and how far each place is from its middle line."""
    rr = np.sqrt((Y - y - radius) ** 2 + (Z - z) ** 2)
    turn = np.degrees(np.arctan2(z - Z, y + radius - Y))
    return (abs(X) < half) & (abs(rr - radius) < wide) & (turn > 0) & (turn < angle), rr - radius, turn


def magazine(radius, wide, angle, main, light, dark, ribs, half=4.6, up=0):
    """`up` is how much higher it is drawn, where there is room for a long one."""
    curve = lambda wide, half: curved(radius, wide, angle, half, 72 + up)
    where, off, turn = curve(wide, half)
    s = Solid().put(where, main)
    long = np.radians(angle) * radius
    if ribs == "across":
        for at in np.arange(10, long - 6, 7):
            s.paint((abs(X) > 3) & (abs(np.radians(turn) * radius - at) < 1) & (off < wide - 4), light)
    elif ribs == "step":                                                             # smooth, and thinner ahead of one edge
        s.paint((abs(X) > 3) & (abs(off + wide * 0.45) < 1) & (turn > angle * 0.1), light)
    else:
        for at in (-wide * 0.45, 0, wide * 0.45):
            s.paint((abs(X) > 3) & (abs(off - at) < 1) & (turn > angle * 0.15) & (turn < angle * 0.92), light)
    s.paint((abs(X) > 3) & (abs(off) > wide - 1.4), dark)
    foot, _, _ = curve(wide + 0.8, half + 0.8)
    s.put(foot & (turn > angle - np.degrees(3 / radius)), dark)
    s.put(box(4.2, (73 - wide + 1, 73 + wide - 1), (71 + up, 80 + up)), main).put(box(3, (74 - wide, 72 + wide), (77 + up, 81 + up)), 0)
    return s.put(box(2.6, (75 - wide, 70 + wide), (75 + up, 77 + up)), light)


def cartridge(case, neck, bullet, tip, metal=BRASS):
    """On top of the magazine, nose ahead."""
    s = Solid().put(tube(2.4, (62, 77), 79), metal).put(tube(neck, (76, 78), 79), metal)
    return s.put(tube(bullet, (78, 82), 79), COPPER).put(tube(bullet * 0.6, (82, 84), 79), tip)


