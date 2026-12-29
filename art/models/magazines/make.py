"""make.py PACK: larger and smaller magazines, made from the one that is a piece of its gun. Their upper end stays
the same, so that they sit in the gun as that one does, with its round on top. Run it again when that one changes.

A line in ALL makes one: how much longer or shorter it is, or how large its drum. Its folder in the pack needs a
magazine.json beside that, and `../rounds/make.py` has its tile. One voxel is 2.5 mm; x right, y to the muzzle, z up."""
import json
import math
import struct
import sys
from pathlib import Path

# The gun, whose piece `magazine` it is made from, how many of its lowest layers are the foot, and how far
# it leans ahead for each layer further down.
G9 = ("g9", 3, -0.42)
SMG9 = ("smg9", 14, 0.17)
STANAG = ("mk4", 12, 0.24)
MK7 = ("mk7", 10, 0.17)
SABA = ("saba", 16, 0.62)

# Layers more, or fewer. Of a drum also half its width.
ALL = {
    "g9_17_round_magazine": (G9, 4, None),
    "g9_33_round_magazine": (G9, 34, None),
    "g9_drum_magazine": (G9, 5, 19),
    "smg9_15_round_magazine": (SMG9, -26, None),
    "smg9_drum_magazine": (SMG9, -26, 19),
    "stanag_20_round_magazine": (STANAG, -22, None),
    "stanag_40_round_magazine": (STANAG, 20, None),
    "stanag_drum_magazine": (STANAG, -26, 23),
    "mk7_10_round_magazine": (MK7, -24, None),
    "mk7_25_round_magazine": (MK7, 14, None),
    "mk7_drum_magazine": (MK7, -26, 26),
    "saba_5_round_magazine": (SABA, -20, None),
    "saba_10_round_magazine": (SABA, 14, None),
    "saba_drum_magazine": (SABA, -16, 32),
}


def read(path, number):
    """The voxels of one of the models in a file, each with its colour, and the size of that."""
    data, at, sizes, models, palette = path.read_bytes(), 20, [], [], None
    while at < len(data):
        name, (long, _) = data[at:at + 4], struct.unpack("<II", data[at + 4:at + 12])
        body = data[at + 12:at + 12 + long]
        at += 12 + long
        if name == b"SIZE":
            sizes.append(struct.unpack("<III", body))
        elif name == b"XYZI":
            models.append([tuple(body[i:i + 4]) for i in range(4, len(body), 4)])
        elif name == b"RGBA":
            palette = [tuple(body[i:i + 3]) for i in range(0, 1024, 4)]
    return {(x, y, z): palette[c - 1] for x, y, z, c in models[number]}, sizes[number]


def write(folder, cells, point):
    low = [min(at[i] for at in cells) for i in range(3)]
    size = [max(at[i] for at in cells) - low[i] + 1 for i in range(3)]
    palette = list(dict.fromkeys(cells.values()))
    assert len(palette) < 256 and max(size) < 256
    number = {color: i + 1 for i, color in enumerate(palette)}
    chunk = lambda name, data: name + struct.pack("<II", len(data), 0) + data
    voxels = b"".join(bytes([*(at[i] - low[i] for i in range(3)), number[color]]) for at, color in sorted(cells.items()))
    body = chunk(b"SIZE", struct.pack("<III", *size)) + chunk(b"XYZI", struct.pack("<I", len(cells)) + voxels)
    body += chunk(b"RGBA", b"".join(bytes([*c, 255]) for c in palette).ljust(1024, b"\0"))
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{folder.name}.vox").write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)
    points = {"magazine": [point[i] - low[i] for i in range(3)]}
    (folder / f"{folder.name}.points.json").write_text(json.dumps({"size": size, "points": points}) + "\n")


def longer(cells, foot, lean, more):
    """The upper end stays where it is, and the foot goes down. What is between is what was there, again."""
    made, ahead = {}, lambda layers: round(lean * layers)
    layers = {}
    for (x, y, z), color in cells.items():
        layers.setdefault(z, []).append((x, y, color))
    for z, layer in layers.items():
        if z < foot:
            made |= {(x, y + ahead(more), z - more): color for x, y, color in layer}
        elif z >= foot - min(more, 0):
            made |= {(x, y, z): color for x, y, color in layer}
    again = 12
    for down in range(1, more + 1):
        of = foot + (again - down) % again
        layer, by = layers[of], ahead(of - (foot - down))
        made |= {(x, y + by, foot - down): color for x, y, color in layer}
    return made


def shaded(color, by):
    return tuple(max(0, min(255, round(c * by))) for c in color)


def drum(cells, half):
    """Rounds lie in it as they do in the gun, so it is round when one sees it from the front."""
    foot = min(z for *_, z in cells)
    # Under the middle of the neck where that goes in, and not of its foot, which leans. It is a little
    # deeper than the neck, as the rounds go from one into the other.
    deep = {}
    for _, y, z in cells:
        least, most = deep.get(z, (y, y))
        deep[z] = min(least, y), max(most, y)
    full = max(most - least for z, (least, most) in deep.items() if z > foot + 20)
    into = next(z for z in sorted(deep) if z >= foot + 3 and deep[z][1] - deep[z][0] >= full - 3)
    neck = [at for at in cells if into <= at[2] < into + 5]
    xs, ys = [x for x, *_ in neck], [y for _, y, _ in neck]
    long = max(ys) - min(ys) + 3
    # Between voxels, so that both halves are alike.
    middle, ahead = (min(xs) + max(xs)) / 2, min(ys) - 1
    color = max(set(cells.values()), key=list(cells.values()).count)
    made = {at: c for at, c in cells.items() if at[2] >= into}
    center = into + 2 - half
    for x in range(math.floor(middle - half), math.ceil(middle + half) + 1):
        for z in range(math.floor(center - half), math.ceil(center + half) + 1):
            away, turn = math.hypot(x - middle, z - center), math.atan2(z - center, x - middle)
            if away > half:
                continue
            for y in range(long):
                face = y in (0, long - 1)
                # Hollow, as nobody sees inside.
                if not face and away < half - 2:
                    continue
                shade = 1.0
                if face:
                    # A rim, spokes, and a hub that is wound up.
                    if away > half - 2 or away < half * 0.24:
                        shade = 1.45
                    elif abs(math.sin(turn * 3)) < 0.16:
                        shade = 1.2
                    else:
                        shade = 0.85
                elif y in (1, long - 2) or abs(y - long // 2) < 1:
                    shade = 1.35
                elif round(turn * 12 / math.pi) % 2:
                    shade = 0.8
                made[x, ahead + y, z] = shaded(color, shade)
    return made


def main(pack):
    for name, ((gun, foot, lean), more, round_one) in ALL.items():
        rig = json.loads((pack / "weapons" / gun / f"{gun}.rig.json").read_text())
        piece = next(part for part in rig["parts"] if part["name"] == "magazine")
        file, number = piece["model"].split("#")
        cells, _ = read(pack / "weapons" / gun / file, int(number))
        cells = longer(cells, foot, lean, more)
        if round_one:
            cells = drum(cells, round_one)
        # The gun's point for magazines is not always where its own one is joined to it.
        body = next(part for part in rig["parts"] if part["name"] == piece["parent"])
        spot = body["points"]["magazine"]
        where = [spot[i] - piece["attach"][i] + piece["joint"][i] for i in range(3)]
        write(pack / "magazines" / name, cells, where)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
