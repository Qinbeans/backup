"""make.py PACK: every gun, case, footstep and enemy, as small PS1-like WAV files, where the game looks for them."""
import sys
from inspect import signature
from pathlib import Path
from zlib import crc32

import soundfile as sf

import dna
import eight_six
import guns
import k_rifles
import long_rifles
import quiet
import rifles
import engineer
import raw_tank
from blasts import SOUNDS as BLASTS
from bosses import SOUNDS as BOSSES
from bosses import STEPS as BOSS_STEPS
from dna import SOUNDS as DNA
from echo import PLACES, echo
from eight_six import SOUNDS as EIGHT_SIX
from guns import SOUNDS, case
from hammer import SOUNDS as SWUNG
from injuries import MASKED
from injuries import SOUNDS as INJURIES
from k_rifles import SOUNDS as K_RIFLES
from launchers import SOUNDS as LAUNCHERS
from long_rifles import SOUNDS as LONG
from machines import MACHINES
from muffled import muffled
from npcs import STEPS as NPC_STEPS
from npcs import DEER, WELDER, portal_hum, portal_open, portal_through, round_click, rustle, swarm
from people import BANDIT, DEAN, HUNTER, RAIDER, WORKER
from people import STEPS as PEOPLE_STEPS
from pressed import pressed
from quiet import SOUNDS as QUIET
from rifles import SOUNDS as RIFLES
from shop import deal, notice, refusal
from slapped import slapped
from steps import FLOOR, land, step
from strike import SOUNDS as STRIKE
from synth import ps1, trim
from wind import gust

# Every gun that can take a silencer or has one, and how its open shot sounds.
SHOTS = guns.SHOT | rifles.SHOT | dna.SHOT | long_rifles.SHOT | k_rifles.SHOT | quiet.SHOT | eight_six.SHOT
# The files of silenced shots were as loud as steps when heard, however high their peak is.
PRESSED = 8
# A slap is shorter and has less below it, so that it takes more to be as loud as the others.
SLAP_PRESSED = 17
LOUD = {"fire": 0.97, "fire_last": 0.97, "fire_far": 0.80, "pump": 0.62, "slide_forward": 0.55, "slide_back": 0.50, "magazine_in": 0.50, "shell_in": 0.46, "magazine_out": 0.40, "stock": 0.45, "dry_fire": 0.38, "selector": 0.30, "optic": 0.24, "trigger": 0.20, "draw": 0.30, "look_over": 0.26}


def save(folder, name, y, loud, rate=22050):
    folder.mkdir(parents=True, exist_ok=True)
    y, rate = ps1(y, rate, loud)
    sf.write(folder / f"{name}.wav", trim(y, rate), rate, subtype="PCM_16")


def names(name, count):
    return [name] if count == 1 else [f"{name}_{k + 1}" for k in range(count)]


def main(out):
    seed = lambda *what: crc32("/".join(map(str, what)).encode())
    for gun, sounds in (SOUNDS | RIFLES | DNA | LONG | K_RIFLES | QUIET | EIGHT_SIX | LAUNCHERS).items():
        for name, (make, count) in sounds.items():
            for k, n in enumerate(names(name, count)):
                save(out / "weapons" / gun / "sounds", n, make(gun, seed(gun, name, k)), LOUD[name])
    for gun, shot in SHOTS.items():
        for k in range(4):
            quieter = slapped(shot, k) if gun in EIGHT_SIX else muffled(shot, seed(gun, "fire_muffled", k))
            save(out / "weapons" / gun / "sounds", f"fire_muffled_{k + 1}", pressed(quieter, SLAP_PRESSED if gun in EIGHT_SIX else PRESSED), 0.97)
    for kind, loud in (("brass", 0.30), ("shell", 0.28)):
        for k in range(3):
            save(out / "sounds/cases", f"{kind}_{k + 1}", case(kind, seed(kind, k)), loud)
    for npc, sounds in (("bandit", BANDIT), ("raider", RAIDER), ("hunter", HUNTER), ("dean", DEAN), ("worker", WORKER), ("welder", WELDER), ("deer", DEER), ("raw_tank", raw_tank.SOUNDS), ("engineer", engineer.SOUNDS), *BOSSES.items(), *MACHINES.items()):
        for name, (make, count, loud) in sounds.items():
            for k, n in enumerate(names(name, count)):
                told = (seed(npc, name, k), k)[: len(signature(make).parameters)]
                save(out / f"npcs/{npc}/sounds", n, make(*told), loud)
    for npc, (make, count, loud) in (NPC_STEPS | PEOPLE_STEPS | BOSS_STEPS | {"raw_tank": (raw_tank.step, 5, 0.90), "engineer": (engineer.step, 5, 0.85)}).items():
        for k, n in enumerate(names("step", count)):
            save(out / f"npcs/{npc}/sounds", n, make(seed(npc, "step", k), k), loud)
    for folder, sounds, masked in (("sounds/injuries", INJURIES, False), ("npcs/welder/sounds", MASKED, True), *((f"npcs/{one}/sounds", MASKED, False) for one in ("bandit", "raider", "hunter", "dean"))):
        for name, (make, count, loud) in sounds.items():
            for k, n in enumerate(names(name, count)):
                save(out / folder, n, make(seed("injuries", masked, name, k), masked), loud)
    save(out / "sounds/portal", "open", portal_open(seed("portal", "open")), 0.80)
    save(out / "sounds/portal", "hum", portal_hum(seed("portal", "hum")), 0.45, 11025)
    save(out / "sounds/portal", "through", portal_through(seed("portal", "through")), 0.85)
    save(out / "sounds/portal", "swarm", swarm(seed("swarm")), 0.90)
    for k in range(3):
        save(out / "sounds/search", f"rustle_{k + 1}", rustle(seed("rustle", k)), 0.35)
        save(out / "sounds/search", f"round_{k + 1}", round_click(seed("round", k)), 0.30)
    for thing, sounds in SWUNG.items():
        for name, (make, count, loud) in sounds.items():
            for k, n in enumerate(names(name, count)):
                save(out / "weapons" / thing / "sounds", n, make(seed(thing, name, k)), loud)
    for folder, sounds in (("strike", STRIKE), ("blasts", BLASTS)):
        for name, (make, count, loud) in sounds.items():
            for k, n in enumerate(names(name, count)):
                save(out / "sounds" / folder, n, make(seed(folder, name, k)), loud)
    save(out / "sounds/shop", "deal", deal(seed("shop", "deal")), 0.45)
    save(out / "sounds/shop", "refusal", refusal(seed("shop", "refusal")), 0.35)
    save(out / "sounds/shop", "notice", notice(seed("shop", "notice")), 0.4)
    for k in range(4):
        save(out / "sounds/wind", f"gust_{k + 1}", gust(seed("wind", k)), 0.50, 11025)
    for place in PLACES:
        for soft in (False, True):
            for k in range(4):
                name = f"{place}_soft" if soft else place
                save(out / "sounds/echo", f"{name}_{k + 1}", echo(place, seed("echo", name, k), soft), 0.95)
    for floor in FLOOR:
        for k in range(6):
            save(out / "sounds/steps", f"{floor}_walk_{k + 1}", step(floor, seed(floor, "walk", k)), 0.40, 11025)
            save(out / "sounds/steps", f"{floor}_run_{k + 1}", step(floor, seed(floor, "run", k), True), 0.58, 11025)
        for k in range(2):
            save(out / "sounds/steps", f"{floor}_land_{k + 1}", land(floor, seed(floor, "land", k)), 0.75, 11025)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
