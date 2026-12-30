"""make.py PACK: the boss of the moor. Built like the hunters there and as tall, but one knows him by his outline: a cap
with a long peak, ear flaps and a hard shell below the cloth, a grey beard, a scarf whose end hangs down his back, and a
pack with a roll across the top. All of it has the colours of the land, and nothing of him is orange, unlike the
hunters."""
import importlib.util
import sys
from dataclasses import replace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent))
import faces

spec = importlib.util.spec_from_file_location("hunter", Path(__file__).parent.parent / "hunter/make.py")
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
b = h.b
# He runs faster than anybody, in long bounds, bent low.
RUNS = replace(h.people.CALM, lean=(-6, -10, -24), far=(2.60, 0.24, 9.5))
ink, pick, rounded, worn, Part = h.ink, h.pick, h.rounded, h.worn, h.Part


def carrier():
    """Two plates and what holds them, close to the coat."""
    cloth, seam = [ink(76, 72, 48), ink(68, 64, 42)], ink(50, 46, 32)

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


def cap():
    """Cloth over a shell, with a long peak and flaps that hang over his ears."""
    cloth, seam = [ink(86, 82, 50), ink(76, 74, 44), ink(98, 90, 56)], ink(58, 52, 34)
    fur, peak = [ink(118, 104, 76), ink(104, 92, 68)], ink(56, 48, 34)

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
    wool, stripe = [ink(92, 46, 40), ink(80, 40, 36)], ink(112, 92, 68)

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
    canvas, strap = [ink(84, 80, 50), ink(74, 72, 46), ink(94, 86, 56)], ink(54, 44, 30)
    roll = [ink(116, 106, 72), ink(104, 96, 64)]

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


def coat():
    """Down to below the knees, in patches of moss, heather and dry grass that are none of them large, so that no
    edge of him is one line from afar."""
    cloth = [ink(82, 78, 46), ink(72, 70, 42), ink(92, 84, 50)]
    patches = [[ink(98, 84, 58), ink(88, 76, 52)], [ink(84, 66, 62), ink(76, 60, 56)], [ink(116, 104, 64), ink(106, 94, 58)]]
    whole = h.coat(cloth, ink(56, 50, 34), 14)
    for at in zip(*whole.cells.nonzero()):
        x, y, z = (int(n + o) for n, o in zip(at, whole.low))
        patch = (x // 3 * 5 + y // 4 * 3 + z // 4 * 7) % 9
        if patch < 3 and b.rng.random() < 0.85:
            whole.cells[at] = pick(patches[patch])
    return whole


def main(folder):
    h.dress(41, [(80, 76, 48), (70, 68, 42), (90, 82, 52)], [(60, 52, 38), (74, 66, 44)], [(56, 46, 34), (66, 54, 40)],
            (30, 26, 22), [(80, 62, 42), (70, 54, 36)], (46, 38, 28), [(74, 64, 48), (66, 58, 42)])
    # Lines from wind and sun, and more grey than brown in his beard.
    face = faces.Face(b, 12, ((154, 112, 88), (140, 101, 78)), (132, 126, 112), (78, 92, 100))
    h.write(folder, "dean", h.body(face.bare(beard=1), coat(), carrier(), pack(), scarf(), cap()), RUNS)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
