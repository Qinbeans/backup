"""What those sound like who are men and women with nothing over their throats but cloth: voices without words. Bandits are
loud, and talk to themselves. Raiders say little, and into a radio. Hunters whistle to each other. Workers have had enough.

One hears all of them before one sees them: `gear` is what hangs on them, at every step."""
import numpy as np

from injuries import air, folds, level, swell, throat
from npcs import band, breath, clank, flesh, hit
from synth import R, Bench

# The first three resonances of a mouth: pitch, width, how loud.
VOWELS = {
    "a": ((740, 90, 1.0), (1280, 130, 0.55), (2550, 200, 0.22)),
    "o": ((480, 80, 1.0), (860, 110, 0.60), (2450, 180, 0.10)),
    "e": ((510, 80, 1.0), (1780, 140, 0.45), (2500, 180, 0.25)),
    "i": ((310, 60, 1.0), (2150, 150, 0.38), (2900, 200, 0.22)),
    "u": ((330, 60, 1.0), (800, 110, 0.35), (2250, 180, 0.06)),
    "m": ((260, 60, 1.0), (1100, 200, 0.07), (2300, 250, 0.02)),
}


def say(b, seconds, pitches, mouth, rough=0.25, airy=0.12, big=1.0, shape=((0, 0), (0.08, 1.0), (0.6, 0.8), (1, 0))):
    """A sound out of a throat. pitches: how high, evenly over the time. mouth: which vowel at which part of it.
    airy: how much breath goes with it. big: more is a smaller head, with all resonances higher."""
    x = folds(b, seconds, pitches, rough)
    x = level(x) + airy * 0.5 * level(air(b, seconds, 300, 6000))[: len(x)]
    t, out = np.linspace(0, 1, len(x)), np.zeros(len(x))
    at = [part for part, _ in mouth]
    for vowel in sorted({one for _, one in mouth}):
        much = np.interp(t, at, [float(one == vowel) for _, one in mouth])
        out += much * level(throat(x, [(p * big, w * big, g) for p, w, g in VOWELS[vowel]]))
    return level(out) * swell(len(out), shape)


def tone(b):
    """No two of them have the same voice: how high it is, and how large the head."""
    return b.vary(112, 0.14), b.vary(1.0, 0.06)


def sigh(b, seconds, big=1.0, loud=1.0):
    x = throat(air(b, seconds, 200, 6500), [(620 * big, 220, 1.0), (1300 * big, 260, 0.6), (2600 * big, 380, 0.4)])
    return level(x) * swell(len(x), [(0, 0), (0.18, 1.0), (0.5, 0.5), (1, 0)]) * loud


def nose(b, seconds):
    """Air drawn in through it."""
    x = throat(air(b, seconds, 700, 7500), [(1100, 500, 0.7), (2400, 700, 1.0), (4200, 900, 0.7)])
    return level(x) * swell(len(x), [(0, 0), (0.6, 1.0), (0.9, 0.7), (1, 0)])


def click(b):
    """The key of a radio, and the noise it cuts off."""
    out = Bench(0.2, int(b.rng.integers(1 << 30)))
    out.add(0, out.clack(2600, 0.003, 0.1), 0.5)
    x = band(out.noise(0.09), 900, 3000)
    return out.add(0.01, x / (np.abs(x).max() + 1e-9), 0.35).add(0.1, out.clack(1900, 0.003, 0.1), 0.4).y


def cough(b, big):
    out = Bench(0.7, int(b.rng.integers(1 << 30)))
    for at, much in ((0, 1.0), (out.vary(0.27, 0.1), 0.7)):
        x = throat(air(out, 0.2, 250, 6000), [(650 * big, 200, 1.0), (1500 * big, 250, 0.8), (2700 * big, 400, 0.5)])
        out.add(at, level(x) * swell(len(x), [(0, 0), (0.05, 1.0), (0.3, 0.35), (1, 0)]), much)
        out.add(at, say(out, 0.12, [150, 110], [(0, "a")], 0.8, 0.5, big), 0.5 * much)
    return out.y


def bandit_breathe(seed, k=0):
    """He mutters, laughs through his nose, coughs, or hums two notes."""
    b = Bench(2.2, seed)
    low, big = tone(b)
    if k == 0:
        at = 0.0
        for vowel, long, by in (("e", 0.15, 1.05), ("o", 0.11, 0.95), ("a", 0.2, 1.1), ("m", 0.3, 0.8)):
            b.add(at, say(b, b.vary(long, 0.1), [low * by, low * by * 0.92], [(0, vowel), (1, "m")], 0.35, 0.2, big), 0.6)
            at += b.vary(long, 0.1) + 0.05
        return b.y
    if k == 1:
        for i in range(4):
            b.add(i * b.vary(0.17, 0.08), say(b, 0.11, [low * (1.35 - 0.07 * i), low * 1.1], [(0, "e"), (1, "m")], 0.3, 0.9, big), 0.7 - 0.1 * i)
        return b.add(0.8, nose(b, 0.5), 0.3).y
    if k == 2:
        return b.add(0, cough(b, big), 1.0).add(0.95, nose(b, 0.35), 0.35).y
    b.add(0, say(b, 0.45, [low * 1.3, low * 1.32], [(0, "m")], 0.1, 0.05, big), 0.6)
    return b.add(0.5, say(b, 0.75, [low * 1.16, low * 1.02], [(0, "m")], 0.1, 0.05, big), 0.6).y


def bandit_notice(seed):
    """OY, across the whole hall."""
    b = Bench(1.3, seed)
    low, big = tone(b)
    x = say(b, b.vary(0.55, 0.1), [low * 1.5, low * 2.1, low * 1.9, low * 1.3], [(0, "o"), (0.45, "o"), (0.8, "i"), (1, "i")], 0.45, 0.15, big)
    return b.add(0, x, 1.0).drive(1.5).hall(0.45, 0.2).y


def wind_up(seed):
    """He fills his chest, and it is already in his throat."""
    b = Bench(0.8, seed)
    low, big = tone(b)
    b.add(0, nose(b, 0.3), 0.5)
    return b.add(0.18, say(b, 0.5, [low, low * 1.25, low * 1.7], [(0, "m"), (0.5, "e"), (1, "a")], 0.7, 0.25, big, ((0, 0), (0.8, 1.0), (1, 0.2))), 0.9).drive(1.3).y


def swing(seed):
    b = Bench(0.5, seed)
    low, big = tone(b)
    b.add(0, breath(b, b.vary(0.28), 300, 1400, 0.45), 0.7)
    return b.add(0.02, say(b, 0.24, [low * 1.9, low * 1.2], [(0, "a")], 0.6, 0.4, big, ((0, 0), (0.04, 1.0), (0.4, 0.7), (1, 0))), 0.9).y


def hurt(seed):
    b = Bench(0.7, seed)
    low, big = tone(b)
    b.add(0, say(b, b.vary(0.27, 0.15), [low * 2.0, low * 1.7, low * 1.1], [(0, "a"), (1, "e" if seed % 2 else "o")], 0.55, 0.3, big, ((0, 0), (0.04, 1.0), (0.5, 0.6), (1, 0))), 1.0)
    return b.add(0.32, nose(b, 0.24), 0.3).y


def fall(b, at, metal=0.3):
    """Knees, and then the rest of him."""
    b.add(at, b.thump(140, 56, 0.045), 0.5)
    b.add(at + 0.33, b.thump(120, 46, 0.075), 0.95).add(at + 0.33, b.burst(150, 900, 0.035), 0.5)
    return b.add(at + 0.4, b.rattle(0.12, 900, 5200, 5), metal * 0.4)


def die(seed):
    b = Bench(2.0, seed)
    low, big = tone(b)
    b.add(0, say(b, 0.7, [low * 1.7, low * 1.3, low * 0.8], [(0, "a"), (0.5, "o"), (1, "u")], 0.6, 0.35, big), 1.0)
    return fall(b, 0.3).add(0.95, sigh(b, 0.8, big), 0.35).hall(0.3, 0.14).y


def bandit_gear(seed):
    """Tools in his pockets, and keys."""
    b = Bench(0.35, seed)
    b.add(0, b.scrape(0.10, 500, 3600, 60, 0.4), 0.5)
    return b.add(b.vary(0.05, 0.4), b.rattle(0.16, 2600, 8000, int(b.rng.integers(2, 6))), 0.7).y


def raider_breathe(seed, k=0):
    """Even, through the nose. Now and then the radio clicks, and he answers."""
    b = Bench(2.4, seed)
    low, big = tone(b)
    b.add(0, nose(b, b.vary(0.7, 0.1)), 0.5).add(0.95, sigh(b, b.vary(0.8, 0.1), big), 0.4)
    if k % 2:
        b = Bench(1.4, seed)
        b.add(0, click(b), 0.5)
        x = say(b, 0.2, [low * 1.05, low * 0.9], [(0, "e"), (1, "e")], 0.25, 0.1, big)
        b.add(0.25, x, 0.7).add(0.5, say(b, 0.16, [low * 0.95, low * 0.8], [(0, "a"), (1, "m")], 0.25, 0.1, big), 0.6)
        b.add(0.8, click(b), 0.4)
    return b.y


def raider_notice(seed):
    """Two short barks that tell the others, and the radio."""
    b = Bench(1.2, seed)
    low, big = tone(b)
    b.add(0, say(b, 0.15, [low * 1.7, low * 1.5], [(0, "o")], 0.4, 0.2, big, ((0, 0), (0.06, 1.0), (0.7, 0.8), (1, 0))), 0.9)
    b.add(0.22, say(b, 0.26, [low * 1.9, low * 1.3], [(0, "a"), (1, "a")], 0.45, 0.2, big, ((0, 0), (0.05, 1.0), (0.6, 0.7), (1, 0))), 1.0)
    return b.add(0.62, click(b), 0.35).drive(1.3).hall(0.35, 0.14).y


def raider_hurt(seed):
    """Through his teeth."""
    b = Bench(0.6, seed)
    low, big = tone(b)
    b.add(0, say(b, b.vary(0.22, 0.12), [low * 1.5, low * 1.4, low * 0.95], [(0, "e"), (1, "m")], 0.6, 0.5, big, ((0, 0), (0.05, 1.0), (0.5, 0.7), (1, 0))), 1.0)
    return b.add(0.24, sigh(b, 0.25, big), 0.3).y


def raider_gear(seed):
    """Full magazines, straps, and a sling."""
    b = Bench(0.3, seed)
    b.add(0, b.scrape(0.12, 350, 2600, 60, 0.5), 0.6).add(0.01, b.clack(b.vary(900, 0.15), 0.006, 0.4), 0.5)
    return b.add(b.vary(0.07, 0.3), b.clack(b.vary(1300, 0.15), 0.005, 0.3), 0.35).y


def whistle(b, notes):
    """Through the teeth, from one note to the next: (seconds, from, to)."""
    out = []
    for seconds, one, two in notes:
        t = np.arange(int(seconds * R)) / R
        f = np.interp(t, [0, seconds * 0.7, seconds], [one, two, two]) * (1 + 0.006 * np.sin(2 * np.pi * 6 * t))
        x = np.sin(2 * np.pi * np.cumsum(f) / R) + 0.10 * band(b.noise(seconds)[: len(t)], 1200, 4200)
        out += [x * swell(len(x), [(0, 0), (0.12, 1.0), (0.8, 0.8), (1, 0)]), np.zeros(int(0.04 * R))]
    return np.concatenate(out)


def hunter_breathe(seed):
    """So quiet that it is nearly the wind."""
    b = Bench(2.8, seed)
    return b.add(0, nose(b, b.vary(1.0, 0.1)), 0.6).add(1.3, sigh(b, b.vary(1.2, 0.1), 0.95), 0.4).y


def hunter_notice(seed):
    """Two notes to whoever hunts with him."""
    b = Bench(1.5, seed)
    high = b.vary(1500, 0.06)
    return b.add(0, whistle(b, ((0.20, high, high * 1.02), (0.36, high * 1.1, high * 1.42))), 0.9).hall(0.7, 0.2, 3400).y


def hunter_gear(seed):
    """Waxed cloth, and nothing that rattles."""
    b = Bench(0.3, seed)
    return b.add(0, b.scrape(b.vary(0.2, 0.15), 500, 3000, 50, 0.5), 0.8).y


def worker_breathe(seed, k=0):
    """He sighs, yawns, or grumbles."""
    b = Bench(2.4, seed)
    low, big = tone(b)
    low *= 0.92
    if k % 3 == 0:
        return b.add(0, nose(b, 0.7), 0.4).add(0.8, sigh(b, 1.2, big), 0.9).add(0.85, say(b, 0.6, [low, low * 0.75], [(0, "a"), (1, "m")], 0.3, 0.8, big), 0.35).y
    if k % 3 == 1:
        return b.add(0, say(b, 1.3, [low * 1.1, low * 1.7, low * 1.5, low * 0.9], [(0, "o"), (0.4, "a"), (0.8, "o"), (1, "m")], 0.2, 0.9, big, ((0, 0), (0.4, 1.0), (0.7, 0.7), (1, 0))), 0.7).y
    for at, vowel, by in ((0, "m", 1.0), (0.32, "e", 1.12), (0.5, "a", 0.95), (0.72, "m", 0.8)):
        b.add(at, say(b, 0.2, [low * by, low * by * 0.9], [(0, vowel), (1, "m")], 0.45, 0.2, big), 0.6)
    return b.y


def worker_notice(seed):
    """EH, and what is that supposed to be."""
    b = Bench(1.3, seed)
    low, big = tone(b)
    b.add(0, say(b, b.vary(0.34, 0.1), [low * 1.3, low * 1.5, low * 2.0], [(0, "e")], 0.4, 0.2, big), 1.0)
    return b.add(0.5, say(b, 0.35, [low * 1.5, low * 1.1], [(0, "a"), (0.6, "o"), (1, "o")], 0.5, 0.2, big), 0.8).hall(0.4, 0.18).y


def worker_step(seed, k):
    """Heavy boots, set down flat, with a scuff before every other one."""
    b = Bench(0.45, seed)
    if k % 2:
        b.add(0, b.scrape(b.vary(0.09, 0.2), 300, 2200, 60, 0.4), 0.35)
    at = 0.07 if k % 2 else 0
    return b.add(at, b.thump(b.vary(118, 0.08), 56, 0.032), 0.9).add(at, b.crunch(0.1, 300, 2600, 80, 0.004, 0.035), 0.5).y


def crawler_breathe(seed):
    """Quick, through a scarf, and something knocks on the wall of a duct."""
    b = Bench(1.5, seed)
    for at in (0, 0.42, 0.84):
        b.add(at, breath(b, 0.18, 500, 2600, 0.6), 0.5).add(at + 0.2, breath(b, 0.19, 300, 1500, 0.3), 0.6)
    return b.add(b.vary(0.6, 0.3), b.metal(500, 3200, 0.03, 18), 0.25).y


def crawler_notice(seed):
    """A sharp breath, and a short laugh."""
    b = Bench(1.0, seed)
    low, big = b.vary(150, 0.08), 1.08
    b.add(0, nose(b, 0.2), 0.7)
    for i in range(3):
        b.add(0.26 + 0.14 * i, say(b, 0.1, [low * (1.6 - 0.12 * i), low * 1.2], [(0, "e")], 0.4, 0.6, big), 1.0 - 0.2 * i)
    return b.hall(0.4, 0.2, 3400).y


def crawler_wind_up(seed):
    b = Bench(0.45, seed)
    b.add(0, breath(b, 0.3, 700, 4200, 0.8), 0.9)
    return b.add(0.05, b.scrape(0.12, 2400, 8000, 80, 0.3), 0.3).y


def crawler_swing(seed):
    """A blade, and the effort behind it."""
    b = Bench(0.4, seed)
    b.add(0, breath(b, 0.16, 1600, 7000, 0.45), 0.6)
    return b.add(0.02, say(b, 0.16, [260, 170], [(0, "a")], 0.5, 0.6, 1.08), 0.8).y


def crawler_hit(seed):
    """Through cloth."""
    b = Bench(0.4, seed)
    b.add(0, b.thump(200, 80, 0.028), 1.0).add(0, b.burst(700, 3600, 0.014), 0.7)
    return b.add(0.01, b.scrape(0.07, 1200, 5200, 70, 0.4), 0.45).drive(1.5).y


def crawler_hurt(seed):
    b = Bench(0.5, seed)
    return b.add(0, say(b, b.vary(0.2, 0.15), [310, 270, 180], [(0, "a"), (1, "e")], 0.5, 0.4, 1.08, ((0, 0), (0.05, 1.0), (0.5, 0.6), (1, 0))), 1.0).y


def crawler_die(seed):
    b = Bench(1.7, seed)
    b.add(0, say(b, 0.55, [300, 220, 120], [(0, "a"), (0.6, "o"), (1, "u")], 0.6, 0.4, 1.08), 1.0)
    b.add(0.35, b.thump(150, 62, 0.045), 0.8).add(0.35, b.burst(200, 1300, 0.025), 0.4)
    return b.add(0.7, sigh(b, 0.8, 1.08), 0.4).hall(0.3, 0.14).y


def crawler_step(seed, k):
    """A glove and a knee pad, nearly at once."""
    b = Bench(0.22, seed)
    b.add(0, b.burst(200, 1500, 0.012), 0.7).add(b.vary(0.035, 0.3), b.thump(b.vary(170, 0.1), 80, 0.02), 0.8)
    return b.add(0, b.scrape(0.08, 500, 2800, 50, 0.4), 0.3).y


# How many of each, and how loud at most. What takes a second number is told which one of them it makes.
COMMON = {"hit": (hit, 3, 0.90), "clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50)}
BANDIT = COMMON | {"breathe": (bandit_breathe, 4, 0.34), "notice": (bandit_notice, 3, 0.80), "wind_up": (wind_up, 2, 0.75), "swing": (swing, 3, 0.60), "hurt": (hurt, 4, 0.60), "die": (die, 2, 0.75), "gear": (bandit_gear, 5, 0.20)}
RAIDER = COMMON | {"breathe": (raider_breathe, 4, 0.28), "notice": (raider_notice, 3, 0.75), "wind_up": (wind_up, 2, 0.75), "swing": (swing, 3, 0.60), "hurt": (raider_hurt, 4, 0.58), "die": (die, 2, 0.72), "gear": (raider_gear, 5, 0.24)}
HUNTER = COMMON | {"breathe": (hunter_breathe, 3, 0.16), "notice": (hunter_notice, 3, 0.45), "wind_up": (wind_up, 2, 0.75), "swing": (swing, 3, 0.60), "hurt": (raider_hurt, 4, 0.56), "die": (die, 2, 0.70), "gear": (hunter_gear, 4, 0.12)}
WORKER = {"breathe": (worker_breathe, 6, 0.32), "notice": (worker_notice, 3, 0.70), "wind_up": (wind_up, 2, 0.75), "swing": (swing, 3, 0.55), "hurt": (hurt, 4, 0.60), "clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50), "die": (die, 2, 0.75)}
CRAWLER = {"breathe": (crawler_breathe, 4, 0.30), "notice": (crawler_notice, 3, 0.65), "wind_up": (crawler_wind_up, 2, 0.60), "swing": (crawler_swing, 3, 0.60), "hit": (crawler_hit, 3, 0.90), "hurt": (crawler_hurt, 4, 0.55), "clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50), "die": (crawler_die, 2, 0.70)}
STEPS = {"worker": (worker_step, 4, 0.40), "crawler": (crawler_step, 6, 0.32)}
