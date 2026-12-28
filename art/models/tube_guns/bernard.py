"""The Bernard. The ring at the front of its pump makes it semi-automatic: it is half a turn of the wrist."""
from cut import *

whole = Whole("bernard", (-9, -52, -14))
approved = whole.v.copy()
whole.ink("red", "#a82c1e")
PLASTIC = whole.of("poly", "poly_dark", "groove")

# Cut out of it, the smallest first.
trigger = Piece(whole).take(sides(1, (20, 34), (18, 30)) & whole.of("part"))
bolt = Piece(whole).take(box((4, 5), (42, 68), (47, 54)) | box((5, 10), (62, 65), (49, 52)))
bolt.put(box((3, 5), (42, 68), (47, 54)), "steel")
sight = Piece(whole).take(sides(3, (74, 84), (56, 61)))
pump = Piece(whole).take(sides(9, (104, 170), (31, 48)) | sides(6, (168, 176), (31, 34)))
ring = Piece(whole)
ring.draw(layer(whole.v, 173), (172, 178), (Z > 36) & (Z < 46.1))
whole.v[np.broadcast_to(sides(5, (172, 178), (36, 46)), SIZE)] = 0
barrel = Piece(whole).take(sides(4, (74, 202), (48, 63)) | sides(3, (174, 182), (44, 50)))
barrel.put(sides(3, (174, 182), (44, 48)), "metal")
# Each layer of the grip begins further ahead than the one below it.
named = json.loads((Path(__file__).parent.parent / "bernard/bernard.voxed.json").read_text())["parts"][0]
shapes = next(value for value in named.values() if isinstance(value, list) and len(value) > 50)
grip = Piece(whole)
for shape in shapes:
    if shape["id"].startswith("grip") and shape["at"][2] < 34:
        x, y, z = shape["at"]
        grip.take(sides(6, (y, y + shape["size"][1]), (z, z + 1)) & PLASTIC & ~sides(4, (-8, 0), (33, 38)))
stock = Piece(whole).take((Y < 0) & (whole.of("part") | (Y < -8) | (Z > 38)))

# What was hidden behind them.
body = Piece(whole).take(whole.v > 0)
body.put(sides(5, (4, 19), (30, 34)) | sides(3, (14, 19), (18, 31)) | sides(4, (-8, 0), (33, 38)), "poly")
body.put(box((2, 3), (41, 69), (46, 55)), "groove").put(box((3, 5), (42, 68), (47, 54)), None)
body.draw(layer(approved, 100), (100, 106), Z < 48)                       # the sleeve goes on under the pump
body.draw(layer(approved, 190), (106, 178), Z < 46)                       # and the tube through it
body.draw(layer(approved, 183), (178, 184), (Z > 36) & (Z < 46.1)).paint(sides(5, (178, 179), (36, 46)), "groove")

# A white mark on the ring, which points at the one beside it for semi-automatic, and grooves to hold it by.
ring.paint((((Y - 0.5) % 2) < 1) & (abs(X) + abs(Z - 41) > 5.6) & (Y > 173), "poly_dark")
ring.paint(box((-5, -4), (175, 178), (40, 42)), "dot")
# A button through the back of the guard. On safe it stands out on the right, and otherwise on the left, with red on it.
safety = Piece(whole).put(box((-4, 3), (17, 19), (27, 29)), "steel").paint(box((-4, -3), (17, 19), (27, 29)), "red")
body.put(sides(3, (17, 19), (27, 29)), None)

PIECES = {
    "body": (body, (0, 0, 40), dict(
        grip=(0, 3, 12), aim=(0, 77, 61), sight=(0, 62, 58), rail=(0, 40, 58), stock=(0, 0, 41), barrel=(0, 74, 52), pump=(0, 137, 33),
        trigger=(0, 27, 30), port=(7, 55, 50), side=(-7, 33, 38), ring=(0, 175, 36), tube=(0, 186, 41))),
    "barrel": (barrel, (0, 74, 52), dict(muzzle=(0, 202, 52))),
    "pump": (pump, (0, 137, 33), dict(support=(0, 137, 31))),
    "grip": (grip, (0, 3, 12), {}),
    "stock": (stock, (0, 0, 41), {}),
    "sight": (sight, (0, 62, 58), {}),
    "bolt": (bolt, (4, 55, 50), {}),
    "trigger": (trigger, (0, 27, 30), {}),
    "selector": (ring, (0, 175, 41), {}),
    "safety": (safety, (0, 18, 28), {}),
}
ON = {name: "body" for name in PIECES if name != "body"}
SELECTOR = [
    track("selector", keys=[[0, NO], [1, NO], [2, [0, 45, 0]]]),
    track("safety", [[0, [1, 0, 0]], [1, NO]]),
]
CLIPS = clips(28, 18, (0.10, 0.20, 0.305, 0.387), 0.56, SELECTOR)


def make(pack):
    compare(approved, PIECES, sides(5, (172, 178), (36, 46)) | box((-5, 4), (17, 19), (27, 29)))
    save(pack, whole, "Bernard", PIECES, ON, CLIPS)
