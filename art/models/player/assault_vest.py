"""The vest of Solenya's assault troops, on the player's body: as in art/models/armour, and in the same colours."""


def assault_vest(b):
    ink, pick, rounded = b.ink, b.pick, b.rounded
    green, moss_web, moss = [ink(66, 86, 48), ink(59, 79, 42), ink(73, 93, 54)], [ink(52, 70, 36), ink(47, 64, 32)], ink(40, 54, 28)
    dark = ink(26, 28, 28)
    chest = lambda z: 6.3 + max(0, z - 34) * 0.10 - max(0, z - 46) * 0.9
    around = lambda x, y, z, more: rounded(x, y, 0, 0, chest(z) + more, 4.0 + more)

    def solenya_vest(x, y, z):
        """Thick all around, with a plate in front and behind, a collar, wide shoulders and three pouches."""
        side = abs(x + 0.5)
        if around(x, y, z, 0):
            return 0
        if z == 50:
            # The collar stands around the neck, open at the throat, and the shoulders are as high.
            collar = rounded(x, y, 0, 0, 5.3, 5.3, 2.4) and not rounded(x, y, 0, 0, 4.1, 4.4, 2.4)
            return moss if collar and not (y > 1 and side < 2) else pick(green) if 4 < side < 6 and -4 <= y < 4 else 0
        if z >= 46 and (2 < side or y < 0) and side < 6.4 and -5 <= y < 5:
            return dark if y == 3 and z > 47 else moss if side > 5.4 else pick(green)
        if 32 <= z < 38 and 7 <= y < 9 and side < 6 and int(x + 6) % 4:
            return 0 if y == 8 and z == 32 else dark if z == 36 else pick(moss_web if z > 36 else green)
        cut = max(0, z - 42) * 0.4
        if 32 <= z < 47 and (4 <= y < 6 or -6 <= y < -4) and side < 6.6 - cut:
            return moss if side > 5.6 - cut else pick(green)
        if 33 <= z < 46 and (y == 6 or y == -7) and side < 5.2 - cut:
            return moss if z in (33, 45) else pick(moss_web) if z in (39, 42) else pick(green)
        return (moss if z in (31, 36, 40) else pick(green)) if 31 <= z < 49 and around(x, y, z, 1.5 if z < 42 else 0.8) else 0

    return b.Part("solenya_vest", (-9, -7, 31), (9, 9, 51), (0, 0, 31), "torso").fill(solenya_vest)
