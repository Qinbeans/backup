"""What the bosses wear, cut to the size of the player: the same steel, cloth and leather as on them, whose own files are
art/models/{breaker,gunner,rick,engineer}/make.py. Each part has the name of its item."""
import numpy as np


def trophies(b):
    ink, pick, rounded, worn, Part = b.ink, b.pick, b.rounded, b.worn, b.Part
    strap = [ink(44, 36, 30), ink(54, 44, 34)]
    plate = [ink(108, 110, 108), ink(96, 98, 98), ink(120, 120, 114)]
    rust = [ink(128, 76, 42), ink(108, 62, 36)]
    edge, rivet = ink(52, 55, 56), ink(162, 160, 150)
    coat = [ink(82, 88, 64), ink(74, 80, 58), ink(90, 96, 70)]
    stitch, grime = ink(54, 58, 44), [ink(52, 52, 42), ink(60, 58, 46)]
    brass, tip = [ink(198, 156, 66), ink(172, 132, 52)], ink(150, 84, 48)
    fur, seam = [ink(62, 50, 40), ink(52, 42, 34), ink(74, 60, 46)], ink(92, 68, 46)
    hide, char = [ink(112, 76, 48), ink(98, 66, 42), ink(124, 86, 56)], [ink(48, 36, 30), ink(60, 44, 34)]
    green, glass = [ink(74, 112, 38), ink(62, 98, 32)], ink(120, 196, 214)
    inside = lambda x, y: rounded(x, y, 0, 0, 6.2, 3.95)

    def shoulders(side, y, z):
        """Straps from the front to the back."""
        return 46 <= z < 49 and 2.6 < side < 4.8 and -5 <= y < 5 and not (z < 48 and abs(y + 0.5) < 4)

    def breaker_plate(x, y, z):
        """Three pieces of steel bent around the chest, on straps that cross behind."""
        side = abs(x + 0.5)
        if shoulders(side, y, z):
            return pick(strap)
        if y < 0:
            return pick(strap) if -5 <= y < -4 and 32 <= z < 47 and abs(side - (z - 35) * 0.42) < 1.1 and side < 5.2 else 0
        if not 32 <= z < 47 or side > 6.9 - max(0, 36 - z) * 0.5 or y < 1 or inside(x, y) or not rounded(x, y, 0, 0, 7.6, 5.7):
            return 0
        if z in (32, 37, 42, 46) or side > 6.4:
            return edge
        if z in (34, 39, 44) and int(side) in (2, 5):
            return rivet
        dent = np.hypot(x - 3, z - 40) < 1.3 or np.hypot(x + 4, z - 44) < 1.1
        return edge if dent else pick(rust) if b.rng.random() < 0.12 + (z in (36, 41)) * 0.4 else pick(plate)

    def gunner_coat(x, y, z):
        """Quilted and thick, with a collar, a skirt behind and two belts of rounds."""
        side = abs(x + 0.5)
        if z >= 48:
            ring = rounded(x, y, 0, 0, 6.2, 5.6, 2.4) and not rounded(x, y, 0, 0, 5.0, 4.6, 2.4)
            return 0 if not ring or z >= 51 or y > 2 and side < 2.5 else stitch if z == 50 else pick(coat)
        if z < 25 or inside(x, y) or not rounded(x, y, 0, 0, 7.8, 5.7) or z < 31 and y > -1:
            return 0
        if side < 0.7 and y > 0:
            return stitch
        if y > 0 and abs(abs(side - (z - 34) * 0.42)) < 1.2 and z < 47:
            return pick(brass) if (z + x) % 2 else tip if z % 3 == 0 else pick(strap)
        return stitch if z % 4 == 0 or int(side) % 4 == 3 and z % 4 != 2 else worn(x, y, z, coat, grime, 0.1)

    def gunner_helmet(x, y, z):
        """An old steel pot with a lip, low over the ears."""
        side = abs(x + 0.5)
        r = 5.4 - max(0, z - 59) ** 1.5 * 0.42
        low = 57 if y > 2 else 54
        dome = z >= low and rounded(x, y, 0, 0, r, r + 0.4, 2.3)
        lip = z == low and rounded(x, y, 0, 0, 6.2, 6.7, 2.3)
        if not (dome or lip) or rounded(x, y, 0, 0, 3.8, 4.1, 2.6) and z < 60:
            return 0
        if z == low or z == 59 and side > 4:
            return edge
        return rivet if b.rng.random() < 0.05 else pick(coat)

    def steel_apron(x, y, z):
        """Three plates one over the other, with a stripe painted on by hand, on straps around the neck."""
        side = abs(x + 0.5)
        if shoulders(side, y, z) and y > -3:
            return pick(strap)
        if -5 <= y < -4 and z in (35, 36) and side < 6 or z in (35, 36) and 6.2 <= side < 7.4 and -5 <= y < 5:
            return pick(strap)                                        # tied behind
        if not 27 <= z < 48 or not 5 <= y < 8:
            return 0
        row, low = (z - 27) // 7, (z - 27) % 7
        front = 6 + (row == 1)
        wide = 6.6 - max(0, z - 43) * 0.55
        if y not in (front, front - 1) or side > wide - (y == front) * 0.8:
            return 0
        if low in (0, 6):
            return edge
        if low in (1, 5) and int(side) == 4:
            return rivet
        if row == 1 and low == 3:
            return pick(green)
        return pick(rust) if (x * 7 + z * 3) % 19 < 3 else pick(plate)

    def fur_hat(x, y, z):
        """With flaps over the ears."""
        side = abs(x + 0.5)
        if 52 <= z < 57 and 3.9 < side < 5.8 and -3 <= y < 2:
            return pick(fur)
        size = 5.5 - max(0, z - 61) * 0.6
        if not 56 <= z < 64 or not rounded(x, y, 0, 0, size, size + 0.3, 2.6) or z < 60 and rounded(x, y, 0, 0, 3.8, 4.1, 2.6):
            return 0
        if z < 57 and y > 3:
            return 0
        return seam if z >= 61 and side < 4 and y < 3 and (x + y) % 5 == 0 else pick(fur)

    def leather_apron(x, y, z):
        """Burnt at its edge, with pockets and a belt."""
        side = abs(x + 0.5)
        if shoulders(side, y, z):
            return pick(strap)
        if z in (34, 35) and not inside(x, y) and rounded(x, y, 0, 0, 7.4, 5.2) and not (y > 0 and side < 1.4):
            return pick(strap)
        if z in (34, 35) and y == 5 and side < 1.4:
            return rivet
        if y != 4 + (z < 46) or not 24 + int(1.5 * np.sin(x * 1.3) + 1.5) <= z < 47 or side > 6 - max(0, z - 38) * 0.28:
            return 0
        if z < 28 or np.sin(x * 0.8 + z * 0.3) + np.sin(z * 0.5 - x * 0.35) > 1.6:
            return pick(char)
        return pick(strap) if z in (31, 40) and 1.6 < side < 5 else pick(hide)

    def welding_mask(x, y, z):
        """Half of one, riveted to a band around the head."""
        band = z in (57, 58) and rounded(x, y, 0, 0, 5.2, 5.6, 2.6) and not rounded(x, y, 0, 0, 4.2, 4.6, 2.6)
        if band and not (x < 0 and y > 0):
            return pick(strap)
        if not (49 <= z < 60 and -6 <= x < 0 and y >= 0):
            return 0
        if not rounded(x, y, 0, 0, 5.4, 6.4, 2.4) or rounded(x, y, 0, 0, 4.3, 5.1, 2.6):
            return 0
        if z in (54, 55) and -5 <= x < -1 and y > 2:
            return edge if z == 54 else glass
        if x == -1 or z in (49, 59):
            return edge
        return rivet if (x * 5 + z * 3) % 13 == 0 else pick(plate)

    body, top = ((-9, -7, 24), (9, 9, 52)), ((-7, -7, 49), (7, 8, 65))
    on_torso = (breaker_plate, gunner_coat, steel_apron, leather_apron)
    on_head = (gunner_helmet, fur_hat, welding_mask)
    return [Part(one.__name__, *body, (0, 0, 31), "torso").fill(one) for one in on_torso] + [
        Part(one.__name__, *top, (0, 0, 57), "head").fill(one) for one in on_head]
