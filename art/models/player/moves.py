"""moves.py: how the player's body is seen to move by others, as clips for make.py.

The game puts two of them together: one says what the legs and the body do, and the other how the gun is held.
Lying down there is one for all of it. `src/render/friend/pose.rs` says when each is shown.

A clip of the legs is a second long and has two steps. The rules make a step every 1.5 m, which is a run, and
whoever sprints makes longer ones."""
import numpy as np

# From the middle of the body to the side, from the ground up, and back to front, in voxels of 3 cm.
HIP = 28
EYES = 55
# How high the eyes of somebody are who crouches, and who lies there: 1.1 and 0.35 m.
CROUCHED, LYING = 36.7, 11.7
# Whoever aims has the left shoulder ahead, and the head stays where it looks.
AIMS = (-7, 0, -22)
HEAD = (6, 7, 22)


def only(clip, names):
    return {**clip, "tracks": [t for t in clip["tracks"] if any(t["part"].startswith(n) for n in names)]}


def lower(clip):
    """What the legs and the body do, without the arms and the head."""
    return only(clip, ("torso", "leg", "shin"))


def upper(clip):
    return only(clip, ("torso", "head", "arm", "forearm", "hand"))


def gaits(b):
    arms = {"left": (0, 0, 0, 0, 0), "right": (0, 0, 0, 0, 0)}
    jog = b.gait(3.0, 0.30, 11.5, 5.0, 6.0, 25.8, 1.1, 0.43, -9, 0.6, 4, arms)
    sprint = b.gait(4.0, 0.24, 11.5, 6.0, 9.0, 25.2, 1.5, 0.43, -20, 0.5, 6, arms)
    creep = b.gait(1.5, 0.50, 12.0, 2.2, 1.2, 16.0, 0.4, 0.30, -32, 0.9, 3, arms)
    return dict(jog=lower(jog), sprint=lower(sprint), creep=lower(creep))


def stands(b):
    """The legs of somebody who does not move: upright, and crouched with one knee nearly on the floor."""
    def legs(hip, lean, feet):
        out = {"torso": [(0, (lean, 0, 0))]}
        for name, y, side in feet:
            thigh, shin = b.legs(hip, y, 0, True)
            out[f"leg_{name}"] = [(0, (thigh - lean, side, 0))]
            out[f"shin_{name}"] = [(0, (shin - thigh, 0, 0))]
        return b.clip(1.0, out, {"torso": [(0, (0, 0, hip - HIP))]}, True)
    upright = legs(27.2, -4, (("left", 5.0, 3), ("right", -4.0, -4)))
    crouched = legs(15.0, -27, (("left", 10.0, 6), ("right", -11.0, -8)))
    return dict(upright=lower(upright), crouched=lower(crouched))


def held(b, raider):
    """How a gun is held by somebody upright, the body turned as `AIMS` says."""
    at = lambda grip, up=0, left=0, body=AIMS: (lambda g: (*g[:3], g[3] + up, g[4] + left))(raider.seen_from(body, grip))
    hip, eye = at((4.5, 9.5, 39.0)), at((4.6, 9.5, 45.6))
    down = at((2.5, 8.0, 36.0), -38, 30)
    up = at((3.5, 8.0, 41.0), 34, 10)

    def clip(keys, seconds=1.0, steps=4, loose=None):
        """`loose`: where the left hand is instead of on the gun, by the part of the time."""
        tracks = raider.arms(keys, steps)
        if loose:
            own = {n: tracks[n] for n in ("arm_left", "forearm_left", "hand_left")}
            for name in own:
                tracks[name] = []
            gun = lambda t: [np.interp(t, [k[0] for k in keys], [k[1][i] for k in keys]) for i in range(5)]
            for i in range(13):
                t = i / 12
                held = raider.holding(gun(t))
                away = np.interp(t, [k[0] for k in loose], [k[1] for k in loose])
                place = np.array([np.interp(t, [k[0] for k in loose], [k[2][i] for k in loose]) for i in range(3)])
                there = raider.reach("left", place, None)
                for name in own:
                    a, c = np.array(held[name], float), np.array(there[name], float)
                    c = c + 360 * np.round((a - c) / 360)
                    tracks[name].append((t, tuple(np.round(a + (c - a) * away, 2))))
        made = b.clip(seconds, {"torso": [(0, AIMS)], "head": [(0, HEAD)], **tracks})
        return upper(made)

    belt, below = (-9.5, 4.0, 31.0), (-1.5, 11.5, 36.0)
    ahead = at((4.5, 16.0, 43.0), 0, 26)
    back = at((6.0, 4.5, 42.0), 10, 40)
    return dict(
        ready=clip([(0, hip)]), aimed=clip([(0, eye)]), lowered=clip([(0, down)]), raised=clip([(0, up)]),
        # The magazine comes out and goes to the belt, and another comes from there.
        load=clip([(0, hip), (0.15, up), (0.85, up), (1, hip)], loose=[
            (0, 0, below), (0.12, 1, below), (0.45, 1, belt), (0.55, 1, belt), (0.88, 1, below), (1, 0, below)]),
        look=clip([(0, hip), (0.2, up), (0.8, up), (1, hip)]),
        work=clip([(0, hip), (1, hip)], loose=[
            (0, 0, (2.0, 13.0, 41.0)), (0.2, 1, (2.0, 13.0, 41.0)), (0.5, 1, (1.0, 8.5, 41.5)),
            (0.8, 1, (2.0, 13.0, 41.0)), (1, 0, (2.0, 13.0, 41.0))]),
        strike=clip([(0, hip), (0.3, back), (0.5, ahead), (0.65, ahead), (1, hip)], steps=3),
        # Both hands are at a wound, and the gun hangs down.
        mend=clip([(0, down), (1, down)], loose=[
            (0, 1, (3.0, 8.0, 34.0)), (0.5, 1, (-1.0, 8.0, 38.0)), (1, 1, (3.0, 8.0, 34.0))]),
    )


# A pack as high as the head: how it is turned and moved down the back of whoever lies on their belly, to leave room
# for the head, and how it is pressed flat below whoever fell on it.
PACK = "expedition_pack"
SLIPS, FLAT = ((-5, 0, 0), (0, -2.5, -17)), (0, 8, -9)


def lying(b, raider):
    """On the belly, with the elbows on the floor. The eyes are over the place where one is, and the rest behind it."""
    turn = (-80, 0, 0)
    c, s = np.cos(np.radians(80)), np.sin(np.radians(80))
    far = EYES - HIP
    move = np.array([0, -far * s, LYING - far * c - HIP])

    def pose(grip, up=0.0, left=0.0):
        gun = raider.seen_from(turn, np.array(grip) - move)
        return (*gun[:3], gun[3] + up, gun[4] + left)

    gun = pose((3.2, 2.5, 8.5))
    spread = {"left": 9, "right": -9}
    legs = {}
    for name, out in spread.items():
        legs[f"leg_{name}"] = [(0, (-12, 0, out))]
        legs[f"shin_{name}"] = [(0, (0, 0, 0))]
    prone = b.clip(1.0, {"torso": [(0, turn)], "head": [(0, (66, 0, 0))], **raider.arms([(0, gun)]), **legs},
                   {"torso": [(0, move)]}, True)
    keys, moves, bodies = {n: [] for n in legs}, [], []
    guns = []
    for i in range(13):
        t = i / 12
        way = np.sin(2 * np.pi * t)
        for name, sign in (("left", 1), ("right", -1)):
            bent = max(0, sign * way)
            keys[f"leg_{name}"].append((t, (-12 + 6 * bent, 0, sign * (9 + 34 * bent))))
            keys[f"shin_{name}"].append((t, (-4 * bent, 0, -sign * 62 * bent)))
        bodies.append((t, (turn[0], 0, 5 * way)))
        moves.append((t, tuple(move + [0, 0, 0.5 * abs(way)])))
        guns.append((t, pose((3.2 + 1.0 * way, 1.5 + 1.0 * np.cos(4 * np.pi * t), 9.0), left=12)))
    crawl = b.clip(1.0, {"torso": bodies, "head": [(t, (66, 0, -5 * np.sin(2 * np.pi * t))) for t, _ in bodies],
                         **raider.arms(guns), **keys}, {"torso": moves}, True)
    tilted = pose((3.2, 1.0, 9.5), up=14, left=8)
    fumble = b.clip(1.0, {"torso": [(0, turn)], "head": [(0, (60, 0, 0))],
                          **raider.arms([(0, gun), (0.2, tilted), (0.8, tilted), (1, gun)], 4), **legs},
                    {"torso": [(0, move)]})
    clips = dict(prone=prone, crawl=crawl, prone_work=fumble)
    for clip in clips.values():
        clip["tracks"] += [{"part": PACK, "keys": [[0, SLIPS[0]]], "moves": [[0, SLIPS[1]]]}]
    return clips


def falls(b):
    ends = b.die["duration"]
    pack = {"part": PACK, "keys": [[0, (0, 0, 0)]], "moves": [[0, (0, 0, 0)], [ends / 3, (0, 0, 0)], [ends, FLAT]]}
    return {**b.die, "tracks": [*b.die["tracks"], pack]}


def clips(b, raider):
    return {**gaits(b), **stands(b), **held(b, raider), **lying(b, raider), "die": falls(b), "hurt": upper(raider.hurt)}
