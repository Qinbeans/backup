"""What the Engineer sounds like: breath behind a plate, rubber boots, and coils that hum. Before a floor is live, they are heard
charging, higher and higher, and then everything that carries current crackles."""
import numpy as np

from bosses import falls, grunt, ground, heave
from npcs import breath, flesh, voice
from synth import R, Bench

ROUGH = ((300, 1.0), (690, 0.7), (1500, 0.25))                         # hoarse, and half behind steel


def hum(b, seconds, low, high, loud=1.0):
    """Mains, from one pitch to another, with all that rings along with it."""
    n = int(seconds * R)
    turns = 2 * np.pi * np.cumsum(np.linspace(low, high, n)) / R
    wave = sum(much * np.sin(turns * k) for k, much in ((1, 1.0), (2, 0.8), (3, 0.35), (5, 0.3), (7, 0.2), (11, 0.12)))
    return np.tanh(wave * 1.4) * loud


def crackle(b, at, seconds, many, much):
    """Sparks, as many a second as that, none like the one before."""
    t = 0.0
    while t < seconds:
        b.add(at + t, b.burst(1600, 10_000, 0.004 + 0.01 * b.rng.random(), 0.0001), much * (0.3 + 0.7 * b.rng.random()))
        t += b.rng.exponential(1 / many)
    return b


def step(seed, k):
    """Rubber under a great weight, and the cable drags after him."""
    b = Bench(0.7, seed)
    ground(b, 0, 0.8).add(0.03, b.scrape(0.12, 200, 900, 20, 0.5), 0.3)
    return b.add(b.vary(0.14), b.metal(300, 1500, 0.04, 14), 0.12).hall(0.25, 0.18).y


def breathe(seed):
    b = Bench(1.9, seed)
    b.add(0, breath(b, 0.7, 260, 1300, 0.6, 0.35), 0.7).add(0.8, breath(b, 0.8, 200, 950, 0.25, 0.35), 0.9)
    n = int(1.8 * R)
    return b.add(0, hum(b, 1.8, 50, 50) * np.sin(np.pi * np.linspace(0, 1, n)), 0.12).y


def notice(seed):
    """Hoarse, two words, and the coils answer."""
    b = Bench(1.9, seed)
    b.add(0, voice(b, 0.34, 104, 132, ROUGH, 0.95, 0.02), 1.1).add(0.38, voice(b, 0.7, 138, 70, ROUGH, 1.0, 0.03), 1.2)
    crackle(b, 0.9, 0.5, 26, 0.5)
    return b.drive(1.4).hall(0.5, 0.3).y


def brace(seed):
    """The warning, 1.6 s: the hum climbs until it whines, sparks come, more and more, and then there is a gap."""
    b = Bench(1.8, seed)
    n = int(1.5 * R)
    b.add(0, b.clack(500, 0.04, 0.9), 0.9).add(0.03, hum(b, 1.5, 60, 420) * np.linspace(0.25, 1, n), 0.8)
    crackle(b, 0.4, 0.5, 14, 0.6)
    return crackle(b, 0.9, 0.6, 40, 0.8).drive(1.3).hall(0.35, 0.2).y


def quake(seed):
    """Steel into the floor, and 2.4 s of current in all that is metal."""
    b = Bench(2.7, seed)
    n = int(2.4 * R)
    b.add(0, b.metal(180, 1700, 0.2, 36), 1.0).add(0, b.burst(200, 7000, 0.06, 0.0003), 1.5).add(0, b.thump(120, 40, 0.1), 1.1)
    shape = np.minimum(1, (1 - np.linspace(0, 1, n)) / 0.12)
    b.add(0.02, hum(b, 2.4, 100, 98) * shape, 0.6)
    return crackle(b, 0.03, 2.2, 60, 0.9).drive(1.6).hall(0.4, 0.3).y


def shaken(seed):
    """What it does to the one who plays: a jolt."""
    b = Bench(0.45, seed)
    n = int(0.22 * R)
    b.add(0, hum(b, 0.22, 110, 100) * np.exp(-np.arange(n) / R / 0.07), 1.3).add(0, b.thump(90, 45, 0.05), 0.9)
    return crackle(b, 0, 0.16, 70, 1.0).drive(2.0).y


def fire(seed):
    """A wide pipe without a brake, and a drum that turns on."""
    b = Bench(0.9, seed)
    b.add(0, b.burst(70, 2600, 0.05, 0.0002), 1.8).add(0, b.thump(130, 34, 0.09), 1.6).add(0, b.burst(1500, 9000, 0.008, 0.0001), 0.7)
    return b.add(b.vary(0.11), b.metal(420, 2600, 0.05, 22), 0.5).drive(2.2).hall(0.5, 0.35).y


def spin_up(seed):
    """He sets his feet, and pulls the drum round until it catches."""
    b = Bench(1.2, seed)
    for at in (0.1, 0.28, 0.46, 0.64):
        b.add(b.vary(at), b.clack(900, 0.012, 0.5), 0.6)
    return b.add(0.85, b.metal(300, 2400, 0.08, 26), 0.9).add(0.85, b.clack(420, 0.03, 0.9), 1.0).y


def clank(seed):
    """On the mask, or what is sewn into the apron."""
    b = Bench(0.6, seed)
    b.add(0, b.burst(1400, 9000, 0.004, 0.0001), 0.8).add(0, b.metal(b.vary(420), 3400, 0.07, 26), 0.9)
    return b.add(0, b.thump(180, 100, 0.03), 0.6).y


def weak(seed):
    """On the coils: they ring, and spit."""
    b = Bench(0.7, seed)
    b.add(0, b.metal(760, 5600, 0.1, 24), 1.0)
    return crackle(b, 0.01, 0.25, 50, 0.8).y


def leak(seed):
    """They burst: a bang, and the hum runs down to nothing."""
    b = Bench(2.4, seed)
    n = int(1.6 * R)
    b.add(0, b.burst(200, 8000, 0.09, 0.0002), 1.8).add(0, b.thump(140, 36, 0.14), 1.4).drive(1.8)
    b.add(0.04, hum(b, 1.6, 380, 28) * np.linspace(1, 0, n), 0.7)
    crackle(b, 0.05, 1.6, 36, 0.8)
    return b.add(0.4, voice(b, 0.6, 142, 78, ROUGH, 1.0, 0.03), 0.6).hall(0.4, 0.3).y


def leaking(seed):
    """From then on, a spark now and then."""
    return crackle(Bench(1.5, seed), 0.1, 1.2, 9, 0.8).y


def hurt(seed):
    b = Bench(0.7, seed)
    return b.add(0, voice(b, b.vary(0.4), b.vary(140), 86, ROUGH, 1.0, 0.015), 1.0).y


def die(seed):
    b = Bench(3.8, seed)
    b.add(0, voice(b, 1.4, 142, 42, ROUGH, 1.0, 0.03), 1.1)
    falls(b, 0.9).add(1.0, b.metal(210, 1900, 0.25, 36), 0.8)
    n = int(2.0 * R)
    b.add(1.2, hum(b, 2.0, 100, 20) * np.linspace(1, 0, n), 0.5)
    return crackle(b, 1.2, 1.8, 14, 0.7).hall(0.45, 0.3).y


# How many of each, and how loud at most.
SOUNDS = {
    "clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50), "heave": (heave, 4, 0.45), "grunt": (grunt, 5, 0.55),
    "breathe": (breathe, 4, 0.50), "notice": (notice, 2, 0.90), "brace": (brace, 2, 0.95), "quake": (quake, 2, 0.98), "shaken": (shaken, 2, 0.95),
    "fire": (fire, 4, 0.98), "spin_up": (spin_up, 2, 0.75), "weak": (weak, 3, 0.70), "leak": (leak, 1, 0.95), "leaking": (leaking, 3, 0.45),
    "hurt": (hurt, 4, 0.60), "die": (die, 1, 0.95),
}
