"""What armours the upper arms, the hips and the thighs: two pairs of sleeves and two skirts, which fit whatever somebody
wears on the body, and whoever has the body of ../bandit/make.py. Forearms and shins stay without.

Each piece has the name of its item. The ones on the left and the right are on the limb of that side and go with it.
What lies on the tiles is in armour/make.py, in the same colours."""
CLOTH, SEAM, WEB, PLATE, EDGE = ((72, 76, 66), (65, 69, 60), (79, 83, 72)), (47, 50, 43), ((58, 60, 50), (52, 54, 45)), (
    (86, 90, 80), (80, 84, 74), (92, 96, 86)), (56, 60, 52)
BUCKLE = (36, 38, 38)
ARM, LEG = 9.5, 3.6                                                   # how far from the middle each limb is
SIDES = (("left", -1), ("right", 1))


class LimbArmour:
    def __init__(self, b, coat=None):
        """coat(z): how far what is worn over the thighs goes to a side and ahead, if the skirt has to go over it."""
        self.b, self.coat = b, coat
        several = lambda colours: [b.ink(*c) for c in colours]
        self.cloth, self.web, self.plate = several(CLOTH), several(WEB), several(PLATE)
        self.seam, self.edge, self.buckle = b.ink(*SEAM), b.ink(*EDGE), b.ink(*BUCKLE)

    def sleeve(self, way, plates):
        """Padded, down to above the elbow. Nothing is on the inside, where the body is."""
        b, c = self.b, ARM * way

        def what(x, y, z):
            out = (x + 0.5 - c) * way                                 # away from the body
            if out < -2.5:
                return 0
            fits = lambda more: b.rounded(x, y, c, 0, 2.5 + more, 2.7 + more)
            if plates and out > -1.5 and 42 <= z < 51:
                # Two plates, the upper one over the lower one.
                upper = z >= 46
                size = (2.0 if upper else 1.5) - max(0, z - 48) * 0.9
                under = z < 49 and fits(1.0)
                if fits(size) and not under:
                    return self.edge if z in (42, 46) else b.pick(self.plate)
            if z == 49:
                return b.pick(self.cloth) if fits(0.1) else 0
            if not 39 <= z < 49 or not fits(1.0) or fits(0):
                return 0
            if z in (40, 41) and out > 0:
                return self.buckle if abs(y + 0.5) < 1 else b.pick(self.web)
            return self.seam if z in (39, 44, 47) else b.pick(self.cloth)

        low, high = sorted((int(c - 5.5 * way), int(c + 5.5 * way)))
        return b.Part(f"{'heavy' if plates else 'soft'}_sleeves_{'right' if way > 0 else 'left'}", (low, -5, 38), (high + 1, 5, 52),
                      (round(c), 0, 47), f"arm_{'right' if way > 0 else 'left'}").fill(what)

    def thigh(self, way, plates):
        """A panel around the outside of the thigh, from the belt to the middle of it, open on the inside."""
        b, c = self.b, LEG * way

        def what(x, y, z):
            side = (x + 0.5) * way
            if self.coat:
                wide, deep = self.coat(z)
                fits = lambda more: b.rounded(x, y, 0, 0, wide + more, deep + more)
            else:
                r = 3.1 + (z - 15) * 0.05
                fits = lambda more: b.rounded(x, y, c, 0, r + more, r + 0.4 + more)
            # Shorter behind, and cut off towards the middle, where the flap is.
            low = 19 if y >= -1 else 21
            if not low <= z < 29 or side < (2 if y > 0 else 1) + (29 - z) * 0.1 or z == 28 and y > 1:
                return 0
            if plates and 20 <= z < 27 and y >= -2 and side > 3 and fits(2.0) and not fits(1.0):
                return self.edge if z in (20, 23, 26) else b.pick(self.plate)
            if not fits(1.0) or fits(0):
                return 0
            return self.seam if z in (low, 24) else b.pick(self.cloth)

        reach = 13 if self.coat else 11
        low, high = sorted((0, reach * way))
        return b.Part(f"{'heavy' if plates else 'soft'}_skirt_{'right' if way > 0 else 'left'}", (low, -10, 18), (high, 11, 30),
                      (round(c), 0, 28), f"leg_{'right' if way > 0 else 'left'}").fill(what)

    def flap(self, plates, parent):
        """The belt, and what hangs from it in the middle."""
        b = self.b

        def what(x, y, z):
            side = abs(x + 0.5)
            if 29 <= z < 31 and b.rounded(x, y, 0, 0, 7.5, 5.0) and not b.rounded(x, y, 0, 0, 6.3, 4.0):
                return self.buckle if y > 0 and side < 1 else b.pick(self.web)
            wide = 3.2 - max(0, 23 - z) * 0.5
            if not 20 <= z < 29 or side > wide:
                return 0
            if y == 5 and not (plates and z == 20):
                return self.seam if z in (20, 25) or side > wide - 0.6 else b.pick(self.cloth)
            if plates and y == 6 and 21 <= z < 28 and side < wide - 0.4:
                return self.edge if z in (21, 27) else b.pick(self.plate)
            return 0

        return b.Part(f"{'heavy' if plates else 'soft'}_skirt", (-9, -6, 19), (9, 8, 32), (0, 0, 28), parent).fill(what)

    def sleeves(self, plates):
        return [self.sleeve(way, plates) for _, way in SIDES]

    def skirt(self, plates, belt=None):
        return [self.thigh(way, plates) for _, way in SIDES] + ([self.flap(plates, belt)] if belt else [])
