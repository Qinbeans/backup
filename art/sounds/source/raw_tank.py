"""What Raw Tank sounds like: a dry throat, boots on gravel, and air under pressure. The valve on his tank ticks and puffs, so that one
knows from behind a rock who is coming. His drill is heard filling up before it goes into the ground."""
import numpy as np

from bosses import falls, grunt, ground, heave, mend
from npcs import band, breath, flesh, hiss, voice
from synth import R, Bench

DRY = ((330, 1.0), (760, 0.75), (1700, 0.3))                           # a wide mouth, and dust in it


def puff(b, at, seconds, much):
    """What is left in the hose gets out."""
    n = int(seconds * R)
    return b.add(at, hiss(b, seconds, 1800, 7000)[:n] * np.exp(-np.arange(n) / R / (seconds * 0.3)), much)


def hammering(b, at, seconds, slow, fast, much):
    """The piston, blow after blow, and the air that it lets out between them."""
    t = 0.0
    while t < seconds:
        part = t / seconds
        loud = much * (0.75 + 0.25 * b.rng.random())
        b.add(at + t, b.burst(300, 3000, 0.007), 1.3 * loud).add(at + t, b.metal(700, 4200, 0.012, 22), 0.8 * loud)
        b.add(at + t, b.thump(150, 62, 0.022), 0.7 * loud)
        puff(b, at + t + 0.018, 0.02, 0.10 * loud)
        t += 1 / (slow + (fast - slow) * part)
    return b


def step(seed, k):
    """As heavy as that of the others, and small stones under it. What hangs on him knocks against the bucket."""
    b = Bench(0.7, seed)
    ground(b, 0, 0.85).add(0.01, b.crunch(0.16, 900, 6000, 40, 0.004, 0.08, 0.004), 0.45)
    return b.add(b.vary(0.12), b.metal(260, 1700, 0.05, 18), 0.16).hall(0.2, 0.14).y


def breathe(seed):
    """Through the mouth, and the valve ticks and puffs."""
    b = Bench(1.9, seed)
    b.add(0, breath(b, 0.6, 320, 1700, 0.6, 0.2), 0.6).add(0.75, breath(b, 0.7, 240, 1200, 0.25, 0.2), 0.8)
    for at in (0.12, 0.32, 0.52):
        b.add(b.vary(at), b.clack(1900, 0.006, 0.25), 0.35)
    return puff(b, 1.45, 0.35, 0.8).y


def notice(seed):
    """A shout, and he knocks on the bucket with the drill, twice."""
    b = Bench(2.0, seed)
    b.add(0, voice(b, 0.28, 118, 168, DRY, 0.7, 0.02), 1.1).add(0.3, voice(b, 0.6, 160, 84, DRY, 0.8, 0.03), 1.2)
    for at in (0.95, 1.2):
        b.add(at, b.metal(190, 1500, 0.2, 34), 0.8).add(at, b.thump(170, 90, 0.04), 0.5)
    return b.drive(1.3).hall(0.45, 0.3).y


def brace(seed):
    """The warning, as long as it takes him, 1.1 s: a valve is thrown open, air rushes in, and the piston starts, faster and faster."""
    b = Bench(1.3, seed)
    n = int(1.05 * R)
    b.add(0, b.clack(700, 0.03, 0.9), 1.0).add(0.03, hiss(b, 1.05, 900, 6500)[:n] * np.interp(np.linspace(0, 1, n), (0, 0.3, 0.5, 1), (0.3, 1, 0.45, 0.3)), 0.6)
    t = np.linspace(0, 1, n)
    whine = np.sin(2 * np.pi * np.cumsum(180 + 620 * t**1.5) / R)
    b.add(0.03, whine * t, 0.3)
    return hammering(b, 0.3, 0.78, 12, 26, 1.1).drive(1.3).y


def quake(seed):
    """Into the rock: one blow that the ground goes on with, the drill hammering in it, and stones that come down."""
    b = Bench(2.4, seed)
    b.add(0, b.thump(96, 24, 0.4), 1.9).add(0, b.burst(45, 600, 0.22, 0.0005), 1.8).add(0, b.metal(240, 2600, 0.08, 34), 0.6)
    n = int(1.2 * R)
    rumble = band(b.noise(1.2)[:n], 32, 170)
    b.add(0.05, rumble / np.abs(rumble).max() * np.exp(-np.arange(n) / R / 0.3), 1.0).drive(1.9)
    hammering(b, 0.06, 1.1, 26, 22, 1.3).add(0.3, b.rattle(1.1, 500, 4600, 24), 0.2)
    return puff(b, 1.25, 0.4, 0.3).hall(0.4, 0.3).y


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


def weak(seed):
    """On the tank: it rings high."""
    b = Bench(0.8, seed)
    b.add(0, b.metal(640, 5200, 0.16, 20), 1.0).add(0, b.burst(1800, 9000, 0.004, 0.0001), 0.6)
    return puff(b, 0.02, 0.2, 0.25).y


def leak(seed):
    """It breaks open: a bang, and nearly all of the air at once."""
    b = Bench(2.6, seed)
    b.add(0, b.thump(150, 40, 0.1), 1.4).add(0, b.burst(300, 5000, 0.05, 0.0003), 1.4).add(0, b.metal(420, 3600, 0.2, 34), 0.6).drive(1.8)
    n = int(2.4 * R)
    t = np.arange(n) / R
    b.add(0.03, hiss(b, 2.4, 1100, 8500)[:n] * (0.35 + 0.65 * np.exp(-t / 0.7)) * np.minimum(1, (2.4 - t) / 0.3), 0.95)
    return b.add(0.35, voice(b, 0.6, 150, 82, DRY, 0.9, 0.03), 0.6).y


def leaking(seed):
    """From then on. It begins and ends silent, as they overlap in the game."""
    b = Bench(1.5, seed)
    n = int(1.5 * R)
    flutter = np.interp(np.arange(n) / R, np.arange(0, 1.6, 0.04), b.rng.uniform(0.6, 1, 40))
    return b.add(0, hiss(b, 1.5, 1500, 7500)[:n] * flutter * np.sin(np.pi * np.linspace(0, 1, n)) ** 0.8).y


def hurt(seed):
    b = Bench(0.7, seed)
    return b.add(0, voice(b, b.vary(0.4), b.vary(158), 98, DRY, 0.85, 0.015), 1.0).y


def die(seed):
    """The bucket falls flat first, then he does, and the tank empties."""
    b = Bench(3.8, seed)
    b.add(0, voice(b, 1.3, 160, 48, DRY, 1.0, 0.03), 1.1)
    falls(b, 0.8).add(1.5, b.metal(170, 1500, 0.35, 44), 1.0).add(1.5, b.burst(120, 1400, 0.05), 0.8)
    return puff(b, 2.2, 1.4, 0.4).hall(0.45, 0.3).y


# How many of each, and how loud at most.
SOUNDS = {
    "clank": (clank, 3, 0.65), "flesh": (flesh, 3, 0.50), "heave": (heave, 4, 0.45), "grunt": (grunt, 5, 0.55), "mend": (mend, 2, 0.85),
    "breathe": (breathe, 4, 0.50), "notice": (notice, 2, 0.90), "brace": (brace, 2, 0.95), "quake": (quake, 2, 0.98), "shaken": (shaken, 2, 0.95),
    "wind_up": (wind_up, 2, 0.80), "swing": (swing, 3, 0.80), "hit": (hit, 2, 0.95), "weak": (weak, 3, 0.70), "leak": (leak, 1, 0.95), "leaking": (leaking, 3, 0.50),
    "rear": (rear, 2, 0.90), "stamp": (stamp, 2, 0.98),
    "hurt": (hurt, 4, 0.60), "die": (die, 1, 0.95),
}
