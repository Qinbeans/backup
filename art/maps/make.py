"""make.py PACK: the region that the maps are in, seen from above at dusk, as maps/region.png. One texel is one pixel of
the small picture. The same script always draws the same picture. Needs numpy, scipy and PIL."""
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import distance_transform_edt, gaussian_filter

WIDE, HIGH = 480, 240
rng = np.random.default_rng(1986)
Y, X = np.mgrid[0:HIGH, 0:WIDE].astype(float)


def noise(size, seed):
    """Smooth hills about `size` texels wide, from -1 to 1."""
    x = gaussian_filter(np.random.default_rng(seed).standard_normal((HIGH, WIDE)), size / 2.5, mode="reflect")
    return x / np.abs(x).max()


def line(points, bend=0.0, seed=0):
    """How far every texel is from a line through these points."""
    on = np.ones((HIGH, WIDE), bool)
    crooked = np.random.default_rng(seed)
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        n = int(np.hypot(bx - ax, by - ay) * 2) + 1
        t = np.linspace(0, 1, n)
        off = np.convolve(crooked.standard_normal(n + 24), np.ones(25) / 5, "valid") * bend * np.sin(np.pi * t)
        long = max(np.hypot(bx - ax, by - ay), 1)
        x, y = ax + (bx - ax) * t - (by - ay) / long * off, ay + (by - ay) * t + (bx - ax) / long * off
        inside = (x >= 0) & (x < WIDE) & (y >= 0) & (y < HIGH)
        on[y[inside].astype(int), x[inside].astype(int)] = False
    return distance_transform_edt(on)


def near(x, y, wide, high, wobble=0.0, seed=1):
    """1 in the middle of a place, 0 at its edge and beyond."""
    out = np.hypot((X - x) / wide, (Y - y) / high) + noise(26, seed) * wobble
    return np.clip(1 - out, 0, 1)


def main(out):
    # The land: high in the west and north, and a valley that the river takes.
    river = line([(318, -4), (300, 40), (296, 62), (322, 96), (300, 132), (246, 158), (226, 196), (180, 244)], 3.0, 3)
    valley = np.exp(-((river / 46) ** 2))
    land = 0.9 * noise(90, 4) + 0.5 * noise(34, 5) + 0.2 * noise(12, 6) + 0.05 * noise(4, 7) + 0.9 * (1 - valley)
    land += 0.5 * np.clip((190 - X) / 190, 0, 1) + 0.4 * np.clip((70 - Y) / 70, 0, 1)
    # The quarry: steps down into pale stone.
    pit = near(306, 186, 36, 25, 0.25, 8)
    land -= np.floor(np.clip(pit * 1.6, 0, 1) * 6) / 6 * 1.3
    # The moor: ridges that run from west to east, and bare land between them.
    moor = near(112, 194, 104, 45, 0.3, 40)
    ridges = np.sin((Y - 150 + 14 * noise(34, 41) + 5 * np.sin(X / 21)) / 29 * 2 * np.pi) * 0.5 + 0.5
    land += np.clip(moor * 2.4, 0, 1) * (ridges * 0.42 + 0.5 * noise(10, 42) + 0.22 * noise(5, 43))
    # The mountain: two tops with a saddle between them, ridges that run down from there, and a foot in the woods.
    peak = np.maximum(near(194, 36, 50, 36, 0.12, 50), 0.82 * near(222, 27, 34, 27, 0.12, 51))
    ribs = np.abs(np.sin(np.arctan2((Y - 36) * 1.3, X - 194) * 3.0 + noise(12, 52) * 3.4))
    land += peak**1.2 * 2.1 + np.clip(peak * 3, 0, 1) * (ribs * 0.22 + 0.24 * noise(8, 53) + 0.14 * noise(4, 61)) * np.clip(1.3 - peak, 0.3, 1)
    down, along = np.gradient(gaussian_filter(land, 0.7))
    shade = np.clip(0.55 - (along + down) * 5.0, np.where(peak > 0, 0.26, 0.12), 1.25)

    color = np.zeros((HIGH, WIDE, 3))
    grass, dry = np.array([54, 60, 40.0]), np.array([78, 72, 48.0])
    mix = np.clip(0.5 + noise(30, 9) * 0.9, 0, 1)[..., None]
    color[:] = grass * (1 - mix) + dry * mix

    # Fields, in strips that lean one way or another.
    farmed = (near(130, 206, 110, 44, 0.35, 10) > 0.06) | (near(400, 110, 74, 70, 0.4, 11) > 0.1)
    patch = (np.floor((X * 0.94 + Y * 0.34) / 22) * 7 + np.floor((Y * 0.94 - X * 0.34) / 15) * 13).astype(int) % 5
    tones = np.array([[70, 68, 40], [58, 66, 38], [88, 76, 48], [50, 54, 36], [74, 62, 42]], float)
    furrow = 1 + 0.08 * np.sign(np.sin((X * 0.34 - Y * 0.94) * 1.6))
    hedge = (np.abs((X * 0.94 + Y * 0.34) % 22) < 1) | (np.abs((Y * 0.94 - X * 0.34) % 15) < 1)
    color[farmed] = (tones[patch] * furrow[..., None])[farmed]
    color[farmed & hedge] *= 0.55
    heath = np.array([72, 66, 54.0]) * (1 - mix) + np.array([60, 66, 46.0]) * mix
    heath = heath * (0.9 + 0.35 * noise(4, 44))[..., None]
    is_moor = moor + 0.1 * noise(5, 45) > 0.05
    color[is_moor] = heath[is_moor]
    color[is_moor & (noise(5, 46) > 0.42) & (ridges > 0.5)] = (104, 104, 98)

    # The forest: crowns, each lit on one side, with clearings.
    wood = near(142, 78, 128, 82, 0.55, 12) + near(214, 24, 90, 40, 0.5, 13) * 0.8 + near(396, 214, 80, 40, 0.5, 14) * 0.7
    clearing = np.maximum(near(150, 92, 17, 10, 0.3, 15), near(100, 58, 12, 8, 0.3, 16))
    is_wood = (wood > 0.12 + noise(9, 17) * 0.12) & (clearing < 0.15) & (river > 5)
    crowns = np.zeros((HIGH, WIDE))
    for _ in range(9500):
        x, y = rng.integers(1, WIDE - 1), rng.integers(1, HIGH - 1)
        size = rng.uniform(0.35, 1.0)
        crowns[y, x] = max(crowns[y, x], size)
        crowns[y, x - 1] = max(crowns[y, x - 1], size * 0.7)
        crowns[y - 1, x] = max(crowns[y - 1, x], size * 0.8)
    green = np.array([20, 32, 24.0]) + crowns[..., None] * np.array([26, 34, 20.0])
    color[is_wood] = green[is_wood]
    edge = is_wood & ~np.roll(is_wood, (-1, -1), (0, 1))
    color[edge] *= 0.6

    # Nothing grows on the upper half of the mountain, and there is snow in its hollows.
    bare = peak + 0.10 * noise(7, 54) > 0.34
    color[bare] = (np.array([104, 104, 100.0]) * (0.9 + 0.25 * noise(3, 55))[..., None])[bare]
    color[peak + 0.08 * noise(5, 56) > 0.70] = (150, 154, 156)

    # Bare stone in the pit.
    stone = np.array([112, 106, 92.0]) * (0.85 + 0.2 * noise(3, 18))[..., None]
    color[pit > 0.05] = stone[pit > 0.05]

    # Tracks and roads, and a railway to the factory.
    def draw(distance, wide, paint, where=None):
        on = distance < wide
        if where is not None:
            on &= where
        color[on] = paint

    road = line([(480, 84), (420, 92), (352, 116), (284, 128), (230, 176), (150, 226), (96, 244)], 2.2, 20)
    draw(road, 1.7, (34, 34, 30))
    draw(road, 0.8, (104, 98, 82))
    draw(line([(284, 128), (222, 112), (150, 92), (100, 58), (40, 20)], 4.0, 21), 0.8, (84, 74, 52))
    draw(line([(284, 128), (300, 160), (306, 184)], 2.5, 22), 0.8, (98, 90, 74))
    draw(line([(352, 116), (330, 74), (306, 46)], 2.0, 23), 0.8, (92, 86, 72))
    rails = line([(480, 158), (380, 146), (300, 122), (262, 118)], 0.6, 24)
    draw(rails, 1.2, (44, 40, 36))
    draw(rails, 1.2, (92, 82, 70), (X.astype(int) % 3) == 0)

    # Water: the river, and the lake that the dam holds back.
    lake = near(302, 14, 58, 37, 0.6, 25) + np.where(Y < 47, np.clip(1 - np.abs(X - 298) / 16, 0, 1) * 0.5, 0)
    is_water = ((river < 2.9 + noise(18, 26) * 1.3) | (lake > 0.10)) & ~((Y > 44) & (lake > 0.10) & (river > 5))
    shore = distance_transform_edt(is_water)
    color[(distance_transform_edt(~is_water) < 1.6) & ~is_water] *= 0.7
    depth = np.clip(shore / 9, 0, 1)[..., None]
    water = np.array([44, 58, 60.0]) * (1 - depth) + np.array([15, 24, 30.0]) * depth
    glint = (noise(3, 27) > 0.42) & (shore > 2)
    color[is_water] = water[is_water]
    color[is_water & glint] += 12
    lit = np.where(is_water, 0.9, shade)
    color *= lit[..., None]

    # What people have built, with long shadows to the right and down.
    def house(x, y, wide, high, paint, tall=2):
        for k in range(1, tall + 1):
            color[y + k : y + high + k, x + k : x + wide + k] *= 0.62
        color[y : y + high, x : x + wide] = paint
        color[y, x : x + wide] = np.minimum(np.array(paint) * 1.35, 255)
        color[y + high // 2, x : x + wide] = np.array(paint) * 0.8

    for x, y, wide, high, tall in [(254, 100, 24, 9, 4), (254, 111, 16, 7, 3), (280, 98, 11, 14, 5), (293, 104, 9, 6, 3), (272, 113, 8, 5, 3), (246, 104, 6, 8, 3)]:
        house(x, y, wide, high, (96, 88, 78), tall)
    for x in range(256, 277, 4):
        color[101:108, x] = (58, 54, 50)
    for x, y in [(249, 98), (294, 98)]:                                      # chimneys, and what still comes out of one
        color[y : y + 3, x : x + 3] = (136, 112, 92)
        for k in range(3, 16):
            color[min(y + k, HIGH - 1), x + k : x + k + 2] *= 0.6
    for x, y in [(148, 91), (153, 94), (101, 58)]:                           # cabins
        house(x, y, 3, 2, (92, 74, 54), 1)
    dam = line([(284, 50), (312, 46)])
    color[(dam < 2.4)] = (118, 116, 106)
    color[(np.roll(dam, 2, 0) < 1.6) & (dam >= 2.4)] = (52, 52, 48)
    town = np.random.default_rng(30)
    for _ in range(46):                                                       # a village, long empty
        x, y = int(town.normal(372, 15)), int(town.normal(112, 11))
        if road[y, x] > 3:
            house(x, y, int(town.integers(2, 6)), int(town.integers(2, 5)), tuple(town.uniform(58, 98) * np.array([1.05, 1.0, 0.9])), 1)

    for x, y in [(118, 196), (122, 199), (126, 195), (129, 200), (70, 206), (171, 191)]:   # houses on the moor
        house(x, y, 3, 2, (108, 98, 84), 1)
    color[164:174, 141] = (128, 122, 112)                                     # and the mast above them

    # Clouds around the mountain, thickest where its trees end, and darker on their lower side.
    band = np.exp(-(((peak - 0.27 + 0.16 * noise(16, 57)) / 0.12) ** 2)) * np.clip(0.42 + 1.3 * noise(18, 58) + 0.4 * noise(6, 59), 0, 1)
    band = np.clip(band * 1.2, 0, 0.85)[..., None]
    color = color * (1 - band) + (np.array([98, 106, 106.0]) * (1 + 0.16 * noise(5, 60))[..., None]) * band
    color[29:33, 194] = (176, 172, 160)                                       # the mast on the top

    # Little light is left, and it is greenish. A few lamps still burn.
    color *= np.array([0.88, 0.96, 0.84]) * 1.2
    glow = np.zeros((HIGH, WIDE))
    for x, y, much in [(263, 109, 1.0), (285, 105, 0.7), (150, 92, 0.55), (372, 113, 0.3), (124, 198, 0.35)]:
        glow += much * np.exp(-((X - x) ** 2 + (Y - y) ** 2) / 26)
    color += glow[..., None] * np.array([120, 62, 18.0])
    mist = np.clip(noise(60, 31) * 0.8 + valley * 0.35, 0, 1)[..., None] * 0.22
    color = color * (1 - mist) + np.array([54, 64, 58.0]) * mist
    away = np.hypot((X - WIDE / 2) / (WIDE * 0.50), (Y - HIGH / 2) / (HIGH * 0.60))
    color *= np.clip(1.25 - away**2.2, 0, 1)[..., None]
    # Few colours, and the pattern of a dither between them.
    bayer = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - 0.47
    color = np.floor(np.clip(color, 0, 255) / 10 + 0.5 + np.tile(bayer, (HIGH // 4, WIDE // 4))[..., None] * 0.9) * 10
    Image.fromarray(np.clip(color, 0, 255).astype(np.uint8)).save(out / "maps/region.png", optimize=True)


main(Path(sys.argv[1]))
