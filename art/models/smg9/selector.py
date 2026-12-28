"""Cuts the lever of the SMG9's selector out of its body, so that it can turn. Run it once for a new
smg9.vox: selector.py FOLDER, with smg9.vox and smg9.rig.json in it. Writes smg9_selector.vox."""
import json
import struct
import sys
from pathlib import Path

# On both sides of the body, in its own cells: from the joint forward.
LOW, HIGH = (0, 21, 17), (16, 29, 19)
SIDES = (range(0, 2), range(14, 16))
JOINT = [8, 22, 18]
# Where it points in each position, in degrees up from straight ahead, which is at the red mark.
SAFE, SEMI, AUTO = -80, -40, 0


def chunks(data):
    at = 20
    while at < len(data):
        name, size, inner = struct.unpack("<4sII", data[at:at + 12])
        yield name, data[at + 12:at + 12 + size]
        at += 12 + size + inner


def pack(name, data):
    return name + struct.pack("<II", len(data), 0) + data


def write(path, all_chunks):
    body = b"".join(pack(*c) for c in all_chunks)
    path.write_bytes(b"VOX " + struct.pack("<I", 150) + b"MAIN" + struct.pack("<II", 0, len(body)) + body)


folder = Path(sys.argv[1])
rig_path = folder / "smg9.rig.json"
rig = json.loads(rig_path.read_text())
assert all(part["name"] != "selector" for part in rig["parts"]), "it is cut out already"
parts = list(chunks((folder / "smg9.vox").read_bytes()))
first = next(i for i, (name, _) in enumerate(parts) if name == b"XYZI")
voxels = [parts[first][1][i:i + 4] for i in range(4, len(parts[first][1]), 4)]


def is_lever(v):
    x, y, z, _ = v
    return any(x in side for side in SIDES) and LOW[1] <= y < HIGH[1] and LOW[2] <= z < HIGH[2]


lever = [v for v in voxels if is_lever(v)]
assert len(lever) == 4 * 8 * 2, f"{len(lever)} voxels are not the lever"
rest = [v for v in voxels if not is_lever(v)]
parts[first] = (b"XYZI", struct.pack("<I", len(rest)) + b"".join(rest))
write(folder / "smg9.vox", parts)
size = [b - a for a, b in zip(LOW, HIGH)]
moved = b"".join(bytes([x - LOW[0], y - LOW[1], z - LOW[2], c]) for x, y, z, c in lever)
colours = next(c for c in parts if c[0] == b"RGBA")
write(folder / "smg9_selector.vox",
      [(b"SIZE", struct.pack("<III", *size)), (b"XYZI", struct.pack("<I", len(lever)) + moved), colours])

rig["parts"].append({"name": "selector", "model": "smg9_selector.vox#0", "joint": [a - b for a, b in zip(JOINT, LOW)],
                     "attach": JOINT, "parent": "body"})
rig["clips"]["selector"] = {"duration": 2, "loop": False, "tracks": [
    {"part": "selector", "keys": [[i, [up, 0, 0]] for i, up in enumerate((SAFE, SEMI, AUTO))]}]}
rig_path.write_text(json.dumps(rig) + "\n")
