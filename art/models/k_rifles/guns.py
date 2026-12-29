"""The four guns, each with the pieces that only it has."""
from covers import OWN as COVERS
from shared import *

def points(barrel_end, notch=NOTCH, **more):
    return dict(
        grip=GRIP, trigger=TRIGGER, stock=STOCK, handguard=GUARD, aim=(0, notch + 1, LINE), rail=RAIL_AT, magazine=MAGAZINE, bolt=BOLT, cover=COVER,
        port=(7, 72, 85), muzzle=(0, barrel_end, BARREL)) | more


def wooden_stock(main, light, dark, seed, groove):
    s = Solid().put(side(4.6, (3, 84), (-4, 85), (-34, 81), (-98, 80), (-98, 40), (-92, 39), (-34, 62), (-6, 68), (3, 68)), main)
    s.put((abs(X) + abs(Z - 68) * 0.12 > 7.6) & (Y < 0), 0)
    if groove:                                                                       # cut into both sides to make it lighter
        s.put((abs(X) > 3.4) & outline((-34, 74), (-84, 68), (-84, 61), (-34, 69)), 0)
        s.paint((abs(X) > 2.4) & (abs(X) < 3.4) & outline((-34, 74), (-84, 68), (-84, 61), (-34, 69)), dark)
    grain(s, main, light, dark, seed)
    s.put(box(4.6, (-100, -97), (40, 80)), BLUED).paint(box(4.6, (-100, -97), (40, 80)) & ((Z - 0.5) % 5 < 1), BLUED_DARK)
    s.put(box(2.6, (-3, 4), (84, 87)), BLUED)                                         # the tang of the receiver
    return s.put(block((-5.6, -4), (-78, -70), (43, 47)), STEEL_EDGE)


def k47_body():
    s = receiver(sight_block)
    return pipe(s, 254, 181, 242), points(254)


def k47_handguard():
    return guard_wood(162, 165, WOOD, WOOD_LIGHT, WOOD_DARK, 21)


def k47_stock():
    return wooden_stock(WOOD, WOOD_LIGHT, WOOD_DARK, 22, False)


def k47_grip():
    return grain(grip(WOOD, WOOD_LIGHT, WOOD_DARK), WOOD, WOOD_LIGHT, WOOD_DARK, 23)


def k47_magazine(rounds=30, up=0):
    """Much bent, as its rounds are cones, and with ribs along it."""
    return magazine(78, 11.8, 54 * (rounds + 3) / 33, BLUED, BLUED_EDGE, BLUED_DARK, "along", up=up)


def k74_body():
    s = receiver(sight_block)
    return pipe(s, 254, 181, 242), points(254)


def k74_handguard():
    return guard_wood(162, 165, PALE, PALE_LIGHT, PALE_DARK, 31, 7.6)


def k74_stock():
    return wooden_stock(PALE, PALE_LIGHT, PALE_DARK, 32, True)


def k74_grip():
    return grip(RUST, RUST_LIGHT, RUST_DARK)


def k74_magazine(rounds=30, up=0):
    """Of a plastic that is as brown as rust, and smooth. Less bent."""
    s = magazine(170, 11.4, 25 * (rounds + 3) / 33, RUST, RUST_LIGHT, RUST_DARK, "along", up=up)
    speckled = np.random.default_rng(33).random((SIZE[0], SIZE[1], SIZE[2])) < 0.07
    return s.paint(speckled & (s.v == RUST), RUST_DARK)


def k74u_body():
    s = receiver(lambda s: s)
    # The hinge that its cover turns up around.
    s.put(box(4.6, (86, FRONT + 8), (80, 97)) & (abs(X) + (Z - 90) < 9), BLUED).put(box(5.4, (98, 104), (90, 97)), BLUED).paint(cross(1.6, (-6, 6), 101, 94), BLUED_EDGE)
    return short_pipe(s, 171, 159), points(171, 62)


def k74u_handguard():
    """Thick where it meets the receiver, and rising up to the gas block."""
    s = closed(Solid(), 159, 159, PALE, 8)
    s.paint((abs(X) > 7) & (Y > FRONT + 8) & (Y < 151) & (Z > 79) & (Z < 81), PALE_DARK)
    grain(s, PALE, PALE_LIGHT, PALE_DARK, 41)
    s.paint(box(9, (156, 159), (60, 100)), BLUED).paint((Z > 86) & (Y < FRONT + 10), BLUED)
    return hollow(s, 159, 159, 8), dict(support=(0, 130, 67))


def frame_stock():
    """Two arms of bent sheet metal and a plate. It folds against the left side."""
    s = Solid().put(side(3, (-4, 84), (-86, 80), (-86, 74), (-4, 77)), BLUED).put(side(3, (-4, 74), (-86, 50), (-86, 43), (-4, 67)), BLUED)
    s.paint((abs(X) > 2) & outline((-8, 81), (-82, 77.5), (-82, 76.5), (-8, 80)), BLUED_DARK)
    s.put(box(4.4, (-7, 0), (66, 84)), BLUED_DARK).put(((X + 6) ** 2 + (Y + 1) ** 2 < 6) & (Z > 69) & (Z < 83), STEEL_EDGE)
    s.put(box(3.8, (-90, -83), (41, 81)), BLUED).put(box(5, (-87, -82), (54, 70)), 0).paint(box(4, (-90, -89), (41, 81)) & ((Z - 0.5) % 4 < 1), BLUED_DARK)
    return s.wear([BLUED], BLUED_EDGE, 0.16, 43)


def k9_body():
    return short_pipe(receiver(lambda s: leaf(sight_block(s), NOTCH)), 176, 158, thread=7), points(176)


# Deep behind, for the hand, then a step, and slimmer up to the gas block.
STEPPED = ((0, 66), (3, 64.6), (15, 65), (20, 69.4), (58, 72))


def k9_handguard():
    """Plastic with long grooves that gets slimmer to its front, and a low rail for grips below that."""
    s = closed(Solid(), 163, 158, POLY, 8, of=STEPPED, slim=1.8)
    s.paint((abs(X) > 5) & (Y > FRONT + 4) & (Y < 150) & (Z > 72) & (Z < 82) & ((Z - 0.5) % 3 < 1), POLY_DARK)
    s.paint((Z > 91) & (Y > FRONT + 14) & (Y < 151) & (abs(X) < 1), POLY_LIGHT)
    rail = (abs(X) < 3) & (Y > FRONT + 23) & (Y < 160)
    s.put(rail & (Z > under(STEPPED, Y) - 2) & (Z < under(STEPPED, Y) + 1), POLY_DARK).put(rail & (Z < under(STEPPED, Y) - 1) & every(4, 2), 0)
    s.put(box(9, (158, 167), (84, 100)), 0)                                           # below the gas block
    return hollow(s, 163, 158, 8), dict(support=(0, 134, 69), under=(0, 145, 69))


def k9_stock():
    """Smooth plastic, as thick as the wooden ones, and it folds."""
    s = Solid().put(side(4.4, (-6, 83), (-40, 81), (-94, 81), (-94, 42), (-86, 43), (-34, 62), (-6, 68)), POLY)
    s.paint((abs(X) > 3.4) & outline((-16, 77), (-84, 75), (-84, 73.5), (-16, 75.5)), POLY_DARK).paint((abs(X) > 3.4) & outline((-34, 66), (-84, 50), (-84, 48.5), (-34, 64.5)), POLY_DARK)
    s.put((abs(X) > 3.4) & block((-6, 6), (-84, -74), (52, 54)), 0)
    s.put(box(4.4, (-7, 0), (68, 84)), BLUED_DARK).put(((X + 6) ** 2 + (Y + 1) ** 2 < 6) & (Z > 69) & (Z < 83), STEEL_EDGE)
    return s.put(box(4.6, (-97, -93), (41, 82)), RUBBER)


def k9_grip():
    """Smooth, with a neck, and wide at its foot."""
    s = Solid().put(side(4.8, (7, 68), (28, 68), (26, 58), (21, 44), (17, 28), (-6, 31), (4, 52)), POLY)
    s.put(side(4.8, (-7, 32), (17, 29), (16, 26), (-7, 29)), POLY_DARK).put((abs(X) > 4) & outline((7, 62), (27, 62), (24, 52), (5, 54)), 0)
    return s.paint((abs(X) < 2) & outline((-6, 32), (-3, 32), (7, 54), (9, 66), (6, 66), (4, 52)), POLY_LIGHT)


def k9_magazine():
    """Twenty thick ones, smooth, and nearly straight."""
    return magazine(300, 11.8, 11.8, POLY, POLY_LIGHT, POLY_DARK, "step")


class Wide(Solid):
    """With room for what is wider than any gun."""
    MORE = 8

    def __init__(self, of):
        self.v = np.pad(of.v, ((self.MORE, self.MORE), (0, 0), (0, 0)))

    def cells(self):
        cells, low = super().cells()
        return cells, low - (self.MORE, 0, 0)


def k47_drum_magazine(rounds=75, up=0):
    """The upper end of the usual one, and below it a drum in which the rounds lie as in the gun: round from the front."""
    s, low, half = magazine(78, 11.8, 16, BLUED, BLUED_EDGE, BLUED_DARK, "along", up=up), 36 + up, 29
    s = Wide(s.put(box(8, (64, 89), (low + half - 7, 66 + up)), BLUED).paint(box(9, (64, 66), (low + half - 7, 66 + up)), BLUED_DARK))
    x = np.arange(-len(s.v) / 2, len(s.v) / 2)[:, None, None] + 0.5
    away, turn = np.hypot(x, Z - low), np.arctan2(Z - low, x)
    disc = (away < half) & (Y > 63) & (Y < 90)
    s.put(disc, BLUED).paint(disc & (away > half - 1.6) & (np.round(turn * 14 / np.pi) % 2 == 0) & (Y > 66) & (Y < 87), BLUED_DARK)
    face = disc & ((Y < 65) | (Y > 88))
    s.paint(face & (abs(np.sin(turn * 3)) < 0.14), BLUED_DARK).paint(face & ((away > half - 2) | (away < 4)), BLUED_EDGE)
    # The key that winds its spring up, on the front.
    return s.put((abs(x) < 1.5) & (Y > 89) & (Y < 92) & (abs(Z - low) < 8), STEEL_EDGE)


# The other sizes of them, each by what it is one of and how many it is long for: the 45 is a little shorter
# than it would be, as a longer one is in the way of the eye. They are drawn higher, as the long ones end below everything else.
UP = 40
OTHER_SIZES = {
    "k47_20_round_magazine": (k47_magazine, 20), "k47_40_round_magazine": (k47_magazine, 40), "k47_drum_magazine": (k47_drum_magazine, 75),
    "k74_20_round_magazine": (k74_magazine, 20), "k74_45_round_magazine": (k74_magazine, 41)}

ROUNDS = {
    "k47": lambda: cartridge(15, 1.8, 1.7, COPPER, STEEL_EDGE), "k74": lambda: cartridge(15, 1.4, 1.2, COPPER, STEEL_EDGE),
    "k74u": lambda: cartridge(15, 1.4, 1.2, COPPER, STEEL_EDGE), "k9": lambda: cartridge(15, 2.1, 2, BLUED_DARK, STEEL_EDGE)}
ROUND = (0, 73, 79)


def plain(solid):
    return solid if isinstance(solid, tuple) else (solid, {})


def pieces(gun, body, guard, stock, handle, feed):
    solid, places = body()
    held, places_on = guard()
    return {
        "body": (solid, GRIP, places), "handguard": (held, GUARD, places_on), "grip": (handle(), GRIP, {}), "stock": (stock(), STOCK, {}),
        "cover": (COVERS[gun](), COVER, {}), "bolt": (bolt(), BOLT, {}), "trigger": (trigger(), TRIGGER, {}), "selector": (lever(), SELECTOR, {}),
        "magazine": (feed(), MAGAZINE, dict(round=ROUND)), "round": (ROUNDS[gun](), ROUND, {})}


GUNS = {
    "k47": ("K47", k47_body, k47_handguard, k47_stock, k47_grip, k47_magazine),
    "k74": ("K74", k74_body, k74_handguard, k74_stock, k74_grip, k74_magazine),
    "k74u": ("K74U", k74u_body, k74u_handguard, frame_stock, k74_grip, k74_magazine),
    "k9": ("K9", k9_body, k9_handguard, k9_stock, k9_grip, k9_magazine),
}
