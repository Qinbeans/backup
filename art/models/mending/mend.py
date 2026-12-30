"""Gives the bosses the clip `mend`: down on one knee, a hand at the wound, and up again at the end. Whoever has a gun
keeps it in his right hand. The others start as they do when they die, which is what the body, what they carry and the
arm that holds it are taken from. Run it again after one of them was made anew: mend.py NPCS [NAMES [PICTURE]], with the
folder that has all of them in it, and the names with commas between them."""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent))
import giant
import posing

# When each is on its knees as it dies, in seconds, and whether its left hand is free. Whoever holds something before
# himself with it has no room there for a foot, and is down on both knees.
WHO = {"breaker": (0.4, True), "raw_tank": (0.57, False)}
# The part that is the gun, how that is turned, and where its grip is, as seen from the body: beside the right thigh.
ARMED = {"gunner": ("gun", (-12, 0, -4), (24, 9, 45)), "rick": ("tube", (-14, 0, -4), (24, 9, 42)), "engineer": ("gun", (-9, 0, -4), (24, 9, 47))}
# It is down after so long, and starts to get up so long before the end.
DOWN, UP, LASTS = 0.6, 0.7, 5.0
# The left foot in front of it, and the right knee on the floor.
LEGS = {"leg_left": (78, 0, 0), "shin_left": (-78, 0, 0), "leg_right": (0, 0, 0), "shin_right": (-94, 0, 0),
        "foot_left": (0, 0, 0), "foot_right": (30, 0, 0)}
KNEES = {f"{part}_{side}": (turn, 0, 0) for side in ("left", "right") for part, turn in (("leg", 0), ("shin", -92), ("foot", -24))}
# The hand goes round and round at its chest.
HAND = {"arm_left": ((34, 0, -14), (6, 0, 5)), "forearm_left": ((74, 0, -52), (12, 0, 7))}
TURNS = 0.9
# The same for those with a gun: the body, the feet, and where the left fist is.
KNEELS, SINKS = (-14, 0, 0), (0, -6, -15.5)
STEP_BACK, LIFT = (10, -22, 2.2, -62), 5
WOUND, AROUND = (2, 15, 53), (2.5, 0, 2.5)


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


def armed(rig, make, piece, tilt, grip):
    """The left foot stays where it is, and the right one steps back."""
    him, stands = getattr(make, "him", None) or make.who, {t["part"]: t for t in rig["clips"]["stand"]["tracks"]}
    first = lambda name, what: np.array(stands[name][what][0][1], float)
    rests = next(p for p in make.parts if p.name == piece).joint
    body, moved, gun, at_gun = first("torso", "keys"), first("torso", "moves"), first(piece, "keys"), first(piece, "moves") + rests
    fore = make.turned(*gun) @ np.array(make.TOP if piece == "tube" else make.FORE, float) + at_gun
    n, places = round(LASTS * make.b.POSES), []
    keys = {name: [] for name in ("torso", "move", "head", "foot_left", "foot_right", "gun", "at", "left")}
    for i in range(n + 1):
        at = i / n * LASTS
        soft = lambda t: (lambda t: t * t * (3 - 2 * t))(min(1, max(0, t)))
        down = min(soft(at / DOWN), soft((LASTS - at) / UP))
        # The foot is there before the knee is down, and leaves after that is up.
        back = min(soft(at / (DOWN * 0.7)), soft((LASTS - at) / (UP * 0.7)))
        busy, round_ = np.sin(at * TURNS * 2 * np.pi), np.cos(at * TURNS * 2 * np.pi)
        mix = lambda a, b, part=down: np.array(a, float) * (1 - part) + np.array(b, float) * part
        now = {
            "torso": mix(body, np.array(KNEELS) + (1.5 * busy, 0, 0)), "move": mix(moved, SINKS), "head": mix((0, 0, 0), (-10 + 3 * busy, 0, 8)),
            "foot_left": np.array((-10, 4, 0, 0.0)), "foot_right": mix((10, -4, 0, 0), STEP_BACK, back) + (0, 0, LIFT * np.sin(np.pi * back), 0),
            "gun": mix(gun, tilt), "at": mix(at_gun, grip), "left": mix(fore, np.array(WOUND) + np.array(AROUND) * (busy, 0, round_)),
        }
        for name, value in now.items():
            keys[name].append((i / n, value))
        places.append((i / n, now["at"] - rests))

    def holds(body, now):
        fists = {"right": (now.pop("at"), (1.0, -0.6, -0.4)), "left": (now.pop("left"), (-0.8, -0.3, -0.8))}
        return {"head": now["head"], piece: now["gun"]} | him.reaches(body, fists)

    clip = giant.held(him.walker.posed(LASTS, keys, False, n, holds), piece, places)
    # Whatever else is on him stays as it is while he stands.
    done = {t["part"] for t in clip["tracks"]}
    clip["tracks"] += [{what: own if what == "part" else own[:1] for what, own in t.items()} for name, t in stands.items() if name not in done]
    return clip


def main():
    out, views = Path(sys.argv[1]), [(0.3, 40), (2.0, 0), (2.0, 90), (2.5, 215), (2.5, 40), (4.7, 40)]
    for name in sys.argv[2].split(",") if len(sys.argv) > 2 else [*WHO, *ARMED]:
        spec = importlib.util.spec_from_file_location(f"{name}_make", HERE.parent / name / "make.py")
        make = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(make)
        path = out / name / f"{name}.rig.json"
        rig = json.loads(path.read_text())
        rig["clips"]["mend"] = armed(rig, make, *ARMED[name]) if name in ARMED else mending(rig, make.parts, *WHO[name])
        path.write_text(json.dumps(rig, default=float))
        if len(sys.argv) > 3:
            posing.sheet.palette = list(make.b.PALETTE)
            posing.sheet(f"{sys.argv[3]}-{name}.png", make.parts, rig["clips"], [("mend", *v) for v in views], 3, 104)


if __name__ == "__main__":
    main()
