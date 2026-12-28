"""What the bosses sound like: men with a chest as large as a barrel, whose steps shake the floor. They are heard long before they are seen."""
import numpy as np

import injuries
from npcs import band, breath, clank, flesh, voice
from synth import R, Bench

BARREL = ((250, 1.0), (610, 0.7), (1450, 0.22))                        # the throat of somebody that large
IRON = ((230, 1.0), (520, 0.8), (980, 0.30))                           # and behind a cloth and a collar


def slower(x, by):
    """The same from a larger body."""
    n = int(len(x) * by)
    return np.interp(np.linspace(0, len(x) - 1, n), np.arange(len(x)), x)


def ground(b, at, much):
    """What it does to the floor."""
    b.add(at, b.thump(78, 27, 0.13), 1.1 * much).add(at, b.burst(60, 420, 0.05), 0.8 * much)
    return b.add(at + 0.02, b.rattle(0.22, 500, 3200, 9), 0.13 * much)


def step(seed, k):
    b = Bench(0.8, seed)
    return ground(b, 0, 1.0).add(0, b.burst(200, 1500, 0.018), 0.35).hall(0.28, 0.2).y


def breaker_breathe(seed):
    """Through the bars before his mouth."""
    b = Bench(1.9, seed)
    b.add(0, breath(b, 0.7, 220, 1300, 0.6, 0.5), 0.8).add(0.85, breath(b, 0.9, 160, 900, 0.25, 0.5), 1.0)
    return b.add(0.85, voice(b, 0.7, b.vary(56), 44, BARREL, 0.9, 0.15), 0.6).add(0.9, b.metal(900, 4200, 0.02, 16), 0.05).y


def roar(b, seconds, start, high, end):
    """Up, and down again: two throats that are not quite one."""
    up, down = seconds * 0.35, seconds * 0.72
    for off, much in ((1.0, 1.0), (1.03, 0.6)):
        b.add(0, voice(b, up + 0.08, start * off, high * off, BARREL, 0.9, 0.10), 0.9 * much)
        b.add(up, voice(b, down, high * off, end * off, BARREL, 1.0, 0.04), 1.2 * much)
    return b.add(up * 0.5, breath(b, seconds * 0.8, 300, 2200, 0.4), 0.35).drive(1.7)


def breaker_notice(seed):
    b = Bench(1.9, seed)
    return roar(b, b.vary(1.1), 62, 98, 50).hall(0.45, 0.3).y


def breaker_brace(seed):
    """The long one. Whoever hears it has a second to be somewhere else. Then his foot scrapes."""
    b = Bench(1.7, seed)
    roar(b, 0.75, 70, 132, 74)
    for at in (0.55, 0.78):
        b.add(at, b.scrape(0.14, 180, 1600, 60, 0.4), 0.8)
    return b.hall(0.5, 0.35).y


def breaker_wind_up(seed):
    b = Bench(1.0, seed)
    return b.add(0, breath(b, 0.45, 220, 1500, 0.8), 0.6).add(0.3, voice(b, 0.6, 52, 88, BARREL, 0.9, 0.35), 1.0).y


def breaker_swing(seed):
    """So much iron takes a while to come round."""
    b = Bench(0.8, seed)
    b.add(0, breath(b, b.vary(0.5), 70, 380, 0.45), 1.6).add(0.06, breath(b, 0.38, 380, 1300, 0.5), 0.5)
    return b.add(0, voice(b, 0.42, 112, 60, BARREL, 1.0, 0.02), 0.8).y


def breaker_hit(seed):
    b = Bench(0.9, seed)
    b.add(0, b.thump(120, 32, 0.12), 1.3).add(0, b.burst(90, 900, 0.04), 1.1).add(0.004, b.metal(330, 2600, 0.05, 30), 0.25)
    return b.drive(2.0).hall(0.25, 0.15).y


def breaker_crash(seed):
    """Into a wall with all of him, and something comes down."""
    b = Bench(1.9, seed)
    ground(b, 0, 1.3).add(0, b.metal(240, 3400, 0.16, 46), 0.7).add(0.01, b.burst(150, 2400, 0.05), 0.8)
    b.add(0.08, voice(b, 0.8, 96, 46, BARREL, 1.0, 0.02), 0.8)
    return b.add(0.15, b.crunch(0.8, 400, 4200, 46, 0.01, 0.5, 0.012), 0.35).drive(1.5).hall(0.45, 0.3).y


def breaker_hurt(seed):
    b = Bench(0.7, seed)
    return b.add(0, voice(b, b.vary(0.42), b.vary(98), 62, BARREL, 0.85, 0.015), 1.0).add(0.3, breath(b, 0.28, 300, 1600, 0.2), 0.25).y


def falls(b, at):
    """All of him, on his knees and then on the floor."""
    ground(b, at, 0.7)
    ground(b, at + 0.75, 1.5)
    return b


def breaker_die(seed):
    b = Bench(3.4, seed)
    roar(b, 1.1, 88, 104, 34)
    falls(b, 0.75).add(1.5, b.metal(260, 3600, 0.2, 44), 0.6)
    return b.add(2.0, breath(b, 1.1, 160, 800, 0.1, 0.5), 0.5).hall(0.45, 0.3).y


def gunner_breathe(seed):
    b = Bench(1.8, seed)
    b.add(0, breath(b, 0.6, 180, 700, 0.6, 0.7), 0.8).add(0.75, breath(b, 0.85, 140, 560, 0.25, 0.7), 1.0)
    return b.add(b.vary(0.4), b.rattle(0.2, 2200, 7000, 6), 0.08).y    # the belt


def gunner_notice(seed):
    """A short word, or what is left of one, and the belt is pulled in."""
    b = Bench(1.6, seed)
    b.add(0, voice(b, 0.22, 84, 104, IRON, 0.7, 0.02), 1.0).add(0.27, voice(b, 0.5, 98, 56, IRON, 0.9, 0.02), 1.1)
    return b.add(0.85, b.rattle(0.24, 1300, 6500, 14), 0.5).add(1.12, b.clack(620, 0.03, 0.8), 0.9).hall(0.4, 0.25).y


def whir(b, seconds, speeds, loud):
    """The barrels, going round."""
    n = int(seconds * R)
    t = np.linspace(0, 1, n)
    speed = np.interp(t, *zip(*speeds))
    turn = np.cumsum(speed) / R
    x = 0.6 * np.sin(2 * np.pi * turn * 3) + 0.35 * np.sin(2 * np.pi * turn * 9.02) + 0.2 * np.sin(2 * np.pi * turn * 14.1)
    x += 0.35 * band(b.noise(seconds)[:n], 700, 5200) * (0.5 + 0.5 * np.sin(2 * np.pi * turn * 3))
    return x * np.interp(t, *zip(*loud))


def gunner_spin_up(seed):
    """As long as it takes him to aim: a clunk, and then higher and higher."""
    b = Bench(1.6, seed)
    b.add(0, b.clack(480, 0.03, 0.9), 0.9).add(0.03, b.metal(500, 3600, 0.05, 30), 0.3)
    return b.add(0.08, whir(b, 1.4, ((0, 8), (0.35, 60), (1, 230)), ((0, 0), (0.15, 0.5), (1, 1.0))), 0.9).drive(1.3).y


def gunner_fire(seed):
    """One shot of many: a heavy round, close to the next one."""
    b = Bench(0.9, seed)
    b.add(0, b.burst(1800, 13000, 0.005, 0.0001), 0.9).add(0, b.burst(320, 1300, 0.07, 0.0003), 2.2).add(0.001, b.burst(600, 6500, 0.045, 0.0003), 0.7)
    b.add(0, b.thump(120, 42, 0.09), 0.6).drive(2.0)
    return b.add(0.03, b.rattle(0.06, 1500, 7000, 5), 0.15).hall(0.42, 0.2).drive(1.3).y


def gunner_hurt(seed):
    b = Bench(0.7, seed)
    return b.add(0, voice(b, b.vary(0.38), b.vary(92), 58, IRON, 0.9, 0.015), 1.0).add(0.1, b.rattle(0.2, 1800, 6500, 7), 0.12).y


def gunner_die(seed):
    b = Bench(3.6, seed)
    b.add(0, voice(b, 1.3, 90, 34, IRON, 1.0, 0.03), 1.1).add(0.2, whir(b, 1.6, ((0, 190), (1, 6)), ((0, 0.8), (1, 0))), 0.4)
    falls(b, 0.75).add(0.8, b.metal(400, 4200, 0.12, 40), 0.7)
    return b.add(1.55, b.rattle(0.7, 1600, 7500, 30), 0.35).hall(0.45, 0.3).y


def heave(seed):
    return slower(injuries.heave(seed), 1.12)


def grunt(seed):
    return slower(injuries.grunt(seed), 1.32)


BOTH = {"clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50), "heave": (heave, 4, 0.45), "grunt": (grunt, 5, 0.55)}
# How many of each, and how loud at most.
SOUNDS = {
    "breaker": BOTH | {"breathe": (breaker_breathe, 4, 0.50), "notice": (breaker_notice, 2, 0.90), "brace": (breaker_brace, 2, 0.95), "wind_up": (breaker_wind_up, 2, 0.80), "swing": (breaker_swing, 3, 0.80), "hit": (breaker_hit, 2, 0.95), "crash": (breaker_crash, 2, 0.95), "hurt": (breaker_hurt, 4, 0.60), "die": (breaker_die, 1, 0.95)},
    "gunner": BOTH | {"breathe": (gunner_breathe, 4, 0.45), "notice": (gunner_notice, 2, 0.85), "spin_up": (gunner_spin_up, 2, 0.85), "fire": (gunner_fire, 4, 0.90), "hurt": (gunner_hurt, 4, 0.60), "die": (gunner_die, 1, 0.95)},
}
STEPS = {"breaker": (step, 5, 0.90), "gunner": (step, 5, 0.90)}
