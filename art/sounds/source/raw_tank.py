"""What Raw Tank sounds like: a dry throat, boots on gravel, and thick steel. The bucket creaks in his hand, so that one knows from
behind a rock who is coming. One hears it come up, and him groan under it, before he slams it into the ground."""
import numpy as np

from bosses import falls, grunt, ground, heave, mend
from npcs import band, breath, flesh, voice
from synth import R, Bench

DRY = ((330, 1.0), (760, 0.75), (1700, 0.3))                           # a wide mouth, and dust in it


def creak(b, at, seconds, low, much):
    """The bar of the bucket turns in its cheeks: steel that sticks and slips, a little faster each time."""
    t, gap = 0.0, 0.03
    while t < seconds:
        b.add(at + t, b.metal(low * (1 + 0.5 * t / seconds), 2100, 0.03, 14), much * np.sin(np.pi * (t + 0.02) / (seconds + 0.04)))
        t += gap * b.rng.uniform(0.7, 1.3)
        gap = max(0.012, gap * 0.95)
    return b


def step(seed, k):
    """As heavy as that of the others, and small stones under it. What hangs on him knocks against the bucket."""
    b = Bench(0.7, seed)
    ground(b, 0, 0.85).add(0.01, b.crunch(0.16, 900, 6000, 40, 0.004, 0.08, 0.004), 0.45)
    return b.add(b.vary(0.12), b.metal(260, 1700, 0.05, 18), 0.16).hall(0.2, 0.14).y


def breathe(seed):
    """Through the mouth, and the bucket creaks."""
    b = Bench(1.9, seed)
    b.add(0, breath(b, 0.6, 320, 1700, 0.6, 0.2), 0.6).add(0.75, breath(b, 0.7, 240, 1200, 0.25, 0.2), 0.8)
    return creak(b, b.vary(1.4), 0.32, 330, 0.3).y


def notice(seed):
    """A shout, and he knocks on the bucket with his fist, twice."""
    b = Bench(2.0, seed)
    b.add(0, voice(b, 0.28, 118, 168, DRY, 0.7, 0.02), 1.1).add(0.3, voice(b, 0.6, 160, 84, DRY, 0.8, 0.03), 1.2)
    for at in (0.95, 1.2):
        b.add(at, b.metal(190, 1500, 0.2, 34), 0.8).add(at, b.thump(170, 90, 0.04), 0.5)
    return b.drive(1.3).hall(0.45, 0.3).y


def brace(seed):
    """The warning, as long as it takes him, 1.1 s: the teeth tear out of the ground, he groans louder and higher under the weight, the
    bucket rattles up there, and then it comes down through the air."""
    b = Bench(1.2, seed)
    b.add(0, b.scrape(0.3, 260, 3200, 44, 0.35), 1.0).add(0.02, b.metal(150, 1500, 0.2, 36), 1.0).add(0.03, b.crunch(0.25, 900, 6000, 50, 0.004, 0.08, 0.004), 0.5)
    creak(b, 0.16, 0.34, 240, 0.7).add(0.12, voice(b, 0.92, 74, 205, DRY, 0.95, 0.35), 1.5)
    t, gap = 0.46, 0.07
    while t < 0.98:                                                   # it trembles, and all that is loose on it with it
        b.add(t, b.metal(290, 2300, 0.035, 22), 0.25 + 0.5 * (t - 0.46))
        t, gap = t + gap, gap * 0.93
    b.y *= np.interp(np.arange(len(b.y)) / R, (0.4, 0.92, 0.95), (1, 2.3, 1))
    return b.add(0.94, breath(b, 0.22, 110, 900, 0.7), 1.5).drive(1.4).y


def quake(seed):
    """Into the ground: one blow that it goes on with, a ring of thick steel, and stones that come down. At 1.4 s he tears at it, and
    at 1.8 s it comes out again."""
    b = Bench(2.4, seed)
    b.add(0, b.thump(92, 22, 0.42), 2.0).add(0, b.burst(45, 700, 0.2, 0.0005), 1.9).add(0, b.metal(150, 1900, 0.38, 44), 1.1).add(0.004, b.metal(420, 3600, 0.1, 26), 0.5)
    n = int(1.3 * R)
    rumble = band(b.noise(1.3)[:n], 30, 160)
    b.add(0.04, rumble / np.abs(rumble).max() * np.exp(-np.arange(n) / R / 0.34), 1.1).drive(2.0)
    b.add(0.08, b.rattle(1.2, 450, 4600, 40), 0.35)
    for at, much in ((1.42, 0.6), (1.8, 0.9)):
        b.add(at, b.scrape(0.24, 260, 2800, 40, 0.4), much).add(at + 0.05, b.metal(170, 1500, 0.12, 30), much)
    return b.add(1.5, voice(b, 0.42, 96, 150, DRY, 0.8, 0.2), 0.35).hall(0.4, 0.3).y


def rear(seed):
    """The warning of his foot, 0.8 s: he draws breath, and all that hangs on him comes up with the bucket."""
    b = Bench(1.0, seed)
    b.add(0, b.metal(170, 1200, 0.14, 26), 0.9).add(0.06, b.scrape(0.3, 260, 2200, 36, 0.4), 0.5).add(0.12, b.metal(230, 1900, 0.1, 22), 0.6)
    return b.add(0.1, voice(b, 0.66, 92, 188, DRY, 0.7, 0.2), 1.3).drive(1.2).y


def stamp(seed):
    """A boot as heavy as a hammer, the teeth of the bucket right after it, and stones."""
    b = Bench(1.3, seed)
    b.add(0, b.thump(110, 28, 0.2), 1.9).add(0, b.burst(60, 800, 0.1, 0.0005), 1.4).add(0.02, b.metal(200, 1700, 0.12, 30), 0.8)
    return b.add(0.04, b.rattle(0.7, 500, 4600, 22), 0.4).drive(1.8).hall(0.35, 0.22).y


def shaken(seed):
    """What it does to the one who plays: up through the legs."""
    b = Bench(0.8, seed)
    b.add(0, b.thump(84, 26, 0.16), 1.6).add(0, b.burst(60, 520, 0.07), 1.2)
    return b.add(0.02, b.rattle(0.3, 500, 3200, 12), 0.35).drive(2.0).y


def wind_up(seed):
    """The bucket is drawn back, and scrapes over his boots."""
    b = Bench(1.0, seed)
    b.add(0, b.scrape(0.35, 300, 2600, 40, 0.4), 0.6).add(0.05, b.metal(200, 1300, 0.08, 24), 0.25)
    return b.add(0.35, voice(b, 0.55, 88, 142, DRY, 0.8, 0.25), 1.0).y


def swing(seed):
    b = Bench(0.8, seed)
    b.add(0, breath(b, b.vary(0.42), 90, 620, 0.4), 1.6)
    return b.add(0, voice(b, 0.36, 168, 90, DRY, 0.9, 0.02), 0.9).y


def hit(seed):
    b = Bench(0.9, seed)
    b.add(0, b.thump(130, 36, 0.1), 1.2).add(0, b.burst(110, 1000, 0.035), 1.0).add(0.002, b.metal(190, 1600, 0.16, 34), 0.7)
    return b.drive(1.8).hall(0.25, 0.15).y


def clank(seed):
    """On the bucket: a large thing of thick steel, and hollow."""
    b = Bench(0.9, seed)
    b.add(0, b.burst(1400, 9000, 0.004, 0.0001), 0.8).add(0, b.metal(b.vary(230), 2900, 0.13, 40), 1.0)
    return b.add(0, b.thump(210, 110, 0.03), 0.5).hall(0.25, 0.16).y


def hurt(seed):
    b = Bench(0.7, seed)
    return b.add(0, voice(b, b.vary(0.4), b.vary(158), 98, DRY, 0.85, 0.015), 1.0).y


def die(seed):
    """The bucket falls flat first, and then he does."""
    b = Bench(3.8, seed)
    b.add(0, voice(b, 1.3, 160, 48, DRY, 1.0, 0.03), 1.1)
    falls(b, 0.8).add(1.5, b.metal(170, 1500, 0.35, 44), 1.0).add(1.5, b.burst(120, 1400, 0.05), 0.8)
    return b.hall(0.45, 0.3).y


# How many of each, and how loud at most.
SOUNDS = {
    "clank": (clank, 3, 0.65), "flesh": (flesh, 3, 0.50), "heave": (heave, 4, 0.45), "grunt": (grunt, 5, 0.55), "mend": (mend, 2, 0.85),
    "breathe": (breathe, 4, 0.50), "notice": (notice, 2, 0.90), "brace": (brace, 2, 0.95), "quake": (quake, 2, 0.98), "shaken": (shaken, 2, 0.95),
    "wind_up": (wind_up, 2, 0.80), "swing": (swing, 3, 0.80), "hit": (hit, 2, 0.95),
    "rear": (rear, 2, 0.90), "stamp": (stamp, 2, 0.98),
    "hurt": (hurt, 4, 0.60), "die": (die, 1, 0.95),
}
