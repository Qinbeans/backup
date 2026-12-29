"""The faces of those who have the body of ../bandit/make.py. They are built as the player's is, and as large as their
head always was, as that is what one hits: x to the right, y ahead, z up, from 48 to 60."""
import numpy as np


class Face:
    def __init__(self, b, seed, skin, hair, eye=(38, 32, 28)):
        """skin: its two shades. hair: that of the brows, the beard and the head."""
        self.b, self.rng = b, np.random.default_rng(seed)
        ink, less = b.ink, lambda c, by: tuple(int(n * by) for n in c)
        self.skin = [ink(*c) for c in skin]
        self.light, self.shadow = ink(*less(skin[0], 1.09)), ink(*less(skin[0], 0.84))
        self.lips = ink(*(int(n * by) for n, by in zip(skin[0], (0.88, 0.76, 0.76))))
        self.stubble = [ink(*(int(n * 0.8 + m * 0.2) for n, m in zip(c, hair))) for c in skin]
        self.hair = [ink(*hair), ink(*less(hair, 0.84)), ink(*less(hair, 1.16))]
        self.white, self.eye = ink(*(int(n * 0.6 + min(c * 0.45, 70)) for n, c in zip(skin[0], (skin[0][0],) * 3))), ink(*eye)

    def pick(self, shades):
        return shades[self.rng.integers(len(shades))]

    def bare(self, beard=0):
        """beard: 0 for stubble, 1 for a full one."""
        def head(x, y, z):
            side = abs(x + 0.5)
            if z < 50:
                return self.shadow if self.b.rounded(x, y, 0, -0.4, 2.3, 2.3, 2) else 0
            if y >= 4:
                if beard and y == 4 and side < 2.6 and 50 <= z < 52:
                    return self.pick(self.hair)
                nose = y == 4 and side < 1 and z in (53, 54)
                return 0 if not nose else self.light if z == 54 else self.skin[0]
            wide = 3.7 - (0.7 if z == 50 and not beard else 0)        # the jaw is narrower
            if not self.b.rounded(x, y, 0, 0, wide, 4.0, 2.6):
                return 0
            if z >= 58 or y < 1 and z >= 56 or y < -1 and z >= 52:
                return self.pick(self.hair)
            if side > 3 and y in (-1, 0) and z in (53, 54, 55):       # the ears lie close
                return self.shadow if z == 53 else self.light
            if y >= 3 or y == 2 and side > 2:
                if z == 56 and 0.9 < side < 3.2:
                    return self.hair[1]                               # the brows
                if z == 55 and 1 < side < 3:
                    return self.eye if side < 2 else self.white
                if z == 54 and 1 < side < 3:
                    return self.shadow
                if z == 51 and side < (1 if beard else 1.6):
                    return self.lips
                if z == 53 and side > 2:
                    return self.light
            if z < 53 and y > 0 and (z < 52 or side > 1.6):
                return self.pick(self.hair if beard else self.stubble)
            return self.pick(self.skin)
        return head

    def beard(self):
        """Full and wide, for whoever has only stubble below it."""
        def part(x, y, z):
            side = abs(x + 0.5)
            if self.b.rounded(x, y, 0, 0, 3.7 if z >= 50 else 0.1, 4.0, 2.6) or z == 51 and side < 1:
                return 0
            size = 4.4 - max(0, 51 - z) * 0.8
            low = z < 53 or side > 2.2 and z == 53
            return self.pick(self.hair) if low and self.b.rounded(x, y, 0, 0.6, size, size + 0.5, 2.4) else 0
        return part

    def balaclava(self, cloth, seam):
        """Knitted, with one opening for both eyes, where one sees brows and the bridge of the nose."""
        own = self.bare()

        def head(x, y, z):
            side = abs(x + 0.5)
            if z < 50:
                return self.pick(cloth) if self.b.rounded(x, y, 0, -0.4, 2.6, 2.6, 2) else 0
            if y >= 4:
                return 0 if not (y == 4 and side < 1 and z in (53, 54)) else self.skin[0] if z == 54 else self.pick(cloth)
            if not self.b.rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
                return 0
            if y >= 2 and side < 3.4 and 54 <= z < 57:
                return own(x, y, z)
            if y >= 2 and side < 3.4 and z in (53, 57):
                return seam                                           # its hem
            return self.pick(cloth)
        return head

    def bandana(self, cloth, edge):
        """Over nose and mouth, down to a point on the chest, and tied behind."""
        def part(x, y, z):
            side = abs(x + 0.5)
            if y < -3:
                return self.pick(cloth) if y >= -6 and side < 1.6 and 51 <= z < 54 - (y == -6) else 0
            if y >= 1 and z < 50:
                point = 3.4 - (50 - z) * 0.9
                return (edge if side > point - 1 else self.pick(cloth)) if y == 4 and side < point else 0
            out = self.b.rounded(x, y, 0, 0.3, 4.7, 5.2, 2.5) and not self.b.rounded(x, y, 0, 0, 3.7, 4.0, 2.6)
            if not out or not 50 <= z < 55 or z == 54 and (y < 3 and side > 3.4 and y < 0):
                return 0
            if z == 54:
                return edge
            return self.pick(cloth[:1] if (z + int(side)) % 3 == 0 else cloth)
        return part

    def knit_cap(self, wool, rim):
        """Rolled up over the brows, and a little slack at the top."""
        def part(x, y, z):
            if z < 60 and self.b.rounded(x, y, 0, 0, 3.7, 4.0, 2.6):
                return 0
            size = 4.8 - max(0, z - 59) * 0.7
            low = 57 if y > 1 else 55
            if z < low or not self.b.rounded(x, y, 0, -0.2, size, size + 0.3, 2.4):
                return 0
            return rim[(x + y) % 2] if z < low + 2 else wool[(x * 3 + y + z) % len(wool)]
        return part
