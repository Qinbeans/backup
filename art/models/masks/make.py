"""Masks that go before the face. Run from this folder: make.py ../../../packs/core

They are drawn by themselves, as large as real ones: a voxel is 2.5 mm, z is 0 at the chin, and y looks ahead. What
they look like on a head is in ../headgear.py."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "smg9_parts"))
import make as shared

shared.widen(40)
from make import *

rng = np.random.default_rng(5)
SPECKS = rng.random(SIZE)
SIDE = abs(X)


def face(wide, low, high, deep=26):
    """How far ahead the skin is at every x and z, and where there is any."""
    u, v = SIDE / wide, (Z - (low + high) / 2) / ((high - low) / 2)
    there = u ** 2.6 + abs(v) ** 3.0 < 1
    return deep * np.sqrt(np.clip(1 - u ** 2.4, 0, 1)) * (1 - 0.22 * v ** 2), there


def shell(surface, there, thick):
    return there & (Y < surface) & (Y > surface - thick)


def turned(part):
    """The stash shows things from the right, and these are only something from the front."""
    save = part.save

    def turned(pack):
        part.v = part.v[tuple(slice(a, b) for a, b in zip(*(lambda at: (at.min(0), at.max(0) + 1))(np.argwhere(part.v > 0))))]
        cells = np.rot90(part.v, -1)
        part.v = np.zeros(tuple(int(n) for n in SIZE) if all(np.array(cells.shape) <= SIZE) else cells.shape, np.uint8)
        part.v[:cells.shape[0], :cells.shape[1], :cells.shape[2]] = cells
        part.foot = tuple(int(l + n / 2) for l, n in zip(LOW, cells.shape))
        return save(pack)
    part.save = turned
    return part


STRAP = (SIDE > 29) & (SIDE < 33) & (Y < 6) & (Y > -8)

# A net of steel wire over nose, cheeks and mouth, with a rim of rubber.
mesh_mask = Part("mesh_mask", "mask", (0, 0, 24))
skin, there = face(32, -2, 50)
bridge = np.clip(6 - SIDE, 0, 6) * (Z > 30) * 0.9
net = shell(skin + bridge, there & (Z < 47 - np.clip(SIDE - 8, 0, 30) * 0.35), 2.2)
mesh_mask.put(net, STEEL).put(net & ((np.floor(X) + np.floor(Z)) % 3 == 0) & (Z % 2 < 1), GROOVE)
rim = shell(skin + bridge + 1, there & (Z < 47 - np.clip(SIDE - 8, 0, 30) * 0.35), 4)
mesh_mask.put(rim & (Z > 44 - np.clip(SIDE - 8, 0, 30) * 0.35), RUBBER).put(rim & (SIDE > 28.5), RUBBER)
mesh_mask.put(rim & (Z < 2), RUBBER).put(STRAP & (Z > 26) & (Z < 32), PART)

# A thick chin of plastic and fibre, open before the mouth, that hangs from the rails of the helmet.
jaw_guard = Part("jaw_guard", "mask", (0, 0, 24))
skin, there = face(34, -6, 56, 29)
guard = shell(skin, there & (Z < 34), 5)
jaw_guard.put(guard, TAN).paint((Z > 32) | (Z < -2), TAN_DARK).paint((SPECKS > 0.93), TAN_LIGHT)
for z in (12, 19, 26):
    jaw_guard.put(guard & (SIDE < 15) & (abs(Z - z) < 1.6) & (Y > skin - 3), GROOVE)
jaw_guard.put(shell(skin + 1, there & (Z < 34) & (abs(SIDE - 19) < 1.2), 2), TAN_DARK)
jaw_guard.put((SIDE > 29) & (SIDE < 34) & (Y > -6) & (Y < 9) & (Z > 22) & (Z < 52), PART)
jaw_guard.put((SIDE > 33) & (SIDE < 35) & ((Y - 2) ** 2 + (Z - 46) ** 2 < 12), STEEL)

# Pressed steel with two slits, riveted at its edge, and scratched.
steel_mask = Part("steel_mask", "mask", (0, 0, 40))
skin, there = face(33, -4, 80, 27)
nose = np.clip(1 - (SIDE / 6) ** 2, 0, 1) * np.clip(1 - ((Z - 40) / 13) ** 2, 0, 1) * 8
brow = np.clip(1 - abs(Z - 60) / 4, 0, 1) * 3 * (SIDE < 27)
plate = shell(skin + nose + brow, there, 4)
IRON, IRON_DARK, IRON_LIGHT = ink("#5e6468"), ink("#474c50"), ink("#7b8286")
steel_mask.put(plate, IRON).paint(SPECKS > 0.9, IRON_DARK).paint((SPECKS < 0.03) | (brow > 2.2) | (nose > 6.5), IRON_LIGHT)
steel_mask.put(plate & (abs(Z - 53) < 2.2) & (SIDE > 6) & (SIDE < 22), 0)
steel_mask.put(shell(skin - 3, there & (abs(Z - 53) < 3.2) & (SIDE > 5) & (SIDE < 23), 1.5), GROOVE)
for x in (4, 9, 14):
    steel_mask.put(plate & (abs(SIDE - x) < 1.1) & (Z > 9) & (Z < 21 - x * 0.3), GROOVE)
edge = SIDE / 33
ring = edge ** 2.6 + abs((Z - 38) / 42) ** 3.0
steel_mask.paint((ring > 0.86) & (np.floor(np.arctan2(Z - 38, X + 0.0) * 5.1) % 2 == 0) & (ring < 0.95), IRON_LIGHT)
steel_mask.put(STRAP & (Z > 44) & (Z < 50), PART)

# A skull of black plastic: brows like wings, lenses as large as those of a gas mask, no nose, and all its teeth.
skull_mask = Part("skull_mask", "mask", (0, 0, 40))
COAL, COAL_DARK, COAL_LIGHT, SHINE = ink("#34363a"), ink("#212327"), ink("#54575d"), ink("#9aa4ac")
VISOR, VISOR_LIGHT = ink("#0b0c0e"), ink("#23282e")
skin, there = face(33, -8, 82, 26)
there = there & (SIDE < 33 - np.clip(27 - Z, 0, 40) * 0.42)                                       # the jaw is narrow
hole = ((SIDE - 14.5) / 10.5) ** 2 + ((Z - 49 - (SIDE - 14) * 0.18) / 8.6) ** 2                   # they rise to the sides
socket = np.clip(1.5 - hole, 0, 1) * 4
wing = 60 + np.clip(SIDE - 3, 0, 22) * 0.34
brow = np.clip(1 - abs(Z - wing) / 4.6, 0, 1) * 7 * (SIDE < 29)
bone = np.clip(1 - abs(Z - 37 + (SIDE - 20) * 0.3) / 5, 0, 1) * np.clip(1 - abs(SIDE - 21) / 10, 0, 1) * 8
hollow = np.clip(1 - ((SIDE - 19) / 7) ** 2 - ((Z - 20) / 11) ** 2, 0, 1) * 5
teeth = (abs(Z - 13) < 9.5) & (SIDE < 15.5 - abs(Z - 13) * 0.18)
gums = np.where(teeth, 3.4 - (SIDE / 15) ** 2 * 1.5, 0)
form = skin + brow + bone + gums - socket - hollow
skull = shell(form, there, 5)
skull_mask.put(skull, COAL).paint(SPECKS > 0.93, COAL_DARK)
skull_mask.paint((brow > 4.6) | (bone > 5) | (abs(Z - 74) < 1) & (SIDE < 18), COAL_LIGHT).paint((hollow > 1.2) | (socket > 0.6) & (hole > 1), COAL_DARK)
skull_mask.put(skull & (hole < 1), 0).put(shell(form + 2.2, there & (hole < 1), 2.5), VISOR)
skull_mask.paint((hole < 1) & ((SIDE - 12) ** 2 / 14 + (Z - 53) ** 2 / 4 < 1), SHINE).paint((hole < 0.95) & (hole > 0.72) & (Z < 47), VISOR_LIGHT)
nostrils = (SIDE < 5.2 - (Z - 27) * 0.36) & (Z > 27) & (Z < 41) & (SIDE > 0.6)
skull_mask.put(skull & nostrils & (Y > form - 3.5), 0).paint(nostrils, VISOR)
skull_mask.paint(teeth, COAL_LIGHT).put(skull & teeth & (Y > form - 1.6) & (abs(Z - 13 - (SIDE / 15) ** 2 * 1.5) < 0.9), 0)
skull_mask.put(skull & teeth & (Y > form - 1.6) & (np.abs((SIDE % 4.2) - 2.1) > 1.65), 0)
skull_mask.paint((Y < form - 1.6) & (Y > form - 3) & teeth, GROOVE)
for z in (62, 67):
    skull_mask.put(skull & (SIDE > 24) & (SIDE < 29) & (abs(Z - z) < 0.9), GROOVE)
skull_mask.put(STRAP & (Z > 42) & (Z < 50), PART)

# Somebody with dark hair, brows like brushes and a full beard, in painted rubber.
familiar_face = Part("familiar_face", "mask", (0, 0, 40))
SKIN, SKIN_DARK, SKIN_LIGHT, BLUSH = ink("#c79a7e"), ink("#a97e65"), ink("#d9ae92"), ink("#bd8570")
HAIR, HAIR_DARK, HAIR_LIGHT = ink("#2a211d"), ink("#1b1512"), ink("#3d312a")
LIPS, LIPS_DARK, EYE, IRIS = ink("#a8685c"), ink("#7c463f"), ink("#ddd6cb"), ink("#33231a")
skin, there = face(34, -2, 86, 26)
nose = np.clip(1 - (SIDE / (4.2 + np.clip(46 - Z, 0, 10) * 0.42)) ** 2, 0, 1) * np.clip(1 - ((Z - 40) / 14) ** 2, 0, 1) * np.where(Z > 40, 6, 9)
sockets = np.clip(1 - ((SIDE - 13) / 8) ** 2 - ((Z - 53) / 5) ** 2, 0, 1) * 3
cheeks = np.clip(1 - ((SIDE - 17) / 9) ** 2 - ((Z - 39) / 9) ** 2, 0, 1) * 2.2
form = skin + nose + cheeks - sockets
flesh = shell(form, there, 4)
familiar_face.put(flesh, SKIN).paint(SPECKS > 0.94, SKIN_DARK)
familiar_face.paint((cheeks > 0.7) & (SPECKS < 0.3), BLUSH).paint((nose > 7) | (Z > 64) & (Z < 72) & (SIDE < 12) & (SPECKS < 0.4), SKIN_LIGHT)
familiar_face.paint((nose > 0.4) & (nose < 2.2) & (Z < 46) | (sockets > 0.2) & (Z > 55), SKIN_DARK)
familiar_face.paint((abs(SIDE - 3.6) < 1.5) & (abs(Z - 32.6) < 1.2), HAIR_DARK)                 # the nostrils
eye = ((SIDE - 13) / 6.2) ** 2 + ((Z - 52.4) / 2.5) ** 2 < 1                                     # half closed, and quite calm
familiar_face.paint(eye, EYE).paint(eye & ((SIDE - 12.6) ** 2 + (Z - 52.8) ** 2 < 6.5), IRIS)
familiar_face.paint((abs(Z - 55) < 0.6) & (abs(SIDE - 13) < 6.6), HAIR_DARK)
arch = 60.5 + np.clip(1 - ((SIDE - 15) / 11) ** 2, 0, 1) * 1.6
brows = (abs(Z - arch) < 2.3 - np.clip(SIDE - 17, 0, 9) * 0.16) & (SIDE > 5) & (SIDE < 25)
familiar_face.put(shell(form + 1.2, there & brows, 3), HAIR)
mouth = (SIDE < 9.5) & (abs(Z - 23.2) < 2.7 - SIDE * 0.12)
lash = (SIDE < 14) & (abs(Z - 28.6 + SIDE * 0.14) < 2.4)
jaw = (Z < 20.2 + np.clip(SIDE - 12, 0, 30) * 1.0) | (SIDE > 10.5) & (Z < 27 + np.clip(SIDE - 14, 0, 30) * 1.15) | (SIDE > 27) & (Z < 58)
bare = (SIDE > 3) & (SIDE < 8) & (Z > 16) & (Z < 20) & (SPECKS < 0.5)                       # thinner beside the chin
beard = (jaw | lash) & ~mouth
familiar_face.put(shell(form + 2.2 + np.clip(12 - Z, 0, 14) * 0.18, there & beard & ~bare, 5), HAIR)
familiar_face.paint(mouth, LIPS).paint(mouth & (abs(Z - 23.4) < 0.6), LIPS_DARK)
fringe = 74 - np.clip(X + 14, 0, 40) * 0.12 + np.floor(np.sin(X * 0.9) * 1.2)                    # combed to one side
top = (Z > fringe) | (SIDE > 26.5) & (Z > 55)
familiar_face.put(shell(form + 2.6 + np.clip(Z - 74, 0, 9) * 0.22, there & top, 6), HAIR)
dark = (familiar_face.v == HAIR)
familiar_face.v[dark & (SPECKS > 0.72)] = HAIR_DARK
familiar_face.v[dark & (SPECKS < 0.16)] = HAIR_LIGHT
familiar_face.put(STRAP & (Z > 44) & (Z < 49), PART)

# A face as in a drawn story: smooth, with clear shadows, a swept fringe and glasses.
drawn_face = Part("drawn_face", "mask", (0, 0, 40))
PALE, PALE_DARK, PALE_LIGHT, WARM = ink("#efc4a4"), ink("#d69c7c"), ink("#f9d9bf"), ink("#e6a78d")
BROWN, BROWN_DARK, BROWN_LIGHT = ink("#4b3327"), ink("#2c1d18"), ink("#a8743f")
WHITE, BLUE, BLUE_DARK, FRAME, LINE = ink("#f4f1ee"), ink("#4a63b8"), ink("#1f2a5c"), ink("#17171b"), ink("#7d4a3b")
skin, there = face(33.5 - np.clip(27 - Z, 0, 40) * 0.3, -2, 86, 25)
nose = np.clip(1 - (SIDE / 3.2) ** 2, 0, 1) * np.clip(1 - ((Z - 36) / 7) ** 2, 0, 1) * 4
form = skin + nose
drawn_face.put(shell(form, there, 4), PALE)
drawn_face.paint(there & (X > 21 - np.clip(30 - Z, 0, 40) * 0.42) & (Z < 50), PALE_DARK)          # the light comes from one side
drawn_face.paint((X > 1) & (X < 4) & (abs(Z - 34) < 2.5) | (SIDE < 3) & (abs(Z - 31.5) < 0.6), PALE_DARK)
drawn_face.paint((X < 0) & (X > -2.5) & (abs(Z - 38) < 3), PALE_LIGHT)
drawn_face.paint((abs(SIDE - 18) < 5) & (abs(Z - 37) < 1.6) & (np.floor(X + Z) % 3 < 1), WARM)
eye = (abs(SIDE - 13) < 6.4) & (Z > 47.6) & (Z < 54.6 - np.clip(abs(SIDE - 13) - 3, 0, 5) * 0.7)
ball = ((SIDE - 12.6) / 3.6) ** 2 + ((Z - 51) / 4) ** 2 < 1
drawn_face.paint(eye, WHITE).paint(eye & ball, BLUE).paint(eye & ball & ((SIDE - 12.6) ** 2 + (Z - 50.6) ** 2 < 3.2), BLUE_DARK)
drawn_face.paint(eye & ball & (Z > 52.4), BLUE_DARK).paint((X + 14.6) ** 2 + (Z - 52.4) ** 2 < 1.4, WHITE).paint((X - 11) ** 2 + (Z - 52.4) ** 2 < 1.4, WHITE)
drawn_face.paint((abs(SIDE - 13) < 7.2) & (abs(Z - 55 + np.clip(SIDE - 16, 0, 9) * 0.4) < 0.9), BROWN_DARK)
drawn_face.paint((SIDE > 5.5) & (SIDE < 22) & (abs(Z - 62.5 - np.clip(1 - ((SIDE - 15) / 9) ** 2, 0, 1) * 1.4) < 1), BROWN_DARK)
smile = 20.6 + (SIDE / 9.5) ** 2 * 1.9
drawn_face.paint((SIDE < 10.5) & (abs(Z - smile) < 0.75), LINE).paint((SIDE < 3.5) & (abs(Z - 16.6) < 0.6), WARM)
rim = np.maximum(abs(SIDE - 13.6) / 10.6, abs(Z - 50.6) / 7.4)
corner = ((np.clip(abs(SIDE - 13.6) - 7.4, 0, 9) / 3.2) ** 2 + (np.clip(abs(Z - 50.6) - 4.2, 0, 9) / 3.2) ** 2) < 1
inner = (abs(SIDE - 13.6) < 9) & (abs(Z - 50.6) < 5.8)
glasses = corner & ~inner | (SIDE < 3.4) & (abs(Z - 53) < 1) | (SIDE > 23.6) & (abs(Z - 53.4) < 1.3)
drawn_face.put(shell(np.maximum(form, 21 - np.clip(SIDE - 20, 0, 20) * 1.1) + 2.4, there & glasses, 2.4), FRAME)
strand = abs(((X + 40 + (Z - 60) * 0.45) % 11) - 5.5) / 5.5                                        # the tips of the fringe
fringe = 64 + strand * 9 + np.clip(X - 6, 0, 40) * 0.18
locks = (Z > fringe) | (SIDE > 26 + strand * 1.5) & (Z > 46 + strand * 6)
drawn_face.put(shell(form + 3 + np.clip(Z - 66, 0, 20) * 0.2 - strand * 0.8, there & locks, 6), BROWN)
hair = drawn_face.v == BROWN
drawn_face.v[hair & (strand > 0.8)] = BROWN_DARK
drawn_face.v[hair & (abs(Z - 76 - strand * 2) < 1.8) & (strand < 0.62) & (SIDE < 25)] = BROWN_LIGHT
under = shell(form, there, 4) & (Z > fringe - 2.4) & (Z <= fringe) & (SIDE < 27)
drawn_face.v[under & (drawn_face.v == PALE)] = PALE_DARK
drawn_face.put(STRAP & (Z > 40) & (Z < 45), PART)

ALL = [turned(part) for part in (mesh_mask, jaw_guard, skull_mask, steel_mask, familiar_face, drawn_face)]

if __name__ == "__main__":
    for part in ALL:
        print(*part.save(sys.argv[1]))
