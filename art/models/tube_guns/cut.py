"""What takes a gun that was modelled in one piece apart, and writes it as a rig. Everything is in the coordinates that
it was modelled in: x to the right with 0 in its middle, y towards the muzzle, z up. One voxel is 2.5 mm."""
import json
import struct
from pathlib import Path

import numpy as np

LOW = np.array([-16, -64, -24])
SIZE = np.array([32, 304, 104])
X, Y, Z = np.ogrid[tuple(slice(l + 0.5, l + s + 0.5) for l, s in zip(LOW, SIZE))]


def box(x, y, z):
    return (X > x[0]) & (X < x[1]) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def sides(w, y, z):
    """The same from side to side."""
    return box((-w, w), y, z)


def chunk(name, data):
    return name + struct.pack("<II", len(data), 0) + data


class Whole:
    """The gun as it was approved, and its colours by what it calls them."""

    def __init__(self, name, low):
        folder = Path(__file__).parent.parent / name
        data, at = (folder / f"{name}.vox").read_bytes(), 20
        self.name, self.v = name, np.zeros(SIZE, np.uint8)
        while at < len(data):
            kind, size, inner = struct.unpack("<4sII", data[at:at + 12])
            body = data[at + 12:at + 12 + size]
            at += 12 + size + inner
            if kind == b"XYZI":
                cells = np.frombuffer(body[4:], np.uint8).reshape(-1, 4)
                x, y, z = (cells[:, :3].astype(int) + np.array(low) - LOW).T
                self.v[x, y, z] = cells[:, 3]
            if kind == b"RGBA":
                self.colors = bytearray(body.ljust(1024, b"\0"))
        named = json.loads((folder / f"{name}.voxed.json").read_text())["palette"]
        known = [bytes(self.colors[i:i + 3]) for i in range(0, 1024, 4)]
        self.inks = {ink["name"]: known.index(bytes.fromhex(ink["color"][1:])) + 1 for ink in named}

    def ink(self, name, text=None):
        """The number of a colour. With `text` it is a new one."""
        if name not in self.inks:
            number = max(self.inks.values()) + 1
            self.colors[4 * (number - 1):4 * number] = bytes.fromhex(text[1:]) + b"\xff"
            self.inks[name] = number
        return self.inks[name]

    def of(self, *names):
        return np.isin(self.v, [self.inks[name] for name in names])


class Piece:
    def __init__(self, whole):
        self.whole, self.v = whole, np.zeros(SIZE, np.uint8)

    def take(self, where):
        """Cut this out of what is left of the gun."""
        where = np.broadcast_to(where, self.v.shape) & (self.whole.v > 0)
        self.v[where] = self.whole.v[where]
        self.whole.v[where] = 0
        return self

    def put(self, where, ink):
        """`ink` None takes away."""
        self.v[np.broadcast_to(where, self.v.shape)] = 0 if ink is None else self.whole.ink(ink)
        return self

    def paint(self, where, ink):
        self.v[np.broadcast_to(where, self.v.shape) & (self.v > 0)] = self.whole.ink(ink)
        return self

    def draw(self, sample, y, where):
        """Go on from one y to another as it is at `sample`, for what was hidden there."""
        a, b = (n - LOW[1] for n in y)
        shown = np.where(np.broadcast_to(where, self.v.shape), sample, 0)
        layer = shown.any(axis=1), shown.max(axis=1)
        for at in range(a, b):
            self.v[:, at][layer[0]] = layer[1][layer[0]]
        return self

    def cells(self):
        at = np.argwhere(self.v > 0)
        low, high = at.min(0), at.max(0) + 1
        return self.v[tuple(slice(a, b) for a, b in zip(low, high))], low + LOW


def layer(v, y):
    """Only what is at one y."""
    out = np.zeros_like(v)
    out[:, y - LOW[1]] = v[:, y - LOW[1]]
    return out


def write_vox(path, models, colors):
    body = b""
    for cells in models:
        at = np.argwhere(cells > 0)
        voxels = np.c_[at, cells[tuple(at.T)]].astype(np.uint8)
        body += chunk(b"SIZE", struct.pack("<III", *map(int, cells.shape)))
        body += chunk(b"XYZI", struct.pack("<I", len(voxels)) + voxels.tobytes())
    body += chunk(b"RGBA", bytes(colors))
    path.write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)


def numbers(at):
    return [float(n) for n in at]


# Clips.

NO = [0, 0, 0]


def ease(*keys, steps=8):
    """(seconds, value) keys, slow at both ends of each part."""
    out = [keys[0]]
    for (a, start), (b, end) in zip(keys, keys[1:]):
        for i in range(1, steps + 1):
            t = i / steps
            s = t * t * (3 - 2 * t)
            out.append((a + (b - a) * t, [p + (q - p) * s for p, q in zip(start, end)]))
    return [[round(at, 4), [round(n, 4) for n in value]] for at, value in out]


def track(part, moves=None, keys=None):
    return {"part": part, "keys": keys or [[0, NO]], "moves": moves or [[0, NO]]}


def back(y):
    return [0, -y, 0]


def clips(pumps, bolt, times, seconds, selector):
    """`pumps` and `bolt` are how far those go back, and `times` when the pump starts, is back, leaves again and is
    home, as it is heard."""
    leaves, there, returns, home = times
    trigger = track("trigger", keys=ease((0, NO), (0.02, [-18, 0, 0]), (0.09, [-18, 0, 0]), (0.12, NO)))
    let_go = track("trigger", keys=ease((0, [-18, 0, 0]), (leaves, [-18, 0, 0]), (there, NO)))

    def stroke(part, far):
        return track(part, ease((leaves, NO), (there, back(far)), (returns, back(far)), (home, NO)))

    # In a clip of this length the hand is at the handle for its first 72 parts of 100.
    closes = track("bolt", ease((0, back(bolt)), (seconds * 0.45, back(bolt)), (seconds * 0.62, back(bolt + 1)), (seconds * 0.7, back(bolt + 1)), (seconds - 0.05, NO)))
    slides = [[0.02, NO], [0.05, back(bolt)]]
    return {
        # One position in a second: safe, pump, semi.
        "selector": (2.0, selector),
        # As semi-automatic: nothing but the bolt moves. With the pump, only the trigger does.
        "fire": (0.12, [track("bolt", slides + [[0.085, back(bolt)], [0.12, NO]]), trigger]),
        "fire_last": (0.12, [track("bolt", slides), trigger]),
        "fire_pump": (0.12, [trigger]),
        "pump": (seconds, [stroke("pump", pumps), stroke("bolt", bolt), let_go]),
        "close": (seconds, [closes]),
    }


def save(pack, whole, title, pieces, on, all_clips):
    """`pieces` by their names: what each is, what it turns around and its points."""
    folder = Path(pack) / "weapons" / whole.name
    cut = {name: piece.cells() for name, (piece, _, _) in pieces.items()}
    parts = []
    for number, (name, (_, joint, points)) in enumerate(pieces.items()):
        low, joint = cut[name][1], np.array(joint)
        under = on.get(name)
        part = {"name": name, "model": f"{whole.name}.vox#{number}",
                "joint": numbers(joint - low if under else -low),
                "attach": numbers(joint - cut[under][1] if under else np.zeros(3))}
        if under:
            part["parent"] = under
        if points:
            part["points"] = {point: numbers(np.array(at) - low) for point, at in points.items()}
        parts.append(part)
    made = {name: {"duration": seconds, "loop": False, "tracks": tracks, "markers": []}
            for name, (seconds, tracks) in all_clips.items()}
    write_vox(folder / f"{whole.name}.vox", [cells for cells, _ in cut.values()], whole.colors)
    (folder / f"{whole.name}.rig.json").write_text(json.dumps({"name": title, "parts": parts, "clips": made}) + "\n")


def compare(approved, pieces, new):
    """Put together it looks as it did when it was approved, but for what is in `new`."""
    again = np.zeros_like(approved)
    for piece, _, _ in pieces.values():
        again[piece.v > 0] = piece.v[piece.v > 0]
    new = np.broadcast_to(new, again.shape)
    for axis in range(3):
        for way in (1, -1):
            seen = []
            for v in (approved, again):
                v = np.moveaxis(v, axis, 0)[::way]
                first = (v > 0).argmax(0)
                seen.append((v > 0).any(0) * 1000 + np.take_along_axis(v, first[None], 0)[0].astype(int))
            wrong = (seen[0] != seen[1]) & ~new.any(axis)
            assert not wrong.any(), f"side {axis} {way}: {wrong.sum()} {np.argwhere(wrong)[:5] + np.delete(LOW, axis)}"
