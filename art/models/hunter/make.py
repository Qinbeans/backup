"""make.py PACK: the two who hunt on the moor. The hunter has a long waxed coat, a cap, a beard, and over all of it a
vest that shines orange from afar. The sniper is hung with rags and straw in the colours of the ground.

Both are built like the raider, and hold a gun like him: what is the same comes from his file."""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

spec = importlib.util.spec_from_file_location("raider", Path(__file__).parent.parent / "raider/make.py")
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
b = r.b
ink, pick, rounded, worn, Part = b.ink, b.pick, b.rounded, b.worn, b.Part


# The hunter is drawn brighter than others, for the sake of the vest. All but that is painted darker for it.
DARKER = 0.66


def dark(*colour):
    return tuple(int(c * DARKER) for c in colour)


def dress(seed, suit, grime, boot, sole, glove, strap, pad):
    """The colours of what both have, in a palette of their own."""
    b.PALETTE.clear()
    b.rng = np.random.default_rng(seed)
    shades = lambda colours: [ink(*c) for c in colours]
    b.SUIT[:], b.GRIME[:], b.BOOT[:], b.GLOVE[:], b.PAD[:] = map(shades, (suit, grime, boot, glove, pad))
    b.SOLE, b.STRAP, b.BLOOD = ink(*sole), ink(*strap), ink(*suit[0])
    b.STEEL[:] = shades([(110, 104, 84), (96, 92, 76), (124, 118, 96)])


def face(beard, skins=((168, 128, 98), (154, 116, 88))):
    skin, hair = [ink(*c) for c in skins], [ink(*beard), ink(*(c - 12 for c in beard))]
    eyes = ink(28, 24, 22)

    def head(x, y, z):
        if z < 50:
            return pick(skin) if rounded(x, y, 0, -0.4, 2.3, 2.3, 2) else 0
        if not rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
            if 4 <= y < 5 and abs(x + 0.5) < 2.6 and 50 <= z < 53:
                return pick(hair)                                     # the beard sticks out
            return pick(skin) if 4 <= y < 5 and 54 <= z < 56 and abs(x + 0.5) < 1 else 0   # the nose
        if y >= 2 and z < 54 and not (z == 53 and abs(x + 0.5) < 1.5):
            return pick(hair)
        if y >= 3 and z == 55 and 1 < abs(x + 0.5) < 3:
            return eyes
        if y < 1 and z < 57 or z >= 58:
            return pick(hair)
        return pick(skin)

    return head


def coat(cloth, seam, low=17):
    """Open in front below the belt, and wider the lower it is, so that legs have room in it."""
    def part(x, y, z):
        side = abs(x + 0.5)
        if z >= 47:                                                   # the collar, turned up
            ring = rounded(x, y, 0, 0, 4.3, 4.7, 2.4) and not rounded(x, y, 0, 0, 3.0, 3.2, 2.4)
            return pick(cloth) if ring and z < 51 and not (y > 2 and side < 2) else 0
        wide = 7.1 + max(0, 34 - z) * 0.16 + max(0, z - 34) * 0.08 - max(0, z - 45) * 0.8
        deep = 4.9 + max(0, 34 - z) * 0.17
        if not rounded(x, y, 0, 0, wide, deep) or rounded(x, y, 0, 0, wide - 1.2, deep - 1.1):
            return 0
        if side > 5.6 and z > 40 or z < 29 and y > 0 and side < 1.2 + (29 - z) * 0.12:
            return 0
        if side < 0.6 and y > 0 or z in (low, 30):
            return seam
        if y > 0 and 25 <= z < 29 and 3 < side < 6:
            return seam if z == 28 else pick(cloth)                   # pockets
        return worn(x, y, z, cloth, b.GRIME, 0.08)

    return Part("coat", (-11, -9, low), (11, 9, 51), (0, 0, 31), "torso").fill(part)


def bright_vest():
    """The one thing that one sees of him from across a valley."""
    cloth, band = [ink(255, 106, 12), ink(255, 118, 24), ink(246, 96, 8)], [ink(238, 240, 214), ink(224, 228, 200)]
    edge = ink(214, 226, 60)

    def part(x, y, z):
        side = abs(x + 0.5)
        low = max(0, 34 - z)
        wide = 8.3 + low * 0.16 + max(0, z - 34) * 0.08 - max(0, z - 45) * 0.8
        deep = 6.1 + low * 0.17
        if not rounded(x, y, 0, 0, wide, deep) or rounded(x, y, 0, 0, wide - 1.1, deep - 1.1):
            return 0
        if side > 6 and z > 40:
            return 0
        if z in (33, 34, 39, 40) or z > 40 and 3 <= side < 5:
            return pick(band)
        if z in (24, 47) or side < 0.6 and y > 0:
            return edge
        return pick(cloth)

    return Part("bright_vest", (-11, -9, 24), (11, 9, 48), (0, 0, 31), "torso").fill(part)


def cap():
    cloth, peak = [ink(255, 110, 16), ink(240, 98, 10)], ink(*dark(70, 50, 34))

    def part(x, y, z):
        if z == 57 and 3 <= y < 8 and abs(x + 0.5) < 3.8 - max(0, y - 5) * 0.6:
            return peak
        size = 4.5 - max(0, z - 59) * 0.8
        if z < 57 or not rounded(x, y, 0, 0, size, size + 0.3, 2.3) or z < 60 and rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
            return 0
        return peak if z == 57 or z >= 62 and abs(x + 0.5) < 1 else pick(cloth)

    return Part("cap", (-5, -5, 57), (5, 8, 63), (0, 0, 57), "head").fill(part)


RAGS = [(74, 82, 44), (92, 92, 52), (58, 64, 38), (122, 108, 66), (100, 76, 48), (140, 126, 80)]


def ragged(x, y, z, colours):
    """Strands that hang down: each column has a colour, with gaps between them."""
    strand = (x * 7 + y * 13) % 11
    return 0 if strand == 3 and z % 5 < 2 else colours[(strand + (z // 6)) % len(colours)]


def hood():
    colours = [ink(*c) for c in RAGS]

    def part(x, y, z):
        size = 5.3 - max(0, z - 59) ** 1.4 * 0.35
        if y > 2 and z < 58 and abs(x + 0.5) < 3.6 or not rounded(x, y, 0, -0.4, size, size + 0.4, 2.3):
            return 0
        if z < 61 and rounded(x, y, 0, 0, 3.8, 4.1, 2.6):
            return 0
        return ragged(x, y, z, colours)

    return Part("hood", (-7, -7, 49), (7, 6, 65), (0, 0, 57), "head").fill(part)


def cape():
    """Over the shoulders and down the back, uneven at its lower edge."""
    colours = [ink(*c) for c in RAGS]

    def part(x, y, z):
        side = abs(x + 0.5)
        wide, deep = 8.6 + max(0, 46 - z) * 0.05, 6.0 + max(0, 46 - z) * 0.07
        ends = 20 + (x * 5 + y * 3) % 6
        if z >= 47:
            ring = rounded(x, y, 0, 0, 10.0 - (z - 47) * 1.6, 5.4) and not rounded(x, y, 0, 0, 3.8, 4.0)
            return ragged(x, y, z, colours) if ring else 0
        if y > 2 or z < ends or not rounded(x, y, 0, 0, wide, deep) or rounded(x, y, 0, 0, wide - 1.3, deep - 1.1):
            return 0
        if side > 6.6 and 30 < z < 46:
            return 0                                                  # the arms come out here
        return ragged(x, y, z, colours)

    return Part("cape", (-11, -9, 20), (11, 6, 50), (0, 0, 31), "torso").fill(part)


def body(head, *clothes):
    parts = [
        Part("torso", (-9, -4, 28), (9, 4, 50), (0, 0, 28), points={"feet": (0, 0, 0)}).fill(b.torso),
        Part("head", (-4, -4, 48), (4, 6, 60), (0, 0, 49), "torso").fill(head),
        *b.arm(-1), *b.arm(1), *b.leg(-1), *b.leg(1), *clothes,
    ]
    return b.with_hands(parts, "support")


def write(pack, name, parts):
    out = pack / "npcs" / name
    out.mkdir(parents=True, exist_ok=True)
    b.vox(out / f"{name}.vox", [p.cells for p in parts])
    rig = b.rig(parts)
    for one in rig:
        one["model"] = one["model"].replace("bandit.vox", f"{name}.vox")
    clips = dict(stand=r.stand, walk=r.walk, run=r.run, startled=r.startled, wind_up=r.aim, swing=r.swing, aim=r.aim,
                 shoot=r.shoot, hurt=r.hurt, die=b.die)
    whole = {"name": name.capitalize(), "parts": rig, "clips": clips}
    (out / f"{name}.rig.json").write_text(json.dumps(whole, default=float))
    print(name, {p.name: int((p.cells > 0).sum()) for p in parts}, len(b.PALETTE), "colours")


def main(pack):
    several = lambda *colours: [dark(*c) for c in colours]
    dress(21, several((74, 62, 46), (66, 54, 40), (82, 70, 52)), several((50, 42, 32), (60, 54, 38)),
          several((44, 34, 26), (54, 42, 32)), dark(24, 20, 18), several((70, 48, 30), (60, 40, 26)), dark(36, 28, 22),
          several((60, 50, 38), (52, 44, 34)))
    b.STEEL[:] = [ink(*c) for c in several((110, 104, 84), (96, 92, 76), (124, 118, 96))]
    cloth = [ink(*c) for c in several((70, 66, 44), (62, 58, 38), (78, 74, 50))]
    head = face(dark(92, 70, 48), several((168, 128, 98), (154, 116, 88)))
    write(pack, "hunter", body(head, coat(cloth, ink(*dark(44, 38, 26))), bright_vest(), cap()))

    dress(22, [(70, 72, 46), (62, 64, 40), (80, 80, 52)], [(52, 48, 32), (92, 82, 52)], [(50, 44, 32), (58, 52, 38)],
          (26, 24, 20), [(58, 56, 40), (50, 48, 34)], (40, 38, 28), [(66, 62, 42), (56, 54, 36)])
    cloth = [ink(66, 68, 42), ink(58, 60, 38), ink(76, 76, 48)]
    write(pack, "sniper", body(face((62, 54, 44)), coat(cloth, ink(42, 42, 28), 22), cape(), hood()))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
