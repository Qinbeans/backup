"""Shapes that are turned around an upright axis, and files of them. One voxel is 2.5 mm, z is up, and a
grenade is seen from the side, along x, on its tile."""
import json
import struct

import numpy as np

SIZE = np.array([34, 34, 58])
MIDDLE = SIZE[:2] / 2
X, Y, Z = np.ogrid[tuple(slice(0.5, n + 0.5) for n in SIZE)]
X, Y = X - MIDDLE[0], Y - MIDDLE[1]
OUT = np.hypot(X, Y)
TURN = np.arctan2(Y, X) / (2 * np.pi) % 1.0
PALETTE = {}


def ink(text):
    return PALETTE.setdefault(text, len(PALETTE) + 1)


def ball(high, wide, at, power=2.0):
    """An egg: `high` and `wide` are from its middle to its ends."""
    return (OUT / wide) ** power + abs((Z - at) / high) ** power <= 1


def rod(r, low, top):
    return (OUT < r) & (Z > low) & (Z < top)


def block(x, y, z):
    return (X > x[0]) & (X < x[1]) & (Y > y[0]) & (Y < y[1]) & (Z > z[0]) & (Z < z[1])


def line(points, thick, wide):
    """A strip of sheet metal through these (y, z), so thick, and `wide` to each side of the middle."""
    all_of_it = np.zeros(SIZE, bool)
    for (y0, z0), (y1, z1) in zip(points, points[1:]):
        way = np.array([y1 - y0, z1 - z0], float)
        part = np.clip(((Y - y0) * way[0] + (Z - z0) * way[1]) / (way @ way), 0, 1)
        near = np.hypot(Y - y0 - part * way[0], Z - z0 - part * way[1]) < thick
        all_of_it |= near & (abs(X) < wide)
    return all_of_it


def ring(r, thick, at, x):
    """The ring of a pin, which hangs at the side at `at` in y and z."""
    round_it = np.hypot(np.hypot(Y - at[0], Z - at[1]) - r, X - x)
    return round_it < thick


# With its pin, without that, and without its lever as well.
WHOLE, PULLED, LIVE = range(3)


class Thing:
    def __init__(self, state, seed):
        self.state = state
        self.cells = np.zeros(SIZE, int)
        self.rng = np.random.default_rng(seed)

    def add(self, where, *shades):
        where = np.broadcast_to(where, self.cells.shape)
        picked = np.array([ink(shade) for shade in shades])[self.rng.integers(len(shades), size=self.cells.shape)]
        self.cells[where] = picked[where]

    def paint(self, where, *shades):
        self.add(np.broadcast_to(where, self.cells.shape) & (self.cells > 0), *shades)

    def cut(self, where):
        self.cells[np.broadcast_to(where, self.cells.shape)] = 0

    def shaded(self, dark, share, below):
        """Dirt and shade near its underside."""
        self.paint((self.rng.random(self.cells.shape) < share) & (Z < below), *dark)

    def save(self, folder, name, **points):
        at = np.argwhere(self.cells)
        low, top = at.min(0), at.max(0) + 1
        cells = self.cells[tuple(slice(a, b) for a, b in zip(low, top))]
        points = {key: [round(float(v + m - l), 2) for v, m, l in zip(value, [*MIDDLE, 0], low)]
                  for key, value in points.items()}
        write(folder, name, cells, points)


def write(folder, name, cells, points):
    chunk = lambda name, body: name + struct.pack("<II", len(body), 0) + body
    at = np.argwhere(cells)
    colors = [tuple(bytes.fromhex(text[1:])) for text in PALETTE]
    body = chunk(b"SIZE", struct.pack("<III", *cells.shape))
    voxels = b"".join(bytes([*map(int, a), int(cells[tuple(a)])]) for a in at)
    body += chunk(b"XYZI", struct.pack("<I", len(at)) + voxels)
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in colors).ljust(1024, b"\0"))
    folder.mkdir(parents=True, exist_ok=True)
    whole = b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body
    (folder / f"{name}.vox").write_bytes(whole)
    text = json.dumps({"size": list(cells.shape), "points": points})
    (folder / f"{name}.points.json").write_text(text + "\n")
