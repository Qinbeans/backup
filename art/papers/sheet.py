"""What the papers are made of: the ground plan of a level as `blocks` prints it, sheets with folds and stains, and lines
that a hand has drawn."""
import zlib

import numpy as np
from PIL import Image
from scipy.ndimage import distance_transform_edt, gaussian_filter, zoom


class Land:
    """A level from above: for each column its uppermost block and how high that is, in blocks. A column is half a metre."""

    def __init__(self, path):
        self.blocks, self.cars = {}, []
        for line in open(path):
            name, *numbers = line.split()
            if name == "size":
                self.wide, self.high, self.long = map(int, numbers)
            elif name == "car":
                self.cars.append([float(n) for n in numbers])
            elif name not in ("start", "arrival", "reached", "container", "hollow", "Brink"):
                x, y, z = map(int, numbers)
                self.blocks[x, y, z] = name
        self.top = np.zeros((self.long, self.wide), int)
        self.names = np.full((self.long, self.wide), "", object)
        for (x, y, z), name in self.blocks.items():
            if y >= self.top[z, x]:
                self.top[z, x], self.names[z, x] = y, name

    def at(self, names, low=0, high=10**6):
        """Where one of these blocks is, between two heights."""
        out = np.zeros((self.long, self.wide), bool)
        for (x, y, z), name in self.blocks.items():
            if low <= y < high and name in names:
                out[z, x] = True
        return out

    def is_top(self, *names):
        return np.isin(self.names, names)


def rng(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


def noise(shape, size, seed):
    x = gaussian_filter(rng(seed).standard_normal(shape), size, mode="wrap")
    return x / np.abs(x).max()


def fitted(picture, wide, high):
    """A field of numbers in another size, smoothly."""
    picture = picture.astype(float)
    return zoom(picture, (high / picture.shape[0], wide / picture.shape[1]), order=1, grid_mode=True, mode="nearest")[:high, :wide]


class Sheet:
    def __init__(self, name, wide, high, color, rough=4):
        self.name, self.wide, self.high = name, wide, high
        grain = noise((high, wide), 0.6, name + " grain") * rough + noise((high, wide), 14, name + " age") * rough * 1.6
        self.color = np.array(color, float) + grain[..., None]
        self.y, self.x = np.mgrid[0:high, 0:wide]
        self.n = 0

    def wobble(self, by, size=9):
        """How far a hand is off, down and across."""
        self.n += 1
        return [noise((self.high, self.wide), size, f"{self.name} {self.n} {i}") * by for i in "yx"]

    def ink(self, where, color, much=0.85, worn=0.25):
        """Colour some pixels, unevenly, as pencils and old ink do."""
        self.n += 1
        much = np.clip(much * (1 - worn * (rng(f"{self.name} ink {self.n}").random((self.high, self.wide)))), 0, 1)
        much = np.where(where, much, 0)[..., None]
        self.color = self.color * (1 - much) + np.array(color, float) * much

    def line(self, points, color, wide=1, bend=0.0, dash=None, much=0.85, worn=0.25):
        """Through these points, a little crooked. dash: so many pixels drawn, and so many not."""
        self.n += 1
        where, on, hand = np.zeros((self.high, self.wide), bool), 0.0, rng(f"{self.name} line {self.n}")
        for (ax, ay), (bx, by) in zip(points, points[1:]):
            far = max(np.hypot(bx - ax, by - ay), 1e-6)
            many = int(far * 2) + 1
            off = np.convolve(hand.standard_normal(many + 16), np.ones(17) / 4, "valid") * bend
            for t, o in zip(np.linspace(0, 1, many), off * np.sin(np.pi * np.linspace(0, 1, many))):
                on += 0.5
                if dash and on % sum(dash) >= dash[0]:
                    continue
                x, y = ax + (bx - ax) * t - (by - ay) / far * o, ay + (by - ay) * t + (bx - ax) / far * o
                x, y = int(round(x - (wide - 1) / 2)), int(round(y - (wide - 1) / 2))
                where[max(y, 0) : max(y + wide, 0), max(x, 0) : max(x + wide, 0)] = True
        self.ink(where, color, much, worn)

    def ring(self, x, y, rx, ry, color, bend=0.6, turns=1.0, **how):
        """Round something, by hand."""
        t = np.linspace(-0.4, -0.4 + turns * 2 * np.pi, 40)
        out = 1 + 0.05 * np.sin(t * 1.5)
        self.line(list(zip(x + rx * np.cos(t) * out, y + ry * np.sin(t) * out)), color, bend=bend * 0.2, **how)

    def arrow(self, points, color, **how):
        self.line(points, color, **how)
        (ax, ay), (bx, by) = points[-2:]
        way = np.arctan2(by - ay, bx - ax)
        for turn in (2.6, -2.6):
            self.line([(bx, by), (bx + 4 * np.cos(way + turn), by + 4 * np.sin(way + turn))], color, **{**how, "bend": 0, "dash": None})

    def edges(self, where):
        """The outlines of what is there."""
        out = np.zeros(where.shape, bool)
        out[1:] |= where[1:] != where[:-1]
        out[:, 1:] |= where[:, 1:] != where[:, :-1]
        return out

    def contours(self, height, every):
        steps = np.floor(height / every)
        return self.edges(steps)

    def folds(self, across, down, light=16, dark=22):
        """Creases at these columns and rows, worn where they meet."""
        for places, along, other in ((across, self.x, self.y), (down, self.y, self.x)):
            for place in places:
                self.n += 1
                worn = 0.6 + 0.4 * noise((self.high, self.wide), 5, f"{self.name} fold {self.n}")
                self.color += (np.where(along == place, light, 0) - np.where(along == place + 1, dark, 0))[..., None] * worn[..., None]
                self.color -= (np.clip(1 - np.abs(along - place) / 9, 0, 1) * 5)[..., None]
        for x in across:
            for y in down:
                self.color -= (np.clip(1 - np.hypot(self.x - x, self.y - y) / 4, 0, 1) * 34)[..., None]

    def stain(self, x, y, wide, color, much=0.3, ring=True):
        """Of a mug, or of something spilled."""
        self.n += 1
        far = np.hypot(self.x - x, self.y - y) + noise((self.high, self.wide), 7, f"{self.name} stain {self.n}") * wide * 0.16
        amount = np.exp(-(((far - wide) / 1.5) ** 2)) * much + (far < wide) * much * (0.15 if ring else 0.6)
        self.color = self.color * (1 - amount[..., None]) + np.array(color, float) * amount[..., None]

    def save(self, folder, transparent=True):
        """With torn edges and corners."""
        edge = np.minimum.reduce([self.x, self.y, self.wide - 1 - self.x, self.high - 1 - self.y]).astype(float)
        self.color -= (np.clip(1 - edge / 5, 0, 1) * 18)[..., None]
        torn = edge + noise((self.high, self.wide), 1.6, self.name + " torn") * 1.4
        corner = np.minimum(self.x, self.wide - 1 - self.x) + np.minimum(self.y, self.high - 1 - self.y)
        there = (torn > -0.35) & (corner + noise((self.high, self.wide), 2, self.name + " corner") * 3 > 2)
        # Few colours, as of an old scanner.
        color = np.clip(np.round(self.color / 6) * 6, 0, 255).astype(np.uint8)
        picture = np.dstack([color, np.where(there, 255, 0).astype(np.uint8)])
        Image.fromarray(picture, "RGBA").save(folder / f"{self.name}.png")
        return picture


def far(where):
    return distance_transform_edt(~where)
