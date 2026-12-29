"""What the makers of the walking models share: how joints have to turn, so that feet and hands
get to where they should be, and stay there.

Everything is in voxels, x to the right, y ahead, z up, as in the makers. An arm or a leg is an
upper and a lower bone. The game turns a part around x, then y, then z."""
import importlib.util
from pathlib import Path

import numpy as np


def bandit(seed):
    """The bandit's own file, with colours and chances of its own."""
    spec = importlib.util.spec_from_file_location("bandit", Path(__file__).parent / "bandit/make.py")
    b = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(b)
    b.PALETTE.clear()
    b.rng = np.random.default_rng(seed)
    b.REST.clear()
    return b


def about(axis, degrees):
    a = np.radians(degrees)
    out = np.eye(3)
    u, v = (axis + 1) % 3, (axis + 2) % 3
    out[u, u], out[u, v], out[v, u], out[v, v] = np.cos(a), -np.sin(a), np.sin(a), np.cos(a)
    return out


def turned(x, y, z):
    return about(2, z) @ about(1, y) @ about(0, x)


def angles(m):
    return np.degrees([np.arctan2(m[2, 1], m[2, 2]), np.arcsin(np.clip(-m[2, 0], -1, 1)), np.arctan2(m[1, 0], m[0, 0])])


def unit(v):
    return v / np.linalg.norm(v)


class Body:
    """The part that the limbs are on, turned around its joint and moved."""

    def __init__(self, joint, turn=(0, 0, 0), move=(0, 0, 0)):
        self.joint, self.turn, self.move = np.array(joint, float), turned(*turn), np.array(move, float)

    def at(self, place):
        return self.turn @ (np.array(place, float) - self.joint) + self.joint + self.move


class Limb:
    """Where its three ends are at rest, and to which side its middle sticks out there."""

    def __init__(self, upper, lower, begin, middle, end, out):
        self.names = upper, lower
        self.begin, self.middle, self.end = (np.array(p, float) for p in (begin, middle, end))
        self.bones = np.linalg.norm(self.middle - self.begin), np.linalg.norm(self.end - self.middle)
        self.out = np.array(out, float)
        up, low = unit(self.middle - self.begin), unit(self.end - self.middle)
        hinge = unit(np.cross(self.out, up))
        self.rest = self.frame(up, hinge), self.frame(low, hinge)

    @staticmethod
    def frame(along, hinge):
        return np.stack([along, hinge, np.cross(along, hinge)], 1)

    def reach(self, body, end, out=None):
        """The turns of both bones for an end that is there, and how the lower one is turned in
        the whole. The middle sticks out to `out`, if that is not as at rest."""
        begin, (upper, lower) = body.at(self.begin), self.bones
        way = np.array(end, float) - begin
        far = np.linalg.norm(way)
        way, far = way / far, np.clip(far, abs(upper - lower) + 0.1, upper + lower - 0.02)
        out = np.array(self.out if out is None else out, float)
        side = unit(out - way * (out @ way))
        along = (upper ** 2 - lower ** 2 + far ** 2) / (2 * far)
        middle = way * along + side * np.sqrt(max(0, upper ** 2 - along ** 2))
        hinge = unit(np.cross(side, way))
        first = self.frame(middle / upper, hinge) @ self.rest[0].T
        second = self.frame(unit(way * far - middle), hinge) @ self.rest[1].T
        turns = {self.names[0]: angles(body.turn.T @ first), self.names[1]: angles(first.T @ second)}
        return turns, second

    def stand(self, body, foot, sole, on=True, out=None):
        """The same for a foot whose sole is above that place, flat on the floor or not. `sole`
        are the corners of it, from the end. It tips with the bone, so the end is higher than
        what stands. Off the floor, nothing goes through it."""
        x, y, z = foot
        up = z
        for _ in range(40):
            turns, lower = self.reach(body, (x, y, up), out)
            under = -min((lower @ np.array(corner, float))[2] for corner in sole)
            up += 0.5 * ((z + under if on else max(z, under + 0.5)) - up)
        return turns


class Tracks:
    """Keys for a clip, one pose after another."""

    def __init__(self):
        self.turns, self.moves = {}, {}

    def add(self, at, turns, moves=None):
        for name, turn in turns.items():
            keys = self.turns.setdefault(name, [])
            turn = np.array(turn, float)
            if keys:                                                  # the short way round
                turn = turn + 360 * np.round((np.array(keys[-1][1]) - turn) / 360)
            keys.append((at, tuple(np.round(turn, 2).tolist())))
        for name, move in (moves or {}).items():
            self.moves.setdefault(name, []).append((at, tuple(np.round(np.array(move, float), 3).tolist())))


class Biped:
    """Somebody on two legs, which stand where they are said to, however the body is turned."""

    def __init__(self, b, side, hip, knee, sole):
        self.b, self.hip, self.sole = b, hip, sole
        self.legs = {n: Limb(f"leg_{n}", f"shin_{n}", (x, 0, hip), (x, 0, knee), (x, 0, 0), (0, 1, 0))
                     for n, x in (("left", -side), ("right", side))}

    def pose(self, tracks, at, turn, move, feet, rest):
        """feet: x, y, z of each, and whether it stands. rest: the turns of every other part, or
        what gives them for the body."""
        body = Body((0, 0, self.hip), turn, move)
        turns = {"torso": turn, **(rest(body) if callable(rest) else rest)}
        for name, foot in feet.items():
            turns |= self.leg(name, body, foot)
        tracks.add(at, turns, {"torso": move})

    def leg(self, name, body, foot):
        """How that leg is turned, for a foot as `pose` is told of it."""
        x, y, z, on = foot
        out = (0.12 if name == "right" else -0.12, 1, 0)
        return self.legs[name].stand(body, (x, y, z), self.sole, on, out)

    def posed(self, seconds, keys, loop=False, poses=None, holds=None):
        """keys: for the turn and move of the body, the feet and every other part, what it is at
        which part of the time. `holds` makes the turns of the arms of what the others say."""
        tracks = Tracks()
        n = poses or max(2, round(seconds * self.b.POSES))
        for i in range(n + 1):
            at = i / n
            now = {name: between(own, at) for name, own in keys.items()}
            feet = {name: (*now.pop(f"foot_{name}"), True) for name in ("left", "right")}
            turn, move = now.pop("torso"), now.pop("move")
            self.pose(tracks, at, turn, move, feet, (lambda body: holds(body, now)) if holds else now)
        return self.b.clip(seconds, tracks.turns, tracks.moves, loop)


class Walker(Biped):
    """The same with ankles, so that soles are flat on the floor, heels come down first, and toes leave it last. Its
    model has feet made by `with_feet`.

    A foot is x, y, z and how far its toes are up, in degrees: 0 is flat. Tipped, it turns around its heel or its
    ball, whatever is on the floor. x, y and z are where the ankle would be over a flat sole."""

    def __init__(self, b, side, hip, knee, ankle, heel, ball, wide, toes_out=8):
        super().__init__(b, side, hip, knee, None)
        self.ankle, self.heel, self.ball, self.wide, self.toes_out = ankle, heel, ball, wide, toes_out
        self.legs = {n: Limb(f"leg_{n}", f"shin_{n}", (x, 0, hip), (x, 0, knee), (x, 0, ankle), (0, 1, 0))
                     for n, x in (("left", -side), ("right", side))}

    def leg(self, name, body, foot):
        x, y, z, up, *_ = (*foot, 0) if len(foot) == 3 else foot
        way = 1 if name == "right" else -1
        sole = about(2, -way * self.toes_out) @ about(0, up)
        on = np.array((0, -self.heel if up > 0 else self.ball if up < 0 else 0, -self.ankle), float)
        flat = about(2, -way * self.toes_out)
        ankle = np.array((x, y, z + self.ankle)) + flat @ on - sole @ on
        turns, lower = self.legs[name].reach(body, ankle, (0.16 * way, 1, 0))
        return {**turns, f"foot_{name}": angles(lower.T @ sole)}

    def step(self, at, voxels, carries, lands, lift, strikes=16, leaves=36):
        """Where a foot is at a part of the cycle: y, z, and its toes up. voxels: how far two steps go. carries: how
        much of the time it is on the floor. lands: how far ahead of the hip that begins. strikes, leaves: how far
        the toes are up as it lands, and down as it leaves."""
        if at < carries:
            part = at / carries
            up = strikes * max(0, 1 - part / 0.22) - leaves * max(0, (part - 0.58) / 0.42) ** 1.4
            return lands - at * voxels, 0.0, up
        t = (at - carries) / (1 - carries)
        back, slope = lands - voxels * carries, -voxels * (1 - carries)
        y = ((2 * t**3 - 3 * t**2 + 1) * back + (t**3 - 2 * t**2 + t) * slope
             + (-2 * t**3 + 3 * t**2) * lands + (t**3 - t**2) * slope)
        up = between([(0, (-leaves,)), (0.55, (-leaves * 0.25,)), (1, (strikes,))], t)[0]
        return y, lift * np.sin(np.pi * t) ** 1.2, up

    def gait(self, voxels, carries, lands, lift, hip, bob, lean, sway, roll, twist, apart, rest, strikes=16, leaves=36, soft=0.0):
        """A clip of two steps, a second long. hip, bob: how high the hips are, and how much that changes; they are
        highest over the leg that carries them. sway, roll, twist: how far they go over it, tip and turn.
        apart: how far each foot is from the middle. rest(swing, beat) gives the turns of everything else; swing is 1 as
        the left foot lands, and -1 as the right one does. soft: how much later the hips are highest."""
        tracks = Tracks()
        for i in range(self.b.POSES + 1):
            at = i / self.b.POSES
            feet = {}
            for name, own, way in (("left", at, -1), ("right", at + 0.5, 1)):
                y, z, up = self.step(own % 1, voxels, carries, lands, lift, strikes, leaves)
                feet[name] = (apart * way, y, z, up)
            over = np.cos(2 * np.pi * (at - carries / 2))             # 1 on the left foot
            beat = np.cos(4 * np.pi * (at - carries / 2 - soft))
            swing = np.cos(2 * np.pi * at)
            turn = (lean - 0.6 * beat, -roll * over, -twist * swing)
            self.pose(tracks, at, turn, (-sway * over, 0, hip - self.hip + bob * beat), feet, rest(swing, beat))
        return self.b.clip(1.0, tracks.turns, tracks.moves, True)

    def posed(self, seconds, keys, loop=False, poses=None, holds=None):
        tracks = Tracks()
        n = poses or max(2, round(seconds * self.b.POSES))
        for i in range(n + 1):
            at = i / n
            now = {name: between(own, at) for name, own in keys.items()}
            feet = {name: tuple(now.pop(f"foot_{name}")) for name in ("left", "right")}
            turn, move = now.pop("torso"), now.pop("move")
            self.pose(tracks, at, turn, move, feet, (lambda body: holds(body, now)) if holds else now)
        return self.b.clip(seconds, tracks.turns, tracks.moves, loop)


def with_feet(b, parts, ankle):
    """The lowest layers of the shins become parts of their own, which turn at the ankle. The shins stay as large
    as they were, with nothing there, as their size is what one hits."""
    out = []
    for part in parts:
        out.append(part)
        if not part.name.startswith("shin"):
            continue
        side = part.name.split("_")[1]
        own = b.Part(f"foot_{side}", part.low, (*part.high[:2], ankle), (part.joint[0], 0, ankle), part.name)
        n = ankle - int(part.low[2])
        own.cells[:] = part.cells[:, :, :n]
        part.cells[:, :, :n] = 0
        out.append(own)
    return out


def between(keys, at):
    """What a list of (part of the time, numbers) says there, easing from one to the next."""
    if at <= keys[0][0]:
        return np.array(keys[0][1], float)
    for (t, a), (u, b) in zip(keys, keys[1:]):
        if at <= u:
            part = (at - t) / (u - t)
            part = part * part * (3 - 2 * part)
            return np.array(a, float) * (1 - part) + np.array(b, float) * part
    return np.array(keys[-1][1], float)


def placed(parts, clip, seconds):
    """Where every voxel of a pose is, in eight pieces each, and its colour."""
    bases, points, shades = {}, [], []
    for p in parts:
        own = next((t for t in clip["tracks"] if t["part"] == p.name), {"keys": [[0, [0, 0, 0]]]})
        line = lambda keys: np.array([np.interp(seconds, [k[0] for k in keys], [k[1][i] for k in keys]) for i in range(3)])
        turn, move = turned(*line(own["keys"])), line(own.get("moves", [[0, [0, 0, 0]]]))
        base, by = bases.get(p.parent, (np.eye(3), np.zeros(3)))
        by = base @ (p.joint + move - turn @ p.joint) + by
        bases[p.name] = base @ turn, by
        if getattr(p, "hidden", False):
            continue
        at = np.argwhere(p.cells)
        for corner in np.ndindex(2, 2, 2):
            points.append((at + p.low + np.array(corner) * 0.5 + 0.25) @ bases[p.name][0].T + by)
            shades.append(p.cells[tuple(at.T)])
    return np.concatenate(points), np.concatenate(shades)


def lowest(parts, clips):
    """How far the deepest voxel of each clip is over the floor, and the highest one."""
    out = {}
    for name, clip in clips.items():
        ends = [placed(parts, clip, s)[0][:, 2] for s in np.linspace(0, clip["duration"], 13)]
        out[name] = [round(float(z.min()), 1) for z in ends], round(float(max(z.max() for z in ends)), 1)
    return out


def on_floor(parts, clip, root, sinks=0.8):
    """The moves of the root, with as much more as it takes that nothing is in the floor."""
    seconds = clip["duration"]
    keys = next(t for t in clip["tracks"] if t["part"] == root)["moves"]
    out, n = [], round(seconds * 12)
    for i in range(n + 1):
        at = i / n
        low = placed(parts, clip, at * seconds)[0][:, 2].min()
        move = [np.interp(at * seconds, [k[0] for k in keys], [k[1][j] for k in keys]) for j in range(3)]
        move[2] += max(0, -sinks - low)
        out.append((at, tuple(round(float(m), 3) for m in move)))
    return out


def laid(parts, clip, root):
    """The same clip, with its root moved by `on_floor`."""
    track = next(t for t in clip["tracks"] if t["part"] == root)
    track["moves"] = [[round(at * clip["duration"], 4), list(move)] for at, move in on_floor(parts, clip, root)]
    return clip


def sheet(path, parts, clips, wanted, edge=5, size=80):
    """A picture of poses, to look at while one makes them: (clip, seconds, degrees from the front)."""
    from PIL import Image
    colors = None
    cells = []
    for clip, seconds, view in wanted:
        points, shades = placed(parts, clips[clip], seconds)
        points, shades = points @ about(2, view).T, shades
        picture, depth = np.full((size * edge, size * edge), 0), np.full((size * edge, size * edge), -1e9)
        u = ((points[:, 0] + size / 2) * edge).astype(int)
        v = ((points[:, 2] + 8) * edge).astype(int)
        order = np.argsort(points[:, 1])
        for i in range(-(edge // 4) - 1, edge // 4 + 1):
            for j in range(-(edge // 4) - 1, edge // 4 + 1):
                a, c = np.clip(u[order] + i, 0, size * edge - 1), np.clip(v[order] + j, 0, size * edge - 1)
                near = points[order, 1]
                np.maximum.at(depth, (c, a), near)
                hit = near >= depth[c, a] - 1e-9
                picture[c[hit], a[hit]] = shades[order][hit]
        colors = np.array([(52, 54, 58), *sheet.palette], float)
        seen = colors[picture]
        slope = np.clip(1 - 0.10 * np.abs(depth - np.roll(depth, 1, 0)).clip(0, 4), 0.5, 1)
        seen = (seen * slope[..., None])[::-1]
        seen[-8 * edge:-8 * edge + 1] = 120
        cells.append(seen)
    across = 6
    while len(cells) % across:
        cells.append(np.full_like(cells[0], 30))
    rows = [np.concatenate(cells[i:i + across], 1) for i in range(0, len(cells), across)]
    Image.fromarray(np.concatenate(rows, 0).clip(0, 255).astype(np.uint8)).save(path)


def save(b, out, name, title, parts, clips):
    """The model and its rig, as the game reads them."""
    import json
    out.mkdir(parents=True, exist_ok=True)
    b.vox(out / f"{name}.vox", [p.cells for p in parts])
    rig = b.rig(parts)
    for one in rig:
        one["model"] = one["model"].replace("bandit.vox", f"{name}.vox")
    (out / f"{name}.rig.json").write_text(json.dumps({"name": title, "parts": rig, "clips": clips}, default=float))
    print({p.name: int((p.cells > 0).sum()) for p in parts}, len(b.PALETTE), "colours")
