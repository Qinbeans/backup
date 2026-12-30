"""guard.py PACK: those who work for the Engineer. The overalls of the plant with a band that shone once, plates cut out of a
boiler and welded together over chest and shoulders, and a hard hat with a welded visor. The rest as in ../hunter."""
import importlib.util
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent))
import faces

spec = importlib.util.spec_from_file_location("hunter", Path(__file__).parent.parent / "hunter/make.py")
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
b = h.b
ink, pick, rounded, Part = h.ink, h.pick, h.rounded, h.Part


def colours():
    steel = [ink(98, 102, 104), ink(86, 90, 92), ink(112, 116, 116)]
    return steel, ink(54, 50, 48), [ink(120, 74, 46), ink(104, 62, 40)], [ink(198, 160, 46), ink(34, 32, 30)]


def plates():
    """Two thick plates with straps, and a bent one on each shoulder."""
    steel, weld, rust, stripes = colours()

    def part(x, y, z):
        side = abs(x + 0.5)
        if 43 <= z < 49 and 6.2 <= side < 10.5 and abs(y) < 4.6 - (z - 43) * 0.3:
            return 0 if z < 47 and side < 9.2 else weld if z == 43 or abs(y) > 3.6 else pick(steel)
        if not rounded(x, y, 0, 0, 7.6, 6.9) or rounded(x, y, 0, 0, 6.4, 4.7) or z >= 48:
            return 0
        if z >= 45:
            return pick(b.PAD) if 2.5 <= side < 4.5 else 0
        if side > 5.6:
            return pick(b.PAD) if z in (33, 34, 39, 40) else 0
        if z in (30, 44) or side > 4.8 or z == 37 and side < 4.8:
            return weld
        if y > 0 and 31 <= z < 33:
            return stripes[(x + z) // 2 % 2]
        return pick(rust) if (x * 5 + z * 3 + y) % 11 == 0 else pick(steel)

    return Part("assault_carrier", (-11, -7, 30), (11, 7, 49), (0, 0, 31), "torso").fill(part)


def helmet():
    """A hard hat with a plate before the face, and a slit in that."""
    steel, weld, rust, stripes = colours()

    def part(x, y, z):
        side = abs(x + 0.5)
        size = 5.4 - max(0, z - 60) * 0.7
        if z >= 57 and rounded(x, y, 0, 0, size, size + 0.4, 2.5) and not (z < 60 and rounded(x, y, 0, 0, 3.8, 4.1, 2.6)):
            return stripes[0] if z < 62 or side > 1 else weld
        if 48 <= z < 58 and y >= 3 and side < 5 and 5 <= y + side * 0.35 < 6.6:
            if z in (54, 55) and side < 3.6:
                return stripes[1]
            return weld if z == 48 or side > 4 else pick(rust) if (x + z * 2) % 7 == 0 else pick(steel)
        return 0

    return Part("heavy_helmet", (-6, -6, 48), (6, 8, 64), (0, 0, 57), "head").fill(part)


def pack():
    """A tool bag, with the handle of something heavy sticking out of it."""
    def part(x, y, z):
        side = abs(x + 0.5)
        if 3 <= x < 5 and -9 <= y < -7 and 44 <= z < 53:
            return pick(b.GLOVE)
        if not (-11 <= y < -6 and side < 5.5 and 31 <= z < 45):
            return 0
        return b.STRAP if z in (37, 44) or side > 4.6 else pick(b.PAD)

    return Part("rucksack", (-6, -11, 31), (6, -6, 53), (0, -6, 31), "torso").fill(part)


def bands():
    """What shone once, around the chest below the plates and the hips."""
    tape = ink(156, 154, 132)

    def part(x, y, z):
        is_there = rounded(x, y, 0, 0, 6.6, 4.9) and not rounded(x, y, 0, 0, 5.4, 3.7) and z == 28
        return tape if is_there else 0

    return Part("scarf", (-8, -6, 28), (8, 6, 29), (0, 0, 31), "torso").fill(part)


def main(folder):
    h.dress(77, [(58, 72, 78), (50, 64, 70), (66, 80, 84)], [(38, 42, 42), (46, 48, 46)], [(36, 34, 32), (46, 42, 38)],
            (18, 18, 18), [(112, 76, 48), (98, 66, 42)], (44, 34, 26), [(74, 58, 40), (64, 50, 36)])
    face = faces.Face(b, 14, ((160, 118, 94), (148, 108, 84)), (58, 50, 44))
    h.write(folder, "engineer_guard", h.body(face.bare(beard=1), plates(), helmet(), pack(), bands()))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
