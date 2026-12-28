"""The ADD. A button under its pump lets that slide ahead, and there it stays while the gun is semi-automatic."""
from cut import *

whole = Whole("add", (-9, -22, -14))
approved = whole.v.copy()
whole.ink("red", "#a82c1e")

trigger = Piece(whole).take(sides(2, (26, 36), (18, 28)) & whole.of("part"))
bolt = Piece(whole).take(box((5, 6), (40, 62), (48, 56)) | box((6, 10), (56, 59), (51, 54)))
bolt.put(box((4, 6), (40, 62), (48, 56)), "steel")
sight = sides(3, (2, 6), (61, 67))                                        # it stays on the receiver
stock = Piece(whole).take((sides(7, (-6, 114), (60, 68)) & ~sight) | (sides(6, (-6, 3), (44, 63)) & whole.of("part") & ~sight)
                          | ((abs(X) > 6) & (Y < 1) & (Z > 49) & (Z < 55)))
# The pump is open at its back and goes over the front of the receiver.
pump = Piece(whole).take(sides(9, (86, 166), (31, 48)) | (sides(9, (86, 166), (48, 50)) & (abs(X) > 6)))
pump.put(sides(7, (86, 111), (34, 50)), None)
pump.paint(sides(8, (87, 111), (35, 47)) | sides(6, (87, 111), (33, 34)), "groove")
button = Piece(whole).put(sides(2, (160, 163), (31, 33)), "steel")
pump.put(sides(2, (160, 163), (31, 34)), None)
barrel = Piece(whole)
barrel.draw(layer(approved, 190), (82, 200), Z > 48)
round_barrel = barrel.v > 0
barrel.take(sides(5, (200, 224), (47, 69)) | sides(5, (184, 189), (33, 54)))
barrel.put(sides(5, (184, 189), (40, 47)) | sides(3, (184, 189), (33, 40)), "metal")
shield = Piece(whole)
shield.take(sides(6, (82, 180), (48, 60))).draw(layer(approved, 84), (82, 180), (Z > 48) & (Z < 50))
shield.v[round_barrel] = 0
whole.v[round_barrel] = 0
whole.v[np.broadcast_to(sides(9, (82, 180), (46, 60)), SIZE)] = 0
# The grip, the guard and what holds the trigger are one housing, held by two pins.
grip = Piece(whole).take((Z < 34) & (Y < 44) & (sides(6, (-22, 44), (-14, 33)) | sides(6, (-22, 44), (33, 34))))

body = Piece(whole).take(whole.v > 0)
body.draw(layer(body.v, 5), (0, 3), (Z > 40) & (Z < 60) & (abs(X) < 6))
for z, y in ((55, 5), (56, 4), (57, 3), (58, 2), (59, 1)):
    body.put(sides(9, (0, y), (z, z + 1)), None)
body.put(sight & (approved > 0), "part").put(sides(3, (2, 3), (57, 61)), "part")
body.put(box((3, 4), (39, 63), (47, 57)), "groove").put(box((4, 6), (40, 62), (48, 56)), None)
body.put(box((4, 6), (62, 68), (48, 56)), None).put(box((3, 4), (62, 68), (48, 56)) | box((5, 6), (62, 68), (48, 56)), "groove")
body.draw(layer(approved, 175), (82, 192), Z < 46)

# A button through the front of the guard, as on the Bernard.
safety = Piece(whole).put(box((-5, 4), (39, 41), (22, 24)), "steel").paint(box((-5, -4), (39, 41), (22, 24)), "red")
grip.put(sides(4, (39, 41), (22, 24)), None)

PIECES = {
    "body": (body, (0, 0, 40), dict(
        grip=(0, -2, 12), aim=(0, 4, 69), stock=(0, 0, 52), barrel=(0, 82, 52), pump=(0, 126, 34), port=(7, 54, 52), side=(-7, 28, 40),
        tube=(0, 189, 41), rail=(0, 40, 60))),
    "barrel": (barrel, (0, 82, 52), dict(muzzle=(0, 224, 52), shield=(0, 82, 56))),
    "shield": (shield, (0, 82, 56), {}),
    "pump": (pump, (0, 126, 34), dict(support=(0, 126, 32))),
    "grip": (grip, (0, -2, 12), dict(trigger=(0, 29, 28))),
    "stock": (stock, (0, 0, 52), {}),
    "bolt": (bolt, (5, 54, 52), {}),
    "trigger": (trigger, (0, 29, 28), {}),
    "selector": (button, (0, 161, 32), {}),
    "safety": (safety, (0, 40, 23), {}),
}
ON = {name: "body" for name in PIECES if name != "body"} | {
    "shield": "barrel", "trigger": "grip", "safety": "grip", "selector": "pump"}
SELECTOR = [
    track("pump", [[0, NO], [1, NO], [1.3, NO], [1.8, [0, 6, 0]], [2, [0, 6, 0]]]),
    track("selector", [[0, NO], [1, NO], [1.2, [0, 0, 1]], [1.8, [0, 0, 1]], [2, NO]]),
    track("safety", [[0, [1, 0, 0]], [1, NO]]),
]
CLIPS = clips(24, 16, (0.10, 0.20, 0.345, 0.427), 0.62, SELECTOR)


def make(pack):
    compare(approved, PIECES, box((-6, 5), (39, 41), (22, 24)) | sides(2, (160, 163), (31, 34)))
    save(pack, whole, "ADD", PIECES, ON, CLIPS)
