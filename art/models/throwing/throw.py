"""throw.py NPCS: gives everybody who throws grenades the clip `throw`. The gun stays in the right hand,
and the left arm does it. It takes one second until the grenade leaves the hand, however long the warning
is, and half a second more. Run it again after one of them was made anew. The clip that is there already
is made anew too."""
import json
import sys
from pathlib import Path

WHO = ("raider", "elite_raider", "hunter", "bandit")
LEAVES, ENDS = 1.0, 1.5

# How each part is turned at which moment, in degrees around x, y and z.
ARM = [(0, (25, 0, 0)), (0.18, (48, 0, -34)), (0.36, (52, 0, -36)), (0.62, (150, 0, 12)), (1.0, (196, 0, 14)),
       (1.10, (104, 0, 0)), (1.24, (50, 0, -14)), (1.5, (40, 0, -20))]
FOREARM = [(0, (50, 0, 0)), (0.18, (96, 0, 0)), (0.36, (88, 0, 0)), (0.62, (76, 0, 0)), (1.0, (62, 0, 0)),
           (1.10, (12, 0, 0)), (1.24, (30, 0, 0)), (1.5, (70, 0, 0))]
# On top of how they stand when they aim.
TORSO = [(0, (0, 0, 0)), (0.36, (-3, 0, 6)), (0.62, (8, 0, 34)), (1.0, (12, 0, 44)), (1.12, (-13, 0, -14)),
         (1.28, (-10, 0, -10)), (1.5, (0, 0, 0))]


def track(part, keys):
    return {"part": part, "keys": [[at, list(map(float, turn))] for at, turn in keys]}


def more(keys, by):
    return [(at, [a + b for a, b in zip(turn, by)]) for at, turn in keys]


def throw(clips):
    first = {one["part"]: one for one in clips["aim"]["tracks"]}
    tracks = []
    for part, one in sorted(first.items()):
        rest = one["keys"][0][1]
        if part == "arm_left":
            tracks.append(track(part, ARM))
        elif part == "forearm_left":
            tracks.append(track(part, FOREARM))
        elif part == "hand_left":
            tracks.append(track(part, [(0, (0, 0, 0))]))
        elif part == "torso":
            tracks.append({**one, **track(part, more(TORSO, rest)), **({"positions": one["positions"][:1]} if "positions" in one else {})})
        elif part == "head":
            # It keeps looking there.
            tracks.append(track(part, more([(at, (-x, -y, -z)) for at, (x, y, z) in TORSO], rest)))
        else:
            tracks.append({**one, "keys": one["keys"][:1], **({"positions": one["positions"][:1]} if "positions" in one else {})})
    return {"duration": ENDS, "loop": False, "tracks": tracks}


for who in WHO:
    path = Path(sys.argv[1]) / who / f"{who}.rig.json"
    text = path.read_text()
    rig = json.loads(text)
    rig["clips"]["throw"] = throw(rig["clips"])
    path.write_text(json.dumps(rig) + ("\n" if text.endswith("\n") else ""))
