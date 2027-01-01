"""What the makers of the bosses share: the body of a huge man, all of it muscle, with a head that
looks small on it. He is 84 voxels tall. How large one of them is goes by the size of a voxel in
his npc's file.

Everything is as in posing.py. What he wears is up to whoever paints him."""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))
import posing
from posing import Limb, Tracks, turned

HIP, KNEE, SIDE = 40, 20, 7                                           # SIDE: from the middle to each leg
SHOULDER, ELBOW, GRIP = (17, 0, 65), 50, 33
ANKLE = 6                                                             # for whoever has them
FACE = 2                                                              # so far ahead his head is
SOLE = [(x, y, 0) for x in (-4.5, 4.5) for y in (-5.5, 9.5)]

# How wide his body is to each side, and how far it goes ahead and back, by the height.
WIDE = ((38, 9.5), (44, 9.2), (50, 10.4), (57, 14), (63, 15), (67, 13), (70, 8), (74, 4.6))
AHEAD = ((38, 6), (46, 5.8), (54, 7), (59, 9), (64, 8.6), (68, 6), (74, 4.4))
BACK = ((38, 7), (46, 5.8), (57, 7.6), (64, 8.8), (69, 7.4), (74, 4.4))
UPPER = ((49, 4.0), (54, 5.0), (58, 5.4), (61, 5.0), (65, 6.2), (69, 4.6), (71, 2.5))
FORE = ((36, 3.4), (40, 3.9), (46, 5.1), (50, 4.6), (53, 3.6))
THIGH = ((20, 5.0), (26, 5.6), (34, 6.9), (42, 6.6))
SHIN = ((8, 4.0), (11, 4.1), (15, 5.2), (19, 4.9), (23, 4.8))


def by(table, z):
    return float(np.interp(z + 0.5, *zip(*table)))


def in_torso(x, y, z, more=0.0):
    """How far out it is: less than 1 is inside. `more` makes him thicker."""
    deep = by(AHEAD if y >= 0 else BACK, z) + more
    return abs((x + 0.5) / (by(WIDE, z) + more)) ** 2.5 + abs((y + 0.5) / deep) ** 2.5


def is_line(x, y, z):
    """Where one muscle ends and the next begins, on his bare body."""
    side = abs(x + 0.5)
    if y >= 0:
        chest = 55.5 + (side / 14) ** 2 * 2
        belly = side < 5.2 and z < 55 and (z in (44, 48, 52) or 4.4 < side)
        return side < 0.9 and 42 <= z < 66 or abs(z + 0.5 - chest) < 0.8 or belly
    return side < 1 and z < 70 or (abs(side - 5 - (z - 57) * 0.35) < 0.6 and 55 <= z < 67)


class Giant:
    def __init__(self, seed, ankles=False):
        """ankles: his feet turn, as those of `posing.Walker` do."""
        self.b, self.ankles = posing.bandit(seed), ankles
        self.walker = posing.Biped(self.b, SIDE, HIP, KNEE, SOLE)
        if ankles:
            self.walker = posing.Walker(self.b, SIDE, HIP, KNEE, ANKLE, 5.5, 7.5, 4.5, 9)
        c, _, top = SHOULDER
        self.arms = {n: Limb(f"arm_{n}", f"forearm_{n}", (c * w, 0, top), (c * w, 0, ELBOW), (c * w, 0, GRIP), (0, -1, 0))
                     for n, w in (("left", -1), ("right", 1))}

    def torso(self, paint):
        """paint(x, y, z, is_line): the colour of what is there."""
        def what(x, y, z):
            return paint(x, y, z, is_line(x, y, z)) if in_torso(x, y, z) <= 1 else 0
        return self.b.Part("torso", (-16, -10, 38), (16, 10, 73), (0, 0, HIP), points={"feet": (0, 0, 0)}).fill(what)

    def limbs(self, arm, leg):
        """arm(z, out, x, y) and leg(z, out, x, y) paint them; out is how far from its middle a
        voxel is, from 0 to 1. fists and boots are asked for as z below 37 and 9."""
        b, out = self.b, []
        for n, way in (("left", -1), ("right", 1)):
            c = SHOULDER[0] * way

            def upper(x, y, z):
                r = by(UPPER, z)
                far = np.hypot((x + 0.5 - c) / r, (y + 0.5) / (r * 1.08))
                return arm(z, far, x + 0.5 - c, y + 0.5) if far <= 1 else 0

            def fore(x, y, z):
                dx, dy = x + 0.5 - c, y + 0.5
                if z < 37:                                            # a fist, closed around what he holds
                    inside = abs(dx) <= 3.6 and abs(dy) <= 3.9 and abs(z + 0.5 - GRIP) <= 4
                    return arm(z, 1, dx * way, dy) if inside else 0
                r = by(FORE, z)
                far = np.hypot(dx / r, dy / r)
                return arm(z, far, dx, dy) if far <= 1 else 0

            out += [b.Part(f"arm_{n}", (c - 7, -7, ELBOW), (c + 7, 7, 71), (c, 0, SHOULDER[2]), "torso").fill(upper),
                    b.Part(f"forearm_{n}", (c - 6, -6, GRIP - 4), (c + 6, 6, ELBOW + 3), (c, 0, ELBOW), f"arm_{n}").fill(fore)]
        for n, way in (("left", -1), ("right", 1)):
            c = SIDE * way

            def thigh(x, y, z):
                r = by(THIGH, z)
                far = np.hypot((x + 0.5 - c) / r, (y + 0.5) / (r * 1.1))
                return leg(z, far, x + 0.5 - c, y + 0.5) if far <= 1 else 0

            def shin(x, y, z):
                dx, dy = x + 0.5 - c, y + 0.5
                if z < 9:
                    inside = abs(dx) <= 4.5 and -5.5 <= dy <= (9.5 - max(0, z - 3) * 0.6 if z < 6 else 5)
                    return leg(z, 1, dx, dy) if inside else 0
                r = by(SHIN, z)
                far = np.hypot(dx / r, (dy + 0.4) / r)
                return leg(z, far, dx, dy) if far <= 1 else 0

            out += [b.Part(f"leg_{n}", (c - 7, -8, KNEE), (c + 7, 8, HIP + 2), (c, 0, HIP), "torso").fill(thigh),
                    b.Part(f"shin_{n}", (c - 6, -6, 0), (c + 6, 10, KNEE + 3), (c, 0, KNEE), f"leg_{n}").fill(shin)]
        return posing.with_feet(b, out, ANKLE) if self.ankles else out

    def sleeves(self, paint):
        """What armours the upper arms. paint(off, out, y, z): off is how far outside the arm a place is, out how far
        from its middle away from the body. Nothing is on the inside, where the body is."""
        def side(n, way):
            c = SHOULDER[0] * way

            def what(x, y, z):
                out, r = (x + 0.5 - c) * way, by(UPPER, z)
                off = np.hypot(out, (y + 0.5) / 1.08) - r
                return paint(off, out, y + 0.5, z) if off > 0 and out > -3 else 0
            return self.b.Part(f"sleeve_{n}", (c - 11, -11, ELBOW), (c + 11, 11, 78), (c, 0, SHOULDER[2]), f"arm_{n}").fill(what)
        return [side("left", -1), side("right", 1)]

    def skirts(self, paint):
        """The same for the thighs, with sides from the middle of the body on."""
        def side(n, way):
            c = SIDE * way

            def what(x, y, z):
                out = (x + 0.5 - c) * way
                off = np.hypot(out, (y + 0.5) / 1.1) - by(THIGH, z)
                return paint(off, out, y + 0.5, z) if off > 0 and out > -5 else 0
            return self.b.Part(f"skirt_{n}", (c - 12, -14, KNEE), (c + 12, 14, HIP + 3), (c, 0, HIP), f"leg_{n}").fill(what)
        return [side("left", -1), side("right", 1)]

    def head(self, paint):
        """paint(side, y, z, x): side from his nose on, y from the middle of the head."""
        def what(x, y, z):
            y -= FACE
            side = abs(x + 0.5)
            if z < 73:
                return paint(side, y, z, x) if np.hypot((x + 0.5) / 4.8, (y + 1) / 4.6) <= 1 else 0
            if y == 5 and 77 <= z < 79 and side < 1:                  # the nose
                return paint(side, y, z, x)
            if 4.4 < side < 5.4 and -1 <= y < 1 and 76 <= z < 80:     # the ears
                return paint(side, y, z, x)
            r = 4.6 - max(0, z - 81) * 0.9 - max(0, 74 - z) * 0.4
            return paint(side, y, z, x) if self.b.rounded(x, y, 0, 0, r, r + 0.6, 2.6) else 0
        return self.b.Part("head", (-6, -5, 69), (6, 9, 84), (0, FACE - 1, 72), "torso").fill(what)

    def reaches(self, body, fists):
        """The turns of the arms whose fists go there, as seen from the torso."""
        turns = {}
        for name, (fist, out) in fists.items():
            turns |= self.arms[name].reach(body, body.at(fist), body.turn @ np.array(out, float))[0]
        return turns

    def gait(self, clip, voxels, carries, lands, lift, kick, hip, lean, roll, twist, bob, rest, tips=(12, 30)):
        """voxels: how far two steps go. carries: how much of the time a foot is on the floor.
        tips: how far its toes are up as it lands, and down as it leaves, if it has ankles.
        rest(body, swing, beat) gives the turns of everything else."""
        b, tracks = self.b, Tracks()
        for i in range(b.POSES + 1):
            at = i / b.POSES
            feet = {}
            for name, own in (("left", at), ("right", at + 0.5)):
                if self.ankles:
                    y, z, up = self.walker.step(own % 1, voxels, carries, voxels * carries / 2 + lands, lift, *tips)
                    feet[name] = (SIDE * (-1 if name == "left" else 1), y, z, up)
                    continue
                y, z, on = b.foot(own % 1, voxels, carries, voxels * carries / 2 + lands, lift, kick)
                feet[name] = (SIDE * (-1 if name == "left" else 1), y, z, on)
            mid = np.cos(2 * np.pi * (at - carries / 2))              # 1 when he stands on the left foot
            swing = np.cos(2 * np.pi * at)                            # 1 when the left foot lands
            beat = np.cos(4 * np.pi * (at - carries / 2))
            self.walker.pose(tracks, at, (lean - beat, -roll * mid, twist * swing), (-1.6 * mid, 0, hip - HIP + bob * beat),
                             feet, lambda body: rest(body, swing, beat))
        return b.clip(clip, tracks.turns, tracks.moves, True)


def held(made, part, moves):
    """What he holds is moved as well as turned."""
    seconds = made["duration"]
    for track in made["tracks"]:
        if track["part"] == part:
            track["moves"] = [[round(at * seconds, 4), [round(float(n), 3) for n in v]] for at, v in moves]
    return made
