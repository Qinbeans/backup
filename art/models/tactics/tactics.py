"""tactics.py NPCS [PICTURE]: gives everybody who fights as they were taught the clips for that: a sprint, a knee to aim and
shoot from, and those who were taught nothing the one for when something goes wrong. They are made in ../people.py, and only
these are put into the models that are there, so that nothing else of them changes. Whoever is made anew has them already,
but then run this again for those who have the clips of another."""
import importlib.util
import json
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE.parent))
import people
import posing

TAUGHT = ("duck", "sprint", "kneel_aim", "kneel_shoot")


def loaded(name):
    spec = importlib.util.spec_from_file_location(name.replace("/", "_"), HERE.parent / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


raider = loaded("raider/make")
square = people.armed(raider.b, people.DRILLED, raider.arms, raider.seen_from, raider.b.die)
low = people.armed(raider.b, people.CALM, raider.arms, raider.seen_from, raider.b.die)
bandit = posing.bandit(5)
loose = people.unarmed(bandit, bandit.die)
WHO = {
    "raider": (square, TAUGHT), "elite_raider": (square, TAUGHT), "solenya": (low, TAUGHT), "engineer_guard": (low, TAUGHT),
    "bandit_rifle": (square, ("fumble",)), "bandit": (loose, ("fumble",)),
}

for who, (clips, names) in WHO.items():
    path = Path(sys.argv[1]) / who / f"{who}.rig.json"
    text = path.read_text()
    rig = json.loads(text)
    has = {part["name"] for part in rig["parts"]}
    for name in names:
        clip = clips[name]
        missing = {track["part"] for track in clip["tracks"]} - has
        assert not missing, (who, name, missing)
        rig["clips"][name] = clip
    path.write_text(json.dumps(rig, default=float) + ("\n" if text.endswith("\n") else ""))
    print(who, *names)
