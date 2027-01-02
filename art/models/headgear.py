"""Helmets that take goggles and a mask, and those masks, as they are worn on the head of ../bandit/make.py: x to the
right, y ahead, z up, the head from 48 to 60. The skin is at y = 3 and the nose one further, and goggles begin at 5."""
import numpy as np


class Headgear:
    def __init__(self, b, seed=17):
        self.b, self.rng = b, np.random.default_rng(seed)
        self.rail, self.pad = self.ink(38, 38, 36), [self.ink(46, 48, 48), self.ink(38, 40, 40)]
        self.bolt = self.ink(132, 134, 130)

    def ink(self, *colour):
        """One that is there already if it is close: a model can only have 255 of them."""
        away = {one: sum((a - c) ** 2 for a, c in zip(one, colour)) for one in self.b.PALETTE}
        near = min(away, key=away.get, default=colour)
        return self.b.ink(*(near if away.get(near, 999) < 90 else colour))

    def pick(self, shades):
        return shades[self.rng.integers(len(shades))]

    def shades(self, r, g, b, by=0.1):
        return [self.ink(*(int(n * much) for n in (r, g, b))) for much in (1, 1 - by, 1 + by)]

    def on_head(self, x, y, z):
        return self.b.rounded(x, y, 0, 0, 3.8, 4.1, 2.6) and z < 60

    def helmet(self, shell, web, wide=4.9, ears=True, low=55, plates=None):
        """A shell with rails, and a mount in front. `ears`: has cups below it. `low`: how far down it goes behind.
        `plates`: bolted over it."""
        def part(x, y, z):
            side = abs(x + 0.5)
            if ears and 53 <= z < 57 and 3.9 < side < 5.6 and -2 <= y < 2:
                return self.pick(self.pad)
            if self.on_head(x, y, z):
                return 0
            if plates and 57 <= z < 62 and -3 <= y < 3 and side == 5.5:
                return self.bolt if z in (58, 60) and y in (-2, 1) else self.pick(plates)
            r = wide - max(0, z - 59) * 0.7
            if z < (57 if y > -2 else low) or not self.b.rounded(x, y, 0, 0, r, r + 0.4, 2.4):
                return 0
            if not plates and z in (58, 59) and side > 4 and -4 <= y < 3 or z in (59, 60, 61) and y >= 3 and side < 1.6:
                return self.rail
            if plates and z >= 60 and side < 2 and y < 3:
                return self.pick(plates)
            return self.pick(web) if z in (57, low) else self.pick(shell)
        return part

    def mask(self, colour, low, high):
        """One thick over the skin, and `colour` says what of it has which colour, by side and height."""
        def part(x, y, z):
            side = abs(x + 0.5)
            if not low <= z < high or y < 0:
                return 0
            nose = side < 1 and z in (53, 54)                             # it is in the way there
            if nose and y in (4, 5):
                return 0 if y == 4 else colour(side, y, z)
            jaw = 4.7 if z > 50 else 4.3 - (50 - z) * 0.5
            inside = self.b.rounded(x, y, 0, 0, 3.7, 4.0, 2.6) and z >= 50
            return 0 if inside or not self.b.rounded(x, y, 0, 0, jaw, 4.9, 2.6) else colour(side, y, z)
        return part

    def all(self):
        """By their names in the pack."""
        black, olive = self.shades(48, 50, 52), self.shades(86, 92, 62, 0.16)
        sand, grey = self.shades(132, 116, 86, 0.07), self.shades(82, 86, 84, 0.08)
        dark, steel = self.shades(34, 35, 36), self.shades(98, 104, 108, 0.12)
        tan, slit = self.shades(138, 115, 80, 0.08), self.ink(16, 16, 18)
        skin, hair = self.shades(199, 154, 126, 0.05), self.shades(42, 33, 29, 0.2)
        shine = self.ink(150, 160, 168)
        lips, white, iris = self.ink(168, 104, 92), self.ink(221, 214, 203), self.ink(51, 35, 26)

        def mesh(side, y, z):
            return self.pick(dark) if z == 53 or side > 4 else steel[1] if (int(side) + z + y) % 2 else slit

        def jaw(side, y, z):
            return slit if z in (50, 52) and side < 2 and y >= 4 else tan[1] if z == 52 else self.pick(tan)

        def iron(side, y, z):
            if z == 55 and 1 <= side < 3.6 and y >= 2:
                return slit
            return slit if z in (50, 51) and side in (0.5, 2.5) and y >= 4 else steel[2] if z == 56 else self.pick(steel)

        def skull(side, y, z):
            if z in (54, 55) and 1 <= side < 3.6 and y >= 2:
                return shine if z == 55 and side < 2 else slit
            if z == 53 and side < 1 or z in (49, 51) and side < 2.6 and y >= 3:
                return slit
            return dark[2] if z in (50, 56) or z == 53 and side > 2 else self.pick(black)

        def familiar(side, y, z):
            if z == 56 and 0.9 < side < 3.6 or z < 50 or side > 3 and z < 55 or z == 52 and side < 3:
                return self.pick(hair)
            if z == 55 and 1 < side < 3:
                return iris if side < 2 else white
            return lips if z == 51 and side < 2 else self.pick(hair) if z < 52 else self.pick(skin)

        pale, brown = self.shades(239, 196, 164, 0.04), self.shades(34, 32, 36, 0.16)
        eye, line = self.ink(58, 34, 22), self.ink(125, 74, 59)

        def parted(side, y):
            """Where the forehead is seen between the strands."""
            return y >= 3 and side in (1.5, 3.5)

        def drawn(side, y, z):
            if z == 57:
                return self.pick(pale) if parted(side, y) else 0
            if side > 4 and z >= 54:
                return self.pick(brown)
            if y >= 2 and (z == 56 and 1 < side < 4 or z == 55 and side == 3.5):
                return slit                                                 # the glasses, open below as they are
            if z == 55 and 1 < side < 3:
                return eye if side < 2 else white
            return line if z == 51 and side < 2 and y >= 3 else self.pick(pale)

        def drawn_hair(x, y, z):
            """What it brings along, instead of the hair of whoever wears it."""
            side, less = abs(x + 0.5), 0.8 if z == 60 else 0
            if self.on_head(x, y, z) or not self.b.rounded(x, y, 0, 0, 4.7 - less, 5.0 - less, 2.6):
                return 0
            if side > 3.7 and -1 <= y < 1 and z < 57 or z == 57 and parted(side, y):
                return 0                                                    # the ears
            return self.pick(brown) if z >= (57 if y >= 0 else 56 if y >= -1 else 52) else 0

        return {
            "bump_helmet": ((-6, -6, 53), (6, 6, 64), self.helmet(black, dark, 4.8, ears=False, low=57)),
            "solenya_helmet": ((-7, -7, 53), (7, 7, 64), self.helmet(olive, self.shades(62, 66, 46), 5.2, ears=False, low=54)),
            "rifle_helmet": ((-6, -6, 53), (6, 6, 64), self.helmet(sand, self.shades(104, 90, 64), 5.1)),
            "assault_helmet": ((-7, -7, 53), (7, 7, 65), self.helmet(grey, dark, 5.2, plates=self.shades(66, 70, 70, 0.08))),
            "mesh_mask": ((-6, 0, 49), (6, 6, 54), self.mask(mesh, 49, 54)),
            "jaw_guard": ((-6, 0, 48), (6, 6, 53), self.mask(jaw, 48, 53)),
            "skull_mask": ((-6, 0, 48), (6, 6, 57), self.mask(skull, 48, 57)),
            "steel_mask": ((-6, 0, 48), (6, 6, 57), self.mask(iron, 48, 57)),
            "familiar_face": ((-6, 0, 48), (6, 6, 57), self.mask(familiar, 48, 57)),
            "drawn_face": ((-6, 0, 48), (6, 6, 58), self.mask(drawn, 48, 58)),
            "drawn_face_hair": ((-5, -5, 50), (5, 5, 61), drawn_hair),
        }


HELMETS = ("bump_helmet", "solenya_helmet", "rifle_helmet", "assault_helmet")
