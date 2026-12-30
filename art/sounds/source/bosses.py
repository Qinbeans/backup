"""What the bosses sound like: men with a chest as large as a barrel, whose steps shake the floor. They are heard long before they are seen."""
import numpy as np

import injuries
from npcs import band, breath, clank, flesh, hiss, rustle, voice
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


WIDE = ((210, 1.0), (560, 0.8), (1150, 0.28))                          # through a beard and a scarf


def rick_breathe(seed):
    b = Bench(1.8, seed)
    b.add(0, breath(b, 0.6, 200, 1000, 0.6, 0.6), 0.8).add(0.8, breath(b, 0.8, 150, 760, 0.25, 0.6), 1.0)
    return b.add(b.vary(0.3), b.metal(700, 3000, 0.02, 14), 0.06).y    # the plates


TUNE = ((0, 0.55, 73.4), (0.6, 0.55, 87.3), (1.2, 0.95, 98.0), (2.3, 0.45, 87.3), (2.8, 0.45, 82.4), (3.3, 1.5, 73.4))


def rick_tune(seed):
    """Hummed with a closed mouth, slowly, and never quite the same. One hears it through the clouds."""
    b = Bench(5.8, seed)
    lower = 1.0 if seed % 2 == 0 else 0.891
    for at, lasts, tone in TUNE:
        tone *= lower
        b.add(b.vary(at) if at else 0, voice(b, lasts, tone * 0.985, tone, ((170, 1.0), (330, 0.7), (700, 0.10)), 0.5, 0.004), 1.0)
    return b.hall(0.6, 0.35).y


def rick_notice(seed):
    b = Bench(1.7, seed)
    b.add(0, voice(b, 0.3, 92, 120, WIDE, 0.8, 0.02), 1.1).add(0.36, voice(b, 0.8, 116, 62, WIDE, 0.9, 0.03), 1.2)
    return b.drive(1.4).hall(0.5, 0.3).y


def rick_brace(seed):
    """The warning: the thick end of the tube comes down, a shell is pulled out, and it slides in."""
    b = Bench(1.9, seed)
    b.add(0.05, b.thump(140, 60, 0.06), 0.9).add(0.05, b.metal(300, 2600, 0.12, 36), 0.6)
    b.add(0.5, b.scrape(0.22, 700, 4200, 50, 0.3), 0.5).add(0.72, b.clack(900, 0.03, 0.8), 0.6)
    b.add(1.05, b.scrape(0.42, 260, 1800, 40, 0.2), 0.9).add(1.45, b.clack(300, 0.06, 0.9), 1.1)
    return b.hall(0.35, 0.25).y


def rick_lob(seed):
    """Hollow, out of a thick tube."""
    b = Bench(1.5, seed)
    b.add(0, b.thump(170, 46, 0.16), 1.6).add(0, b.burst(120, 900, 0.09, 0.001), 1.3).add(0.004, b.metal(220, 1500, 0.22, 30), 0.35)
    return b.drive(1.8).hall(0.6, 0.35).y


def rick_whistle(seed):
    """As long as one flies, 2.6 s: nothing at first, and then it comes down, lower and louder."""
    b = Bench(2.65, seed)
    n = int(2.6 * R)
    t = np.linspace(0, 1, n)
    tone = np.interp(t, (0, 0.35, 1), (2300, 2100, 780)) * (1 + 0.004 * np.sin(2 * np.pi * 9 * t * 2.6))
    turn = np.cumsum(tone) / R
    x = np.sin(2 * np.pi * turn) + 0.3 * np.sin(4 * np.pi * turn) + 0.5 * band(b.noise(2.6)[:n], 500, 2600)
    return b.add(0, x * np.interp(t, (0, 0.3, 0.75, 0.99, 1), (0, 0.04, 0.45, 1.0, 0)), 0.8).y


def rick_burst(seed):
    """Earth and stones, and they come down again."""
    b = Bench(2.6, seed)
    b.add(0, b.thump(110, 26, 0.34), 1.8).add(0, b.burst(50, 700, 0.2, 0.0005), 1.8).add(0, b.burst(900, 9000, 0.03, 0.0002), 0.9)
    b.drive(2.4).add(0.25, b.rattle(1.3, 400, 4200, 40), 0.22)
    return b.hall(0.7, 0.35).y


def rick_wind_up(seed):
    b = Bench(1.0, seed)
    return b.add(0, breath(b, 0.45, 220, 1500, 0.8), 0.6).add(0.3, voice(b, 0.6, 70, 112, WIDE, 0.9, 0.2), 1.0).y


def rick_swing(seed):
    b = Bench(0.8, seed)
    b.add(0, breath(b, b.vary(0.45), 90, 460, 0.45), 1.6)
    return b.add(0, voice(b, 0.4, 126, 70, WIDE, 1.0, 0.02), 0.9).y


def rick_hit(seed):
    b = Bench(0.8, seed)
    b.add(0, b.thump(130, 36, 0.1), 1.3).add(0, b.burst(110, 1000, 0.04), 1.1).add(0.004, b.metal(260, 1700, 0.12, 30), 0.45)
    return b.drive(1.8).hall(0.25, 0.15).y


def rick_hurt(seed):
    b = Bench(0.7, seed)
    return b.add(0, voice(b, b.vary(0.4), b.vary(112), 72, WIDE, 0.9, 0.015), 1.0).y


def rick_die(seed):
    b = Bench(3.6, seed)
    b.add(0, voice(b, 1.4, 118, 40, WIDE, 1.0, 0.03), 1.1)
    falls(b, 0.85).add(0.7, b.metal(220, 1700, 0.3, 40), 0.7)
    return b.hall(0.5, 0.3).y


def heave(seed):
    return slower(injuries.heave(seed), 1.12)


def grunt(seed):
    return slower(injuries.grunt(seed), 1.32)


def mend(seed):
    """Down on a knee, a strip of tape torn off, something sprayed on it, and out comes the breath."""
    b = Bench(3.8, seed)
    ground(b, 0, 0.6).add(0.05, slower(injuries.grunt(seed), 1.32), 0.6).add(0.5, rustle(seed), 0.8)
    for at in (b.vary(1.05, 0.05), b.vary(1.62, 0.05)):
        b.add(at, b.scrape(b.vary(0.34, 0.1), 1500, 8000, 95, 0.75), 1.0).add(at + 0.36, b.clack(1900, 0.008, 0.1), 0.5)
    b.add(2.2, hiss(b, b.vary(0.5, 0.1), 3000, 9000), 0.55)
    return b.add(2.85, slower(injuries.heave(seed), 1.2), 0.7).y


BOTH = {"clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50), "heave": (heave, 4, 0.45), "grunt": (grunt, 5, 0.55), "mend": (mend, 2, 0.85)}
# How many of each, and how loud at most.
SOUNDS = {
    "breaker": BOTH | {"breathe": (breaker_breathe, 4, 0.50), "notice": (breaker_notice, 2, 0.90), "brace": (breaker_brace, 2, 0.95), "wind_up": (breaker_wind_up, 2, 0.80), "swing": (breaker_swing, 3, 0.80), "hit": (breaker_hit, 2, 0.95), "crash": (breaker_crash, 2, 0.95), "hurt": (breaker_hurt, 4, 0.60), "die": (breaker_die, 1, 0.95)},
    "gunner": BOTH | {"breathe": (gunner_breathe, 4, 0.45), "notice": (gunner_notice, 2, 0.85), "spin_up": (gunner_spin_up, 2, 0.85), "fire": (gunner_fire, 4, 0.90), "hurt": (gunner_hurt, 4, 0.60), "die": (gunner_die, 1, 0.95)},
    "rick": BOTH | {"breathe": (rick_breathe, 4, 0.45), "tune": (rick_tune, 2, 0.75), "notice": (rick_notice, 2, 0.90), "brace": (rick_brace, 2, 0.90), "lob": (rick_lob, 2, 0.95), "whistle": (rick_whistle, 2, 0.90), "burst": (rick_burst, 3, 0.98), "blast": (rick_hit, 2, 0.95), "wind_up": (rick_wind_up, 2, 0.80), "swing": (rick_swing, 3, 0.80), "hit": (rick_hit, 2, 0.95), "hurt": (rick_hurt, 4, 0.60), "die": (rick_die, 1, 0.95)},
}
STEPS = {"breaker": (step, 5, 0.90), "gunner": (step, 5, 0.90), "rick": (step, 5, 0.90)}
