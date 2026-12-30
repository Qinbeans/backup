"""make.py PACK: the boss of the moor. Built like the hunters there and as tall, but one knows him by his outline: a cap
with a long peak, ear flaps and a hard shell below the cloth, a grey beard, a scarf whose end hangs down his back, and a
pack with a roll across the top. His orange vest is open over plates."""
import importlib.util
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent))
import faces

spec = importlib.util.spec_from_file_location("hunter", Path(__file__).parent.parent / "hunter/make.py")
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
# The hunters are lit twice as bright for the sake of their vests, and so is what they hold. He is not.
h.DARKER = 0.92
b, dark = h.b, h.dark
ink, pick, rounded, worn, Part = h.ink, h.pick, h.rounded, h.worn, h.Part


def carrier():
    """Two plates and what holds them, close to the coat."""
    cloth, seam = [ink(*dark(78, 74, 52)), ink(*dark(68, 66, 46))], ink(*dark(48, 46, 32))

    def part(x, y, z):
        side = abs(x + 0.5)
        if not rounded(x, y, 0, 0, 7.0, 6.3) or rounded(x, y, 0, 0, 6.4, 4.7):
            return 0
        if z >= 45:
            return seam if 2.5 <= side < 4.5 else 0
        if side > 5.4 and not 32 <= z < 38:
            return 0
        if z in (31, 44) or y > 0 and z in (34, 37) and side < 5:
            return seam
        return pick(cloth)

    return Part("slick_carrier", (-8, -7, 31), (8, 7, 48), (0, 0, 31), "torso").fill(part)


def open_vest():
    """As the hunters have, but worn for years, and open in front."""
    whole = h.bright_vest()
    faded = [ink(244, 104, 24), ink(230, 96, 20), ink(252, 114, 30)]
    grime = [ink(178, 84, 32), ink(140, 74, 36)]
    low, bright = whole.low, whole.cells

    def part(x, y, z):
        at = tuple(int(n - o) for n, o in zip((x, y, z), low))
        color = bright[at]
        side = abs(x + 0.5)
        if not color or y > 2 and side < 3.6:
            return 0
        if y > 2 and side < 4.6:
            return grime[1]
        if z in (33, 34, 39, 40) or z > 40 and 3 <= side < 5:
            return color
        return pick(grime) if z < 28 and b.rng.random() < 0.4 else pick(faded)

    return Part("bright_vest", (-11, -9, 24), (11, 9, 48), (0, 0, 31), "torso").fill(part)


def cap():
    """Cloth over a shell, with a long peak and flaps that hang over his ears."""
    cloth, seam = [ink(236, 98, 22), ink(218, 88, 18), ink(248, 110, 30)], ink(*dark(70, 48, 32))
    fur, peak = [ink(*dark(140, 116, 86)), ink(*dark(122, 100, 74))], ink(*dark(58, 42, 30))

    def part(x, y, z):
        side = abs(x + 0.5)
        if 57 <= z <= 58 and 3 <= y < 11 - (z - 57) * 5 and side < 4.8 - max(0, y - 7) * 0.7:
            return peak
        if 51 <= z < 57:                                              # the flaps
            flap = 3.7 <= side < 5.2 and -3 <= y < 2 and z >= 51 + (y == 1) + (y == -3)
            return (pick(fur) if side < 4.4 or z == 51 else pick(cloth)) if flap else 0
        size = 5.2 - max(0, z - 60) * 0.75
        if z < 57 or not rounded(x, y, 0, 0, size, size + 0.3, 2.5) or z < 60 and rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
            return 0
        return pick(fur) if z == 57 else seam if z >= 63 and side < 1 else pick(cloth)

    return Part("cap", (-6, -6, 51), (6, 11, 65), (0, 0, 57), "head").fill(part)


def scarf():
    """Around his neck, with one end that hangs far down over the pack on the left."""
    wool, stripe = [ink(*dark(128, 44, 38)), ink(*dark(112, 36, 32))], ink(*dark(190, 176, 140))

    def part(x, y, z):
        side = abs(x + 0.5)
        if z >= 46:
            low = 46 if y > 2 else 47
            ring = rounded(x, y, 0, 0, 5.6, 5.9, 2.4) and not rounded(x, y, 0, 0, 3.4, 3.6, 2.4)
            return pick(wool) if ring and low <= z < (49 if y > 0 else 51) else 0
        hangs = 5 <= x < 9 and -9 <= y < -7 + (z > 43) and z >= 27 + (x % 2) * 2
        return 0 if not hangs else stripe if z in (30, 31, 34) else pick(wool)

    return Part("scarf", (-7, -9, 27), (9, 7, 51), (0, 0, 31), "torso").fill(part)


def pack():
    """Canvas, narrow enough for the arms, with a roll that is wider than his shoulders."""
    canvas, strap = [ink(*dark(94, 84, 56)), ink(*dark(84, 74, 50)), ink(*dark(104, 92, 62))], ink(*dark(54, 38, 26))
    roll = [ink(*dark(112, 104, 88)), ink(*dark(100, 92, 78))]

    def part(x, y, z):
        side = abs(x + 0.5)
        if (y + 10.5) ** 2 + (z - 49.5) ** 2 <= 9.8:                  # the roll
            return strap if 4 <= side < 5 else roll[0] if side > 9 and (y + z) % 2 else pick(roll) if side < 10 else 0
        if z >= 47 or not (-14 <= y < -6 and side < 6.2 - (y < -13)):
            return 0
        if z < 38 and y < -13 and side < 4:
            return strap if z == 37 else pick(canvas)                 # a pocket
        if y < -13:
            return 0
        return strap if 3 <= side < 4 or z == 44 else worn(x, y, z, canvas, b.GRIME, 0.08)

    return Part("hiking_pack", (-11, -14, 28), (11, -6, 53), (0, -6, 31), "torso").fill(part)


def main(folder):
    several = lambda *colours: [dark(*c) for c in colours]
    h.dress(41, several((66, 60, 50), (58, 52, 44), (74, 68, 56)), several((50, 42, 32), (62, 56, 40)),
            several((44, 34, 26), (54, 42, 32)), dark(24, 20, 18), several((70, 48, 30), (60, 40, 26)), dark(36, 28, 22),
            several((60, 50, 38), (52, 44, 34)))
    b.STEEL[:] = [ink(*c) for c in several((110, 104, 84), (96, 92, 76), (124, 118, 96))]
    cloth = [ink(*c) for c in several((62, 52, 38), (54, 46, 34), (70, 60, 44))]
    # Lines from wind and sun, and more white than grey in his beard.
    face = faces.Face(b, 12, several((168, 118, 92), (152, 104, 80)), dark(168, 162, 150), dark(84, 104, 118))
    h.write(folder, "dean", h.body(face.bare(beard=1), h.coat(cloth, ink(*dark(38, 32, 24)), 14), carrier(), open_vest(), pack(), scarf(), cap()))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
