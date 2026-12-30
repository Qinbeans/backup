"""make.py LEVELS PACK: the papers that lie around on the maps, each drawn by somebody else, their letters, and how each looks
folded up on its tile. What is written on them is not here but in PACK/papers/papers.json, and can be changed there without
this script.

LEVELS is a folder with the ground plans, one for each map:
    cargo run -p backup-sim --example blocks -- 1 dam > LEVELS/dam.txt
LEVELS can be `-` instead: then only the pages without a drawing are made, which are in pages.py.
The papers leave out whatever would be of use: ways in and out, what can be searched, and who is there.
Needs numpy, scipy and PIL."""
import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, map_coordinates

import letters
import pages
from sheet import Land, Sheet, far, fitted, noise


def put(sheet, picture, left, top):
    """The same field, or places in it, at its place on the sheet and nothing around."""
    out = np.zeros((sheet.high, sheet.wide), picture.dtype)
    high, wide = min(picture.shape[0], sheet.high - top), min(picture.shape[1], sheet.wide - left)
    out[top : top + high, left : left + wide] = picture[:high, :wide]
    return out


def shaken(sheet, field, by, size=9):
    """As a hand would draw it: every place a little off."""
    down, across = sheet.wobble(by, size)
    return map_coordinates(field.astype(float), [sheet.y + down, sheet.x + across], order=1, mode="nearest")


def factory_floor_plan(land):
    """Printed, with a grid, and later used by somebody with a pencil and a mug."""
    sheet = Sheet("factory_floor_plan", 288, 180, (206, 196, 164))
    print_, pencil, red = (58, 60, 70), (92, 88, 96), (164, 60, 48)
    left, top, wide, high = 10, 24, 184, 140
    inside = (sheet.x >= left) & (sheet.x < left + wide) & (sheet.y >= top) & (sheet.y < top + high)
    sheet.ink(inside & (((sheet.x - left) % 16 == 0) | ((sheet.y - top) % 16 == 0)), (150, 158, 160), 0.35)
    solid = land.at(("Concrete", "Rust", "Tile", "Machine"), 5, 6)
    # What stands in the rooms is not a wall: those are thick, and reach up to the ceiling.
    wall = solid & land.at(("Concrete", "Rust", "Tile", "Machine"), 8, 9)
    wall = put(sheet, fitted(wall, wide, high) > 0.5, left, top)
    sheet.ink(wall, (120, 118, 112), 0.32)
    sheet.ink(sheet.edges(wall) & inside, print_, 0.9, 0.15)
    pumps = land.at(("Machine", "Pipe"), 4, 7) & ~land.at(("Concrete",), 8, 9)
    pumps[:, :18] = pumps[:, 98:] = False
    pumps = put(sheet, fitted(pumps, wide, high) > 0.5, left, top)
    sheet.ink(pumps & ((sheet.x + sheet.y) % 3 == 0), print_, 0.7)
    sheet.ink(sheet.edges(pumps) & inside, print_, 0.8)
    # The channel, down the middle.
    for z in (42, 48):
        y = top + round(z / 88 * high)
        sheet.line([(left + 40, y), (left + 146, y)], print_, dash=(4, 2))
    sheet.line([(4, 19), (283, 19)], print_)
    sheet.line([(200, 24), (200, 164)], print_, much=0.5)
    # What somebody added.
    sheet.ring(left + 57, top + 50, 13, 12, pencil, turns=1.15)
    sheet.arrow([(203, 59), (188, 64), (left + 74, top + 48)], pencil, bend=1.2)
    sheet.ring(left + 134, top + 95, 13, 10, pencil, turns=1.1)
    sheet.arrow([(203, 120), (left + 150, top + 98)], pencil, bend=1.4)
    sheet.line([(218, 160), (272, 158)], red, bend=1, much=0.7)
    sheet.line([(217, 162), (268, 161)], red, bend=1, much=0.7)
    sheet.folds((95, 191), (90,))
    sheet.stain(252, 88, 15, (120, 84, 50), 0.35)
    sheet.stain(40, 170, 9, (110, 90, 60), 0.2, ring=False)
    return sheet


def forest_walking_map(land):
    """A sheet for walkers, in green, that has been folded often. Somebody has drawn on it with a blue pen."""
    sheet = Sheet("forest_walking_map", 288, 184, (222, 218, 192))
    left, top, size = 8, 22, 152
    inside = (sheet.x >= left) & (sheet.x < left + size) & (sheet.y >= top) & (sheet.y < top + size)
    ground = land.top.astype(float)
    trees = land.is_top("Needles", "Bark")
    # The ground below the trees, from what is around them.
    known = ~trees & ~land.is_top("Roof", "Planks", "Fence", "Crate")
    ground = gaussian_filter(np.where(known, ground, 0), 5) / np.maximum(gaussian_filter(known.astype(float), 5), 1e-3)
    wood = gaussian_filter(trees.astype(float), 3.5)
    pale = put(sheet, fitted(wood, size, size), left, top)
    sheet.ink(inside, (206, 210, 160), 0.7, 0.05)
    sheet.ink(inside & (pale > 0.42), (150, 184, 122), 0.8, 0.08)
    lines = sheet.contours(put(sheet, fitted(ground, size, size), left, top), 1.6)
    sheet.ink(lines & inside, (176, 142, 96), 0.55)
    # Signs for trees, evenly, as printers do it.
    rows = (sheet.y - top) // 9
    for y in range(top + 5, top + size - 4, 9):
        for x in range(left + 5 + (y // 9 % 2) * 5, left + size - 4, 10):
            if pale[y, x] > 0.5:
                sheet.line([(x, y - 3), (x, y + 1)], (74, 118, 72))
                sheet.line([(x - 1, y - 1), (x + 1, y - 1)], (74, 118, 72))
                sheet.line([(x - 2, y + 1), (x + 2, y + 1)], (74, 118, 72))
    water = far(land.is_top("Water")) < 0.8
    water = put(sheet, fitted(water, size, size) > 0.4, left, top)
    sheet.ink(water, (104, 156, 190), 0.95, 0.05)
    at = lambda x, z: (left + x / 92 * size, top + z / 92 * size)
    way = [(1, 64), (10, 64), (22, 58), (34, 52), (54, 52), (62, 42), (70, 34), (80, 30), (91, 28.5)]
    sheet.line([at(*p) for p in way], (96, 84, 68), wide=4, worn=0.05)
    sheet.line([at(*p) for p in way], (236, 224, 180), wide=2, worn=0.05, much=1)
    for x, z, deep in ((64, 25, 3), (75, 70, 3), (21, 27, 2)):
        x, y = at(x, z)
        sheet.ink((abs(sheet.x - x) <= 4) & (abs(sheet.y - y) <= deep), (70, 56, 52), 0.95, 0.05)
    sheet.ink(sheet.edges(inside), (74, 96, 66), 0.9, 0.05)
    sheet.line([(4, 18), (283, 18)], (74, 96, 66), wide=2)
    # The day out.
    pen = (52, 70, 150)
    walk = [at(6, 62), at(20, 57), at(33, 51), at(47, 54), at(56, 60), at(64, 57)]
    sheet.line(walk, pen, bend=1.5, dash=(4, 3))
    x, y = at(64, 57)
    sheet.line([(x - 3, y - 3), (x + 3, y + 3)], pen)
    sheet.line([(x + 3, y - 3), (x - 3, y + 3)], pen)
    sheet.arrow([(176, 118), (164, 116), (x + 6, y + 1)], pen, bend=1.2)
    x, y = at(44, 51)
    sheet.arrow([(172, 87), (150, 94), (x + 5, y - 3)], pen, bend=1.2)
    x, y = at(64, 25)
    sheet.ring(x, y, 9, 7, pen, turns=1.1)
    sheet.arrow([(172, 50), (x + 11, y + 1)], pen, bend=1)
    # A deer, as far as one can tell.
    x, y = 262, 141
    for a, b in (((0, 0), (9, 0)), ((0, 1), (9, 1)), ((1, 1), (0, 8)), ((3, 1), (3, 8)), ((7, 1), (7, 8)), ((9, 1), (10, 8)), ((9, 0), (12, -5)), ((12, -5), (15, -4)), ((12, -5), (10, -10)), ((12, -5), (14, -10)), ((10, -8), (8, -10)), ((14, -8), (16, -10))):
        sheet.line([(x + a[0], y + a[1]), (x + b[0], y + b[1])], pen)
    sheet.folds((72, 144, 216), (61, 122))
    sheet.stain(228, 26, 6, (150, 60, 70), 0.3, ring=False)
    sheet.stain(238, 31, 3, (150, 60, 70), 0.3, ring=False)
    return sheet


def dam_blueprint(land):
    """White lines on blue: the dam from the valley, and the top of it from above."""
    sheet = Sheet("dam_blueprint", 288, 180, (38, 66, 116), 5)
    white, faint = (196, 212, 226), (96, 124, 164)
    sheet.ink((sheet.x % 12 == 4) | (sheet.y % 12 == 4), faint, 0.2)
    left, foot = 16, 96
    # From the south: how near the first thing is that one sees at each place.
    near = np.zeros((land.high, land.wide))
    for (x, y, z), name in land.blocks.items():
        if name not in ("Needles", "Bark", "Grass", "SodiumLamp", "GreenLamp", "DyingLamp", "DeadLamp", "Rail", "Lake"):
            near[y, x] = max(near[y, x], z + 1)
    seen = near[::-1]
    wall = put(sheet, seen, left, foot - land.high)
    step = np.zeros(wall.shape, bool)
    step[1:] |= abs(np.diff(wall, axis=0)) > 3
    step[:, 1:] |= abs(np.diff(wall, axis=1)) > 3
    sheet.ink(step, white, 0.8, 0.35)
    face = (wall > 0) & (sheet.x > left + 52) & (sheet.x < left + 204)
    sheet.ink(face & ((sheet.y - foot) % 8 == 0) & (sheet.y > foot - 46), faint, 0.5)
    # The road and the lake from above.
    top = 112
    shore = land.is_top("Lake", "Water")[:60]
    shore = put(sheet, shore, left, top)
    sheet.ink(sheet.edges(shore) & (sheet.y > top) & (sheet.y < top + 58) & (sheet.x > left) & (sheet.x < left + 255), white, 0.8)
    sheet.ink(shore & (sheet.y % 5 == 0) & ((sheet.x + sheet.y * 3) % 17 < 9), faint, 0.8)
    for z in (37, 59):
        sheet.line([(left, top + z), (left + 256, top + z)], white)
    sheet.line([(left, top + 48), (left + 256, top + 48)], white, dash=(7, 5), much=0.6)
    # A frame, and a measure along it that says nothing.
    for x in (3, 284):
        sheet.line([(x, 3), (x, 176)], white, much=0.7)
    for y in (3, 19, 176):
        sheet.line([(3, y), (284, y)], white, much=0.7)
    sheet.line([(left + 52, 102), (left + 204, 102)], white, much=0.7)
    for x in (left + 52, left + 128, left + 204):
        sheet.line([(x, 99), (x, 105)], white, much=0.7)
    # The crack, and what the engineer thought of it.
    chalk = (232, 196, 120)
    crack = [(132, 58), (135, 64), (131, 70), (136, 77), (134, 84)]
    sheet.line(crack, chalk, bend=1)
    sheet.line([(131, 70), (127, 74)], chalk)
    sheet.ring(133, 71, 12, 17, chalk, turns=1.1)
    sheet.arrow([(160, 57), (147, 62)], chalk, bend=0.6)
    sheet.folds((96, 192), (90,), light=30, dark=8)
    sheet.stain(262, 60, 12, (120, 130, 140), 0.2)
    return sheet


def moor_range_card(land):
    """A card in a soldier's hand, drawn lying down, in the rain."""
    sheet = Sheet("moor_range_card", 288, 176, (196, 178, 140), 6)
    dark, blue, red = (48, 44, 42), (70, 92, 124), (150, 52, 40)
    left, top, wide, high = 14, 24, 260, 134
    ground = gaussian_filter(land.top.astype(float), 14)
    height = shaken(sheet, put(sheet, fitted(ground, wide, high), left, top), 1.6)
    inside = (sheet.x >= left + 3) & (sheet.x < left + wide - 3) & (sheet.y >= top + 3) & (sheet.y < top + high - 3)
    # High ground in strokes down the slope, as one shades a hill.
    down = np.gradient(gaussian_filter(height, 1.2), axis=0)
    strokes = (sheet.x + (sheet.y // 5) * 2) % 5 == 0
    sheet.ink(inside & strokes & (abs(down) > 1.5), dark, 0.42, 0.4)
    sheet.ink(sheet.contours(height, 26) & inside, dark, 0.45, 0.4)
    at = lambda x, z: (left + x / 1000 * wide, top + z / 520 * high)
    roads = [[(12, 146), (100, 152), (220, 168), (285, 210), (300, 262), (300, 296)], [(285, 212), (380, 190), (500, 196), (610, 210), (700, 200), (850, 200), (988, 197)], [(12, 296), (90, 290), (300, 298), (500, 292), (560, 292), (600, 258), (612, 212)], [(505, 296), (522, 330), (522, 372), (580, 374), (620, 362), (760, 354), (988, 357)]]
    for road in roads:
        sheet.line([at(*p) for p in road], dark, bend=0.7, dash=(5, 2))
    stream = [(12, 323), (90, 320), (180, 334), (270, 322), (350, 334), (440, 330), (520, 314), (610, 320), (690, 332), (780, 324), (860, 330), (930, 324), (988, 326)]
    sheet.line([at(*p) for p in stream], blue, bend=1.2, wide=2)
    # The town, the shelter and the butts, the houses of boards, the mast.
    for x, z in ((500, 362), (512, 392), (532, 356), (540, 378), (536, 398), (496, 382)):
        x, y = at(x, z)
        sheet.ink((abs(sheet.x - x) <= 2) & (abs(sheet.y - y) <= 1), dark, 0.9)
    for x, z in ((838, 196), (850, 204), (860, 196)):
        x, y = at(x, z)
        sheet.ink((abs(sheet.x - x) <= 1) & (abs(sheet.y - y) <= 1), dark, 0.9)
    (ax, ay), (bx, by) = at(212, 140), at(386, 140)
    sheet.line([(ax, ay - 4), (ax, ay + 4)], dark, wide=2)
    sheet.line([(bx, by - 5), (bx + 2, by), (bx, by + 5)], dark, wide=2)
    x, y = at(652, 52)
    sheet.line([(x, y + 4), (x, y - 9)], dark)
    sheet.line([(x - 3, y - 6), (x + 3, y - 6)], dark)
    # Arcs, as on every such card. They have no numbers any more: the rain was quicker.
    for out in (60, 100, 140):
        turn = np.linspace(-2.62, -0.52, 30)
        sheet.line([(144 + out * np.cos(t) * 1.25, 190 + out * np.sin(t)) for t in turn], red, bend=0.8, dash=(9, 4), much=0.5, worn=0.5)
    for a, b in (((4, 19), (283, 19)), ((4, 160), (283, 160))):
        sheet.line([a, b], (88, 74, 58), much=0.8)
    # Drops, and a thumb.
    for i, (x, y, size) in enumerate(((44, 146, 5), (228, 60, 7), (96, 40, 4), (252, 128, 5), (150, 150, 8))):
        sheet.stain(x, y, size, (150, 130, 96), 0.45)
    thumb = np.hypot((sheet.x - 272) / 8, (sheet.y - 166) / 11)
    sheet.ink((thumb < 1) & (np.sin(np.hypot(sheet.x - 270, sheet.y - 172) * 2.4) > 0), (92, 70, 48), 0.4)
    sheet.folds((144,), ())
    return sheet


def carpathia_weather_page(land):
    """Out of a book with blue lines: a week of weather, and the mountain as one sees it from the valley."""
    sheet = Sheet("carpathia_weather_page", 288, 182, (222, 222, 212))
    line, ink = (150, 176, 204), (52, 54, 92)
    for y in range(33, 178, 12):
        sheet.line([(0, y), (287, y)], line, much=0.55, worn=0.1)
    sheet.line([(16, 0), (16, 181)], (206, 120, 120), much=0.6)
    for x in (48,):
        sheet.line([(x, 21), (x, 118)], line, much=0.9)
    left, foot, wide, high = 134, 152, 146, 104
    # The land in strips from the back to the front: what is nearer hides what is behind.
    paper = sheet.color.copy()
    ground = gaussian_filter(land.top.astype(float), 3)
    hand = noise((800,), 6, "hand of the observer")
    bands = [(80, 150), (150, 190), (190, 235), (235, 290), (290, 345)]
    for n, (behind, front) in enumerate(bands):
        ridge = ground[behind * 2 : front * 2].max(axis=0) + hand * 2
        ridge = np.interp(np.linspace(40, 760, wide), np.arange(800), ridge)
        y = foot - (ridge / 175 * high) + n * 1.5
        rows = np.full(sheet.wide, 10**6, float)
        rows[left : left + wide] = y
        below = (sheet.y > rows) & (sheet.y < foot + 9)
        sheet.color = np.where(below[..., None], paper - n * 1.5, sheet.color)
        sheet.line(list(zip(range(left, left + wide), y)), ink, much=0.85)
        shade = below & (sheet.y < rows + 6 + 5 * np.sin(sheet.x / 5.0)) & ((sheet.x * 2 + sheet.y) % 7 == 0)
        sheet.ink(shade & (sheet.x > left + wide * 0.5), ink, 0.45)
    at = lambda x, high_: (left + (x * 2 - 40) / 720 * wide, foot - high_ * 2 / 175 * high)
    # Stations as small houses.
    for x, up, n in ((200, 80.5, 1), (200, 37, 3), (200, 9, 4), (122, 30, 3)):
        x, y = at(x, up)
        y += n * 1.5
        sheet.ink((abs(sheet.x - x) <= 2) & (sheet.y >= y - 4) & (sheet.y <= y), ink, 0.95, 0.05)
        sheet.line([(x - 3, y - 4), (x, y - 7), (x + 3, y - 4)], ink)
    x, y = at(207, 80.5)
    sheet.line([(x, y), (x, y - 12)], ink)
    # The cloud, around the middle of it, as always.
    cloud = noise((sheet.high, sheet.wide), 7, "cloud of the observer") * 7
    _, y = at(0, 44)
    is_cloud = (abs(sheet.y - y + cloud) < 9 * np.sqrt(np.clip(1 - ((sheet.x - 208) / 76) ** 2, 0, 1))) & (sheet.x > left - 4) & (sheet.x < 284)
    sheet.color = np.where(is_cloud[..., None], paper + 6, sheet.color)
    sheet.ink(sheet.edges(is_cloud), ink, 0.7)
    sheet.arrow([(112, 127), (132, 112)], ink, bend=0.8)
    # Torn out of the book, and wet at a corner.
    sheet.folds((), (91,))
    sheet.stain(30, 166, 13, (150, 160, 176), 0.4)
    holes = (abs(sheet.y % 26 - 13) < 3) & (sheet.x > 3) & (sheet.x < 9)
    sheet.color = np.where(holes[..., None], (70, 70, 66), sheet.color)
    return sheet


def quarry_haul_plan(land):
    """A photocopy of the pit from above, which somebody had on their knee in a lorry."""
    sheet = Sheet("quarry_haul_plan", 288, 182, (214, 192, 150), 5)
    grey, pencil, red = (108, 92, 74), (62, 56, 52), (168, 62, 36)
    left, top, wide, high = 62, 20, 162, 154
    # The pit and what is around it: every rock face is a line.
    part = gaussian_filter(land.top.astype(float), 1.2)[110:530, 100:540]
    height = shaken(sheet, put(sheet, fitted(part, wide, high), left, top), 0.8)
    inside = (sheet.x > left + 1) & (sheet.x < left + wide - 2) & (sheet.y > top + 1) & (sheet.y < top + high - 2)
    sheet.ink(sheet.contours(height, 13) & inside, grey, 0.75, 0.25)
    sheet.ink(inside & (height < 27) & ((sheet.x + sheet.y) % 5 == 0), grey, 0.35, 0.3)
    for (ax, ay), (bx, by) in (((left, top), (left + wide, top)), ((left, top + high), (left + wide, top + high)), ((left, top), (left, top + high)), ((left + wide, top), (left + wide, top + high))):
        sheet.line([(ax, ay), (bx, by)], grey, much=0.7)
    at = lambda x, z: (left + (x - 50) / 220 * wide, top + (z - 55) / 210 * high)
    # Down on one road and up on the other, as he drove it.
    for begins, colour in ((312, red), (132, pencil)):
        way = []
        for i in range(60):
            share = i / 59
            turn = np.radians(begins + share * 450)
            out = 88 - 50 * share + 7 * np.cos(3 * turn - np.radians(60))
            way.append(at(160 + out * np.sin(turn), 156 - out * np.cos(turn)))
        sheet.line(way, colour, bend=0.7, dash=(8, 4), much=0.85, worn=0.2)
        sheet.arrow(way[2:5], colour)
    x, y = at(164, 150)
    sheet.ring(x, y, 11, 10, pencil, turns=1.6)
    sheet.folds((96, 192), (91,), light=20, dark=22)
    sheet.stain(250, 146, 12, (150, 104, 62), 0.4)
    sheet.stain(30, 60, 8, (150, 112, 74), 0.3)
    return sheet


def folded(name, picture, palette):
    """As it lies there: folded up, with what is on it, coarsely."""
    wide, high = 26, 20
    part = np.array(Image.fromarray(picture[4:-4, 4:-4, :3]).resize((wide, high), Image.BOX), float)
    # So small, only what stands out is seen. And paper is brighter than what the light in the menus is made for.
    middle = np.median(part, axis=(0, 1))
    part = np.clip((middle + (part - middle) * 2.6) * 0.5, 4, 255)
    part[:, wide // 2] *= 0.78
    part[high // 2, :] *= 0.78
    part[[0, -1], :] *= 0.7
    part[:, [0, -1]] *= 0.7
    part = Image.fromarray(part.astype(np.uint8))
    part = part.quantize(palette, dither=Image.Dither.NONE)
    colors = np.array(part.getpalette()[: palette * 3]).reshape(-1, 3)
    index = np.array(part)
    cells = np.zeros((4, wide, high), int)
    for y, z in np.ndindex(wide, high):
        cells[:, y, z] = index[high - 1 - z, y] + 1
    chunk = lambda kind, body: kind + struct.pack("<II", len(body), 0) + body
    ink = [tuple(map(int, color)) for color in colors]
    at = np.argwhere(cells)
    body = chunk(b"SIZE", struct.pack("<III", *cells.shape))
    body += chunk(b"XYZI", struct.pack("<I", len(at)) + b"".join(bytes([*map(int, a), int(cells[tuple(a)])]) for a in at))
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in ink).ljust(1024, b"\0"))
    whole = b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body
    return whole, json.dumps({"size": list(cells.shape), "points": {}}) + "\n"


def main(levels, pack):
    papers = Path(pack) / "papers"
    papers.mkdir(exist_ok=True)
    for hand in letters.HANDS:
        letters.save(hand, papers)
    sheets = [make() for make in pages.ALL]
    if levels != "-":
        for make in (factory_floor_plan, forest_walking_map, dam_blueprint, moor_range_card, carpathia_weather_page, quarry_haul_plan):
            sheets.append(make(Land(Path(levels) / f"{make.__name__.split('_')[0]}.txt")))
    for sheet in sheets:
        model, points = folded(sheet.name, sheet.save(papers), 24)
        folder = Path(pack) / "items" / sheet.name
        folder.mkdir(exist_ok=True)
        (folder / f"{sheet.name}.vox").write_bytes(model)
        (folder / f"{sheet.name}.points.json").write_text(points)


if __name__ == "__main__":
    main(*sys.argv[1:])
