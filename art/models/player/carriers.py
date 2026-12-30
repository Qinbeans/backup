"""What carries plates and pouches, on the player's body: as in art/models/armour, whose models lie on the tiles, and in the
same colours. Each part has the name of its item."""


def carriers(b):
    ink, pick, rounded, Part = b.ink, b.pick, b.rounded, b.Part
    shades = lambda r, g, c: [ink(r, g, c), ink(r - 7, g - 7, c - 6), ink(r + 7, g + 7, c + 6)]
    olive, web = shades(92, 96, 66), [ink(72, 76, 46), ink(66, 70, 41)]
    grey, dim = shades(64, 68, 70), [ink(44, 48, 50), ink(38, 42, 44)]
    tan, brown = shades(118, 102, 68), [ink(96, 80, 46), ink(88, 72, 40)]
    dark, buckle = ink(26, 28, 28), ink(44, 46, 46)
    inside = lambda x, y: rounded(x, y, 0, 0, 6.2, 3.95)

    def shoulders(side, y, z, wide=(2.4, 5.0)):
        return 46 <= z < 49 and wide[0] < side < wide[1] and -5 <= y < 5 and not (z < 48 and abs(y + 0.5) < 4)

    def panel(side, y, z, wide):
        return 32 <= z < 47 and (4 <= y < 5 or -5 <= y < -4) and side < wide - max(0, z - 42) * 0.5

    def slick_carrier(x, y, z):
        """Two plates, two straps and a band."""
        side = abs(x + 0.5)
        if shoulders(side, y, z):
            return buckle if y == 3 else pick(dim)
        if inside(x, y):
            return 0
        if panel(side, y, z, 5.4):
            return dark if side > 4.6 - max(0, z - 42) * 0.5 else pick(grey)
        return pick(dim) if 34 <= z < 37 and rounded(x, y, 0, 0, 7.2, 5.0) else 0

    def assault_carrier(x, y, z):
        """Soft all around, with plates over it, and four pouches in front."""
        side = abs(x + 0.5)
        if shoulders(side, y, z, (2.4, 5.4)):
            return dark if y == 3 else pick(web)
        if inside(x, y):
            return 0
        if 32 <= z < 38 and 6 <= y < 8 and side < 6 and int(x + 6) % 3:
            return dark if z == 36 else pick(web if z > 36 else olive)
        if panel(side, y, z, 6) or 32 <= z < 47 and (y == 5 or y == -6) and side < 5.4 - max(0, z - 42) * 0.5:
            return pick(web) if z in (39, 42) and side < 5 else pick(olive)
        return (pick(web) if z in (34, 38) else pick(olive)) if 32 <= z < 42 and rounded(x, y, 0, 0, 7.9, 5.4) else 0

    def chest_rig(x, y, z):
        """Four pouches on straps that cross behind."""
        side = abs(x + 0.5)
        if shoulders(side, y, z, (2.8, 4.6)):
            return pick(brown)
        if inside(x, y):
            return 0
        if y >= 4 and 34 <= z < 42 and side < 6.6:
            if y < 5:
                return pick(brown)
            return 0 if y >= 7 or int(x + 9) % 4 == 0 and side < 6 else dark if z == 39 else pick(brown if z > 39 else tan)
        if y == 4 and 42 <= z < 47 and 2.8 < side < 4.6:
            return buckle if z == 43 else pick(brown)
        if y == -5 and 36 <= z < 47 and abs(side - abs(z - 41) * 0.7) < 1.0:
            return pick(brown)
        return pick(brown) if 36 <= z < 38 and rounded(x, y, 0, 0, 7.2, 5.0) else 0

    return [Part(one.__name__, (-9, -7, 31), (9, 9, 50), (0, 0, 31), "torso").fill(one) for one in (
        slick_carrier, assault_carrier, chest_rig)]
