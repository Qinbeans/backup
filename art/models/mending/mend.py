"""Gives the bosses the clip `mend`: down on one knee, a hand at the wound, and up again at the end. It starts as they
do when they die, which is what the body, what they carry and the arm that holds it are taken from. Run it again after
one of them was made anew: mend.py NPCS [PICTURE], with the folder that has all of them in it."""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent))
import posing

# When each is on its knees as it dies, in seconds, and whether its left hand is free. Whoever holds something before
# himself with it has no room there for a foot, and is down on both knees.
WHO = {"breaker": (0.4, True), "gunner": (0.5, True), "rick": (0.52, True), "raw_tank": (0.57, False), "engineer": (0.5, True)}
# It is down after so long, and starts to get up so long before the end.
DOWN, UP, LASTS = 0.6, 0.7, 5.0
# The left foot in front of it, and the right knee on the floor.
LEGS = {"leg_left": (78, 0, 0), "shin_left": (-78, 0, 0), "leg_right": (0, 0, 0), "shin_right": (-94, 0, 0),
        "foot_left": (0, 0, 0), "foot_right": (30, 0, 0)}
KNEES = {f"{part}_{side}": (turn, 0, 0) for side in ("left", "right") for part, turn in (("leg", 0), ("shin", -92), ("foot", -24))}
# The hand goes round and round at its chest.
HAND = {"arm_left": ((34, 0, -14), (6, 0, 5)), "forearm_left": ((74, 0, -52), (12, 0, 7))}
TURNS = 0.9


def line(keys, at):
    return np.array([np.interp(at, [k[0] for k in keys], [k[1][i] for k in keys]) for i in range(3)])


def mending(rig, parts, kneels, is_free):
    dies = {t["part"]: t for t in rig["clips"]["die"]["tracks"]}
    stands = {t["part"]: t for t in rig["clips"]["stand"]["tracks"]}
    nothing = [[0, [0, 0, 0]]]
    names, tracks = [p["name"] for p in rig["parts"]], []
    steps = [i / 10 for i in range(round(LASTS * 10) + 1)]
    lean = line(dies["torso"]["keys"], kneels)[0]
    for name in names:
        if name not in dies and name not in stands and name not in LEGS:
            continue
        rests = lambda what: line(stands.get(name, {}).get(what, nothing), 0)
        kneeled = lambda what: line(dies.get(name, {}).get(what, nothing), kneels)
        keys, moves = [], []
        for at in steps:
            down = min(1, at / DOWN, (LASTS - at) / UP)
            down = down * down * (3 - 2 * down)
            turn, busy = kneeled("keys"), np.sin(at * TURNS * 2 * np.pi)
            if name in LEGS:
                turn = np.array((LEGS if is_free else KNEES)[name], float) - ((lean, 0, 0) if name.startswith("leg") else (0, 0, 0))
            elif name in HAND and is_free:
                middle, wide = np.array(HAND[name], float)
                turn = middle + wide * (busy, 0, np.cos(at * TURNS * 2 * np.pi))
            elif name == "head":
                turn = np.array((-16 + 3 * busy, 0, 8 if is_free else 0), float)
            elif name == "torso":
                turn = turn + (1.5 * busy, 0, 0)
            keys.append([at, (rests("keys") * (1 - down) + turn * down).round(2).tolist()])
            moves.append([at, (rests("moves") * (1 - down) + (kneeled("moves") if name != "torso" else np.array((0, 0, -22.0))) * down).round(3).tolist()])
        track = {"part": name, "keys": keys}
        if name == "torso" or "moves" in dies.get(name, {}) or "moves" in stands.get(name, {}):
            track["moves"] = moves
        tracks.append(track)
    clip = {"duration": LASTS, "loop": False, "tracks": tracks}
    # What it carries may lie on the floor, and does not lift it.
    limbs = [p for p in parts if p.name in LEGS or p.name in ("torso", "head")]
    return posing.laid(limbs, clip, "torso")


def main():
    out, cells, views = Path(sys.argv[1]), [], [(0.3, 40), (2.0, 0), (2.0, 90), (2.5, 215), (2.5, 40), (4.7, 40)]
    for name, (kneels, is_free) in WHO.items():
        spec = importlib.util.spec_from_file_location(f"{name}_make", HERE.parent / name / "make.py")
        make = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(make)
        path = out / name / f"{name}.rig.json"
        rig = json.loads(path.read_text())
        rig["clips"]["mend"] = mending(rig, make.parts, kneels, is_free)
        path.write_text(json.dumps(rig, default=float))
        if len(sys.argv) > 2:
            posing.sheet.palette = list(make.b.PALETTE)
            posing.sheet(f"{sys.argv[2]}-{name}.png", make.parts, rig["clips"], [("mend", *v) for v in views], 3, 104)


if __name__ == "__main__":
    main()
