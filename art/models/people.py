"""How people stand and move who have the body of ../bandit/make.py: bandits, raiders and hunters.

Each side has a bearing of its own, but all of them have weight: they stand on one leg more than on the other and
change it, look around with the head first and the shoulders after it, and swing from the hips when they walk. A gun
is carried low, and comes up on purpose.

Voxels, axes and turns are as in posing.py."""
from dataclasses import dataclass

import posing

HIP, KNEE, ANKLE, SIDE = 28, 14, 4, 4
VOXEL = 0.03
# How much longer the steps of a sprint are than those of a run, as in the rules (enemies/tactics.rs).
LONGER = 1.35


@dataclass
class Bearing:
    """lean: how far ahead the body is bent while standing, walking and running, in degrees.
    wide: how far each foot is from the middle, and how far ahead the left one is, and the right one behind.
    soft: how much lower the hips are than with straight legs.
    weight: how far the hips go over the leg that carries them.
    walk: how high the hips are, how much that changes, how far they go to a side, tip and turn, how high a foot is
    lifted, and how far each is from the middle. run: the same.
    looks: where the head goes while standing, by the part of the time: up, to a side, and how much of that
    the shoulders do. seconds: how long that takes.
    far: how many metres two steps of a run are, the part of them that a foot is down, and how far ahead it comes down."""
    lean: tuple
    wide: tuple
    soft: float
    weight: float
    walk: tuple
    run: tuple
    looks: tuple
    seconds: float
    far: tuple = (1.70, 0.36, 9.0)


# Loose: he leans on one hip, rolls his shoulders, and looks wherever he likes.
CARELESS = Bearing(
    lean=(1, 0, -10), wide=(5.0, 1.0), soft=0.25, weight=1.8,
    walk=(26.7, 0.6, 1.5, 2.6, 9, 1.4, 4.2), run=(26.0, 0.9, 0.8, 2.0, 10, 4.5, 3.6),
    looks=((0, 0, 0, 0), (0.10, 3, 34, 0.35), (0.24, 3, 34, 0.35), (0.31, -9, 6, 0), (0.42, -9, 6, 0), (0.48, 9, -10, 0.2),
           (0.56, 9, -10, 0.2), (0.64, 0, -38, 0.35), (0.80, -2, -34, 0.35), (0.90, 0, 0, 0), (1, 0, 0, 0)),
    seconds=9.0,
)
# Square: he hardly sways, and looks from one side to the other as he was taught to.
DRILLED = Bearing(
    lean=(-3, -5, -12), wide=(5.2, 1.6), soft=0.3, weight=0.7,
    walk=(26.5, 0.45, 0.8, 1.0, 4, 1.4, 3.8), run=(25.9, 0.8, 0.5, 1.0, 6, 4.5, 3.6),
    looks=((0, 0, 0, 0), (0.08, 0, 40, 0.4), (0.26, 0, 40, 0.4), (0.38, 0, 0, 0), (0.50, 0, 0, 0), (0.60, 0, -40, 0.4),
           (0.78, 0, -40, 0.4), (0.90, 0, 0, 0), (1, 0, 0, 0)),
    seconds=8.0,
)
# Low and calm: his knees give, and his head goes round slowly, all the way.
CALM = Bearing(
    lean=(-6, -10, -15), wide=(4.8, 3.6), soft=1.0, weight=0.9,
    walk=(25.8, 0.35, 0.9, 1.0, 4, 1.8, 3.8), run=(25.4, 0.7, 0.5, 1.0, 6, 4.5, 3.6),
    looks=((0, 0, 0, 0), (0.18, -3, 46, 0.4), (0.34, -3, 46, 0.4), (0.68, -3, -46, 0.4), (0.82, -3, -46, 0.4), (1, 0, 0, 0)),
    seconds=11.0,
)


def still(v):
    return [(0, v)]


class People:
    def __init__(self, b, bearing):
        self.b, self.how = b, bearing
        self.walker = posing.Walker(b, SIDE, HIP, KNEE, ANKLE, 3.4, 4.6, 3)

    def feet(self, ahead=None, wide=None):
        """Both of them on the floor, the left one before the right one."""
        side, far = self.how.wide
        side, far = wide or side, far if ahead is None else ahead
        return {"foot_left": still((-side, far, 0)), "foot_right": still((side, -far, 0))}

    def posed(self, seconds, body, arms, loop=False, poses=None):
        """body: as for `Biped.posed`. arms: tracks as for `clip`, with keys of their own."""
        made = self.walker.posed(seconds, body, loop, poses)
        own = self.b.clip(seconds, arms)["tracks"]
        tracks = [t for t in made["tracks"] if t["part"] not in arms] + [t for t in own if t["part"] in arms]
        return {**made, "tracks": sorted(tracks, key=lambda t: t["part"])}

    def standing(self):
        """What body, head and feet do. The hips are over one leg, and later over the other."""
        lean, by = self.how.lean[0], self.how.weight
        turns, heads = [], []
        for at, up, side, share in self.how.looks:
            turns.append((at, (0, 0, side * share)))
            heads.append((at, (up - lean * 0.8, 0, side * (1 - share))))
        # The shoulders begin after the head, and end after it.
        turns = [(min(1, at + 0.025) if 0 < at < 1 else at, turn) for at, turn in turns]
        times = [0, 0.13, 0.28, 0.40, 0.52, 0.64, 0.76, 0.88, 1]
        weight = [1, 1, 1, 1, -1, -1, -1, -1, 1]
        poses = []
        for i, (at, over) in enumerate(zip(times, weight)):
            chest = 1.2 if i % 2 else 0                               # a breath
            turn = posing.between(turns, at)
            poses.append((at, (lean + chest, over * by * 1.5, turn[2])))
        moves = [(at, (-over * by, 0, -self.how.soft + (0.12 if i % 2 else 0))) for i, (at, over) in enumerate(zip(times, weight))]
        return {"torso": poses, "move": moves, "head": heads, **self.feet()}

    def gaits(self, swings):
        """swings: for walking, for running and for a sprint, a function that gives the arms by where the feet are."""
        def gait(told, lean, own, metres, carries, ahead, strikes, leaves, late):
            hip, bob, sway, roll, twist, lift, apart = told

            def rest(swing, beat):
                # He keeps his eyes on where he goes.
                return {"head": (-lean * 0.85 + 0.6 * beat, 0, twist * swing), **own(swing)}
            return self.walker.gait(metres / VOXEL, carries, ahead, lift, hip, bob, lean, sway, roll, twist, apart, rest, strikes, leaves, late)
        _, walks, runs = self.how.lean
        metres, carries, ahead = self.how.far
        hip, bob, sway, roll, twist, lift, apart = self.how.run
        # Head down, lower, and with steps as much longer as the rules have it.
        low = (hip - 0.9, bob, sway, roll, twist + 3, lift + 2, apart)
        return (gait(self.how.walk, walks, swings[0], 1.10, 0.60, 11.5, 18, 38, 0),
                gait(self.how.run, runs, swings[1], *self.how.far, 6, 48, 0.13),
                gait(low, runs - 13, swings[-1], metres * LONGER, carries * 0.78, ahead + 1.5, 2, 56, 0.13))


def unarmed(b, die):
    """A bandit, with a wrench or a pistol in his right hand."""
    he = People(b, CARELESS)
    def swung(left, right):
        """For each arm: how far it is ahead, how much it swings, out to its side, and the same of the elbow."""
        def rest(swing):
            out = {}
            for side, by, way, (mean, most, off, elbow, more) in (("left", -swing, 1, left), ("right", swing, -1, right)):
                out[f"arm_{side}"] = (mean + most * by, off * way, 0)
                out[f"forearm_{side}"] = (elbow + more * by, 0, 0)
            return out
        return rest
    walk, run, _ = he.gaits((swung((0, 21, 10, 18, 9), (4, 13, 9, 26, 6)), swung((8, 38, 11, 74, 16), (34, 24, 11, 76, 12))))
    # What he holds lies on his shoulder. He takes it down once, weighs it in his hand, and puts it back.
    up, down = ((26, -9, 0), (128, 0, 0)), ((12, -9, 0), (38, 0, 0))
    raised = [(0, up), (0.30, up), (0.37, down), (0.44, ((18, -9, 0), (52, 0, 0))), (0.51, down), (0.57, up), (1, up)]
    stand = he.posed(he.how.seconds, he.standing(), {
        # The other hand is at his belt.
        "arm_left": [(0, (-22, 30, 0)), (0.5, (-19, 28, 0)), (1, (-22, 30, 0))], "forearm_left": [(0, (66, 0, -34))],
        "arm_right": [(at, one) for at, (one, _) in raised], "forearm_right": [(at, two) for at, (_, two) in raised],
    }, True, 48)
    startled = he.posed(0.5, {
        "torso": [(0, (1, 0, 0)), (0.3, (7, 0, -10)), (1, (-9, 0, -4))], "move": [(0, (0, 0, 0)), (0.3, (0, -1.5, 0)), (1, (0, 0, -0.8))],
        "head": [(0, (0, 0, 0)), (0.3, (2, 0, 10)), (1, (8, 0, 4))],
        "foot_left": [(0, (-5.2, 1.5, 0)), (0.4, (-5.2, 1.5, 0)), (1, (-5.2, 5, 0))], "foot_right": still((5.2, -2.5, 0)),
    }, {
        "arm_left": [(0, (-22, 30, 0)), (0.3, (14, 26, 0)), (1, (22, 14, 0))], "forearm_left": [(0, (66, 0, -34)), (0.4, (56, 0, 0)), (1, (48, 0, 0))],
        "arm_right": [(0, up[0]), (0.3, (24, -18, 0)), (1, (56, -10, 0))], "forearm_right": [(0, up[1]), (1, (52, 0, 0))],
    })
    # He draws back with the whole body, and steps into the blow.
    wind_up = he.posed(0.65, {
        "torso": [(0, (-8, 0, 0)), (0.55, (9, 0, -28)), (1, (11, 0, -34))], "move": [(0, (0, 0, -0.8)), (0.55, (0, -2.5, -0.8)), (1, (0, -3, -1))],
        "head": [(0, (7, 0, 0)), (0.55, (-6, 0, 26)), (1, (-7, 0, 32))],
        "foot_left": [(0, (-5, 5, 0)), (0.3, (-5, 6.5, 0)), (1, (-5, 7, 0))], "foot_right": still((5.4, -5, 0)),
    }, {
        "arm_right": [(0, (56, -10, 0)), (0.55, (156, -14, 0)), (1, (168, -16, 0))], "forearm_right": [(0, (52, 0, 0)), (0.55, (44, 0, 0)), (1, (58, 0, 0))],
        "arm_left": [(0, (22, 14, 0)), (0.55, (52, 14, 0)), (1, (58, 14, 0))], "forearm_left": [(0, (48, 0, 0)), (1, (40, 0, 0))],
    })
    swing = he.posed(0.75, {
        "torso": [(0, (11, 0, -34)), (0.12, (-26, 0, 24)), (0.4, (-30, 0, 28)), (1, (-10, 0, 0))],
        "move": [(0, (0, -3, -1)), (0.12, (0, 5, -2.6)), (0.4, (0, 5, -3)), (1, (0, 1, -0.8))],
        "head": [(0, (-7, 0, 32)), (0.12, (18, 0, -18)), (0.4, (20, 0, -18)), (1, (8, 0, 0))],
        "foot_left": [(0, (-5, 7, 0)), (0.12, (-5, 12, 0)), (0.6, (-5, 12, 0)), (1, (-5, 6, 0))], "foot_right": still((5.4, -5, 0)),
    }, {
        "arm_right": [(0, (168, -16, 0)), (0.12, (38, 12, 0)), (0.4, (20, 16, 0)), (1, (56, -10, 0))], "forearm_right": [(0, (58, 0, 0)), (0.12, (8, 0, 0)), (0.4, (12, 0, 0)), (1, (52, 0, 0))],
        "arm_left": [(0, (58, 14, 0)), (0.12, (-20, 20, 0)), (0.4, (-24, 18, 0)), (1, (22, 14, 0))], "forearm_left": [(0, (40, 0, 0)), (0.12, (30, 0, 0)), (1, (48, 0, 0))],
    })
    # With a pistol: side on, the arm out straight, and the other one out of the way.
    ground = he.feet(6.5, 5.0)
    held = {"arm_right": (88, 0, -18), "forearm_right": (0, 0, 0)}
    free = {"arm_left": (-14, 20, 0), "forearm_left": (44, 0, -20)}
    aim = he.posed(0.7, {
        "torso": [(0, (-9, 0, 0)), (0.3, (-2, 0, 24)), (1, (-1, 0, 28))], "move": [(0, (0, 0, -0.5)), (1, (0, 1, -0.5))],
        "head": [(0, (8, 0, 0)), (0.3, (1, -4, -24)), (1, (0, -5, -28))], **ground,
    }, {
        "arm_right": [(0, (56, -10, 0)), (0.3, (96, 0, -14)), (0.45, (87, 0, -18)), (1, held["arm_right"])],
        "forearm_right": [(0, (52, 0, 0)), (0.3, (14, 0, 0)), (0.45, (0, 0, 0)), (1, (0, 0, 0))],
        "arm_left": [(0, (22, 14, 0)), (0.4, free["arm_left"])], "forearm_left": [(0, (48, 0, 0)), (0.4, free["forearm_left"])],
    })
    shoot = he.posed(0.8, {
        "torso": [(0, (4, 0, 32)), (0.2, (-1, 0, 28)), (0.7, (-1, 0, 28)), (1, (-7, 0, 6))], "move": [(0, (0, 0, -0.5)), (0.2, (0, 1, -0.5)), (1, (0, 0, -0.5))],
        "head": [(0, (-4, -5, -30)), (0.2, (0, -5, -28)), (0.7, (0, -5, -28)), (1, (6, 0, -6))], **ground,
    }, {
        "arm_right": [(0, (102, 0, -18)), (0.2, held["arm_right"]), (0.7, held["arm_right"]), (1, (58, -8, 0))],
        "forearm_right": [(0, (6, 0, 0)), (0.2, (0, 0, 0)), (0.7, (0, 0, 0)), (1, (48, 0, 0))],
        "arm_left": [(0, free["arm_left"]), (0.7, free["arm_left"]), (1, (14, 14, 0))], "forearm_left": [(0, free["forearm_left"]), (0.7, free["forearm_left"]), (1, (40, 0, 0))],
    })
    hurt = he.posed(0.14, struck(he), {
        # An arm goes up before his chest.
        "arm_left": [(0, (52, 6, 0)), (1, (22, 14, 0))], "forearm_left": [(0, (96, 0, -30)), (1, (48, 0, 0))],
        "arm_right": [(0, (-12, -30, 0)), (1, (24, -10, 0))], "forearm_right": [(0, (46, 0, 0)), (1, (40, 0, 0))],
    })
    # Both arms come up before his face.
    duck = he.posed(0.35, ducked(he), {
        "arm_left": [(0, (22, 14, 0)), (0.5, (62, 4, 0)), (1, (56, 4, 0))], "forearm_left": [(0, (48, 0, 0)), (0.5, (104, 0, -24)), (1, (100, 0, -24))],
        "arm_right": [(0, (24, -10, 0)), (0.5, (62, -6, 0)), (1, (58, -6, 0))], "forearm_right": [(0, (40, 0, 0)), (0.5, (92, 0, 16)), (1, (90, 0, 16))],
    })
    # What he holds slips out of his hand, and he catches it before his belt with the other one.
    fumble = he.posed(1.4, {
        "torso": [(0, (-8, 0, 0)), (0.18, (-26, 0, -14)), (0.34, (-34, 0, 8)), (0.55, (-24, 0, -6)), (0.8, (-14, 0, 0)), (1, (-10, 0, 0))],
        "move": [(0, (0, 0, -0.8)), (0.18, (1.2, 1.5, -3)), (0.34, (-1.4, 2.5, -4.5)), (0.55, (0.8, 1, -2.5)), (1, (0, 0, -0.8))],
        "head": [(0, (4, 0, 0)), (0.18, (-22, 0, 12)), (0.34, (-26, 0, -6)), (0.6, (-20, 0, 4)), (0.85, (6, 0, 0)), (1, (8, 0, 0))],
        "foot_left": [(0, (-5, 5, 0)), (0.3, (-6, 10, 0)), (1, (-5, 6, 0))], "foot_right": [(0, (5.4, -5, 0)), (0.5, (6, -3, 0)), (1, (5.4, -4, 0))],
    }, {
        "arm_right": [(0, (56, -10, 0)), (0.14, (74, 14, 0)), (0.26, (30, -20, 0)), (0.4, (52, 10, 0)), (0.55, (34, -4, 0)), (1, (56, -10, 0))],
        "forearm_right": [(0, (52, 0, 0)), (0.14, (30, 0, 0)), (0.26, (86, 0, 0)), (0.4, (48, 0, 0)), (0.55, (84, 0, 0)), (1, (52, 0, 0))],
        "arm_left": [(0, (22, 14, 0)), (0.2, (58, -10, 0)), (0.34, (26, 4, -20)), (0.55, (40, 0, -24)), (0.8, (40, 0, -24)), (1, (22, 14, 0))],
        "forearm_left": [(0, (48, 0, 0)), (0.2, (22, 0, 0)), (0.34, (80, 0, -30)), (0.55, (88, 0, -34)), (0.8, (88, 0, -34)), (1, (48, 0, 0))],
    })
    return dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=wind_up, swing=swing, aim=aim, shoot=shoot, hurt=hurt, duck=duck, fumble=fumble, die=die)


def ducked(he):
    """Down on his right knee in a moment, his head between his shoulders and his eyes ahead."""
    side, far = he.how.wide
    return {
        "torso": [(0, (he.how.lean[0], 0, 0)), (0.4, (-30, 0, -6)), (1, (-26, 0, -6))],
        "move": [(0, (0, 0, -0.8)), (0.4, (0, -2.5, -12.4)), (1, (0, -2.5, -12))],
        "head": [(0, (0, 0, 0)), (0.4, (6, 0, 6)), (1, (14, 0, 6))],
        "foot_left": [(0, (-side, far, 0)), (0.4, (-side, far + 4, 0)), (1, (-side, far + 4, 0))],
        # Its toes stay on the floor, behind the knee.
        "foot_right": [(0, (side, -far, 0, 0)), (0.4, (side + 0.5, -12.2, 0, -70)), (1, (side + 0.5, -12.2, 0, -70))],
    }


def struck(he):
    """A hit throws one shoulder back, and the head down to it. One foot catches him."""
    side, far = he.how.wide
    lean = he.how.lean[0]
    return {
        "torso": [(0, (8, -5, -20)), (1, (lean - 3, 0, 0))], "move": [(0, (0.8, -3, -2.0)), (1, (0, -1, -0.8))],
        "head": [(0, (-20, 6, 12)), (1, (2, 0, 0))],
        "foot_left": still((-side, far, 0)), "foot_right": [(0, (side + 0.5, -far - 5, 0)), (1, (side, -far - 2, 0))],
    }


def armed(b, bearing, arms, seen_from, die):
    """Somebody with a gun in both hands. `arms` and `seen_from` are those of the raider's file."""
    he = People(b, bearing)
    # Muzzle down and across him, both hands on it. The butt stays at his shoulder.
    low = (2.0, 8.0, 38.0, -28.0, 34.0)
    if bearing.looks is CALM.looks:
        low = (1.5, 8.0, 36.5, -20.0, 44.0)
    gaits = []
    for own, swing in zip(he.gaits((lambda _: {}, lambda _: {})), (1.2, 4, 6)):
        keys = []
        for i in range(13):
            by = posing.np.sin(4 * posing.np.pi * i / 12)
            x, y, z, up, left = low
            keys.append((i / 12, (x, y + swing * 0.12 * by, z - swing * 0.1 * by, up + swing * by, left)))
        moved = b.clip(1.0, arms(keys))["tracks"]
        kept = [t for t in own["tracks"] if "arm" not in t["part"]]
        gaits.append({**own, "tracks": sorted(kept + [t for t in moved if "arm" in t["part"] or "hand" in t["part"]], key=lambda t: t["part"])})
    walk, run, sprint = gaits
    # Once while he stands there he lifts it a little and looks down at it.
    near = (low[0], low[1], low[2] + 2.5, low[3] + 14, low[4] + 4)
    stand = he.posed(he.how.seconds, he.standing(), arms([(0, low), (0.40, low), (0.43, near), (0.50, near), (0.54, low), (1, low)], 2), True, 48)

    # Aiming, the left shoulder comes ahead, and the head and feet stay where they were.
    leans, head = (-8, 0, -22), (7, 7, 22)
    eye = seen_from(leans, (5.0, 9.5, 44.5))
    kicked = seen_from((-4, 0, -21), (5.0, 8.3, 45.2))
    kicked = (*kicked[:3], kicked[3] + 5, kicked[4])
    half = tuple((one + two) / 2 for one, two in zip(low, eye))
    ground, down = he.feet(7.0, 5.0), still((0, 0.5, -0.7))
    lean = he.how.lean[0]
    startled = he.posed(0.35, {
        "torso": [(0, (lean, 0, 0)), (0.4, (lean + 5, 0, -4)), (1, (-7, 0, -10))], "move": [(0, (0, 0, -0.1)), (1, (0, 0, -0.6))],
        "head": [(0, (2, 0, 0)), (1, (5, 0, 10))], **he.feet(),
    }, arms([(0, low), (0.3, low), (1, half)], 6))
    aim = he.posed(0.7, {
        "torso": [(0, (-7, 0, -10)), (0.35, leans), (1, leans)], "move": down, "head": [(0, (5, 0, 10)), (0.35, head), (1, head)], **ground,
    }, arms([(0, half), (0.35, eye), (1, eye)], 6))
    swing = he.posed(0.6, {"torso": still(leans), "move": down, "head": still(head), **ground}, arms([(0, eye)]))
    shoot = he.posed(0.8, {
        "torso": [(0, (-3, 0, -20)), (0.12, leans), (1, leans)], "move": [(0, (0, -0.4, -0.7)), (0.12, (0, 0.5, -0.7)), (1, (0, 0.5, -0.7))],
        "head": [(0, (4, 7, 20)), (0.12, head), (1, head)], **ground,
    }, arms([(0, kicked), (0.12, eye), (1, eye)], 4))
    # Whoever looks for somebody has it nearly up, and turns with it.
    turns = [(0, 0), (0.12, 24), (0.36, 24), (0.62, -26), (0.86, -26), (1, 0)]
    search = he.posed(6.0, {
        "torso": [(at, (-7, 0, side - 10)) for at, side in turns], "move": [(0, (0, 0, -0.6)), (0.36, (-0.8, 0, -0.6)), (0.75, (0.8, 0, -0.6)), (1, (0, 0, -0.6))],
        "head": [(at, (5, 0, 10 + side * 0.4)) for at, side in turns], **he.feet(6.0),
    }, arms([(0, half)]), True, 36)
    hurt = he.posed(0.14, struck(he), arms([(0, (low[0], low[1] - 1, low[2], low[3] - 14, low[4] + 8)), (1, low)], 3))
    # The gun stays before him, as he carries it.
    duck = he.posed(0.35, ducked(he), arms([(0, low), (1, low)], 4))
    # Aiming from there: the body as when he stands, over the same knee. He is halfway down as it begins.
    knee = ducked(he)
    legs = {name: still(knee[name][-1][1]) for name in ("foot_left", "foot_right")}
    kneel_aim = he.posed(0.7, {
        "torso": [(0, (-14, 0, -12)), (0.35, leans), (1, leans)], "move": [(0, (0, -2.5, -9.5)), (0.25, (0, -2.5, -12.2)), (1, (0, -2.5, -12))],
        "head": [(0, (8, 0, 10)), (0.35, head), (1, head)], **legs,
    }, arms([(0, half), (0.35, eye), (1, eye)], 6))
    kneel_shoot = he.posed(0.8, {
        "torso": [(0, (-3, 0, -20)), (0.12, leans), (1, leans)], "move": [(0, (0, -3.2, -12)), (0.12, (0, -2.5, -12)), (1, (0, -2.5, -12))],
        "head": [(0, (4, 7, 20)), (0.12, head), (1, head)], **legs,
    }, arms([(0, kicked), (0.12, eye), (1, eye)], 4))
    # It jams, or so he thinks: the muzzle drops, he looks down at it, and strikes it from below, twice.
    down_at = (low[0] + 0.5, low[1] + 1, low[2] + 1.5, low[3] - 4, low[4] - 4)
    struck_at = (*down_at[:2], down_at[2] + 1.6, down_at[3] + 9, down_at[4] - 8)
    knocks = [(0, half), (0.16, down_at), (0.30, down_at), (0.34, struck_at), (0.42, down_at), (0.52, down_at), (0.56, struck_at), (0.66, down_at), (0.8, down_at), (1, half)]
    fumble = he.posed(1.4, {
        "torso": [(0, (-7, 0, -10)), (0.16, (-15, 0, -4)), (0.34, (-19, 0, -7)), (0.42, (-15, 0, -4)), (0.56, (-19, 0, -7)), (0.8, (-14, 0, -4)), (1, (-7, 0, -10))],
        "move": [(0, (0, 0, -0.6)), (0.3, (0.8, 0, -1.6)), (0.7, (0.8, 0, -1.6)), (1, (0, 0, -0.6))],
        "head": [(0, (5, 0, 10)), (0.18, (-24, 0, 4)), (0.68, (-26, 0, 2)), (0.86, (4, 0, 8)), (1, (5, 0, 10))], **he.feet(6.0),
    }, arms(knocks, 6))
    return dict(stand=stand, walk=walk, run=run, startled=startled, wind_up=aim, swing=swing, aim=aim, shoot=shoot, search=search, hurt=hurt, duck=duck,
                sprint=sprint, kneel_aim=kneel_aim, kneel_shoot=kneel_shoot, fumble=fumble, die=die)
