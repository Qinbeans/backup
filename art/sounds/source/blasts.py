"""Hand grenades, and whatever goes off: near, and from far off."""
import numpy as np
from scipy.signal import butter, sosfilt

from npcs import breath
from synth import Bench, R


def pin(seed):
    """A split pin pulled through its hole, and the ring on it."""
    b = Bench(0.42, seed)
    b.add(0, b.scrape(0.10, 2200, 7800, 160, 0.7), 0.50).add(0.095, b.clack(b.vary(2600), 0.016, 0.3, 0.85), 0.9)
    return b.add(0.13, b.metal(3100, 8200, 0.035, 12), 0.40).add(0.17, b.rattle(0.09, 3000, 8600, 5), 0.30).y


def pin_back(seed):
    b = Bench(0.40, seed)
    b.add(0, b.rattle(0.05, 3000, 8200, 3), 0.25).add(0.05, b.scrape(0.12, 2000, 7000, 150, 0.3), 0.55)
    return b.add(0.17, b.clack(b.vary(2100), 0.014, 0.4, 0.8), 0.8).y


def lever(seed):
    """The lever springs off, and something inside is struck."""
    b = Bench(0.55, seed)
    b.add(0, b.metal(2300, 7600, 0.050, 16), 0.85).add(0, b.burst(1800, 9000, 0.004), 0.6)
    b.add(0.022, b.clack(b.vary(1500), 0.018, 0.8, 0.7), 1.0)
    return b.add(0.05, b.burst(2600, 9000, 0.07, 0.02), 0.22).add(0.30, b.rattle(0.10, 2600, 7600, 4), 0.20).y


def throw(seed):
    """A sleeve and an arm through the air."""
    b = Bench(0.36, seed)
    for low, high, g in ((240, 800, 1.0), (800, 2600, 0.5)):
        b.add(0, breath(b, b.vary(0.28), low, high, 0.45), g)
    return b.y


def chosen(seed):
    """One is taken out of a pouch and another put back."""
    b = Bench(0.36, seed)
    b.add(0, b.crunch(0.16, 500, 3000, 60, 0.03, 0.07, 0.006), 0.45)
    return b.add(0.13, b.clack(b.vary(1700), 0.012, 0.7, 0.6), 0.5).add(0.20, b.crunch(0.10, 500, 2600, 30, 0.02, 0.05, 0.006), 0.3).y


def bounce(seed):
    """A small heavy thing on concrete."""
    b = Bench(0.45, seed)
    b.add(0, b.clack(b.vary(1250), 0.022, 1.0, 0.65), 1.0).add(0, b.thump(b.vary(300), 150, 0.014), 0.6)
    return b.add(0.004, b.crunch(0.08, 1200, 5200, 16, 0.004, 0.03, 0.003), 0.20).hall(0.20, 0.10).y


def clank(seed):
    """A round from a launcher that has not flown far enough to go off."""
    b = Bench(0.60, seed)
    b.add(0, b.clack(b.vary(900), 0.040, 0.9, 0.75), 1.0).add(0, b.metal(700, 4200, 0.060, 20), 0.6)
    return b.add(0.16, b.clack(b.vary(1100), 0.024, 0.8, 0.7), 0.45).add(0.27, b.clack(b.vary(1200), 0.020, 0.8, 0.7), 0.25).hall(0.22, 0.12).y


def blast(seed):
    """A crack, a body that is felt, and what comes down again."""
    b = Bench(2.6, seed)
    b.add(0, b.burst(900, 14000, 0.010, 0.0001), 1.3).add(0, b.burst(120, 2200, 0.075), 1.5)
    b.add(0, b.thump(b.vary(150), 34, 0.150, 0.030), 1.6).add(0.012, b.burst(40, 420, 0.24), 1.5)
    b.hall(0.55, 0.34, 1500).drive(3.2)
    b.add(0.05, b.burst(60, 700, 0.55, 0.05, 2.4), 0.24)
    b.add(0.32, b.crunch(1.7, 700, 5200, 260, 0.12, 0.55, 0.004), 0.17)
    return b.add(0.45, b.rattle(1.0, 1400, 5600, 12), 0.05).y


def blast_far(seed):
    """The same behind hills: no crack, only a thump that rolls away."""
    b = Bench(3.0, seed)
    b.add(0, b.thump(b.vary(95), 32, 0.20, 0.05), 1.3).add(0.01, b.burst(35, 260, 0.30, 0.01), 1.4)
    for at, g in ((0.32, 0.45), (0.62, 0.32), (1.05, 0.20)):
        b.add(b.vary(at), b.burst(35, 190, 0.32, 0.08), g)
    return b.hall(0.7, 0.6, 420).drive(1.6).y


def levelled(seed):
    """Whoever raises a launcher closes it first: two hard clacks and a spring between them, as a warning."""
    b = Bench(0.75, seed)
    b.add(0, b.clack(760, 0.034, 1.2, 0.65), 0.9).add(0.05, b.scrape(0.16, 900, 4600, 60, 0.8), 0.5)
    return b.add(0.24, b.clack(540, 0.050, 1.3, 0.7), 1.2).add(0.246, b.metal(620, 3600, 0.080, 22), 0.5).hall(0.25, 0.16).y


def hiss(seed):
    """A round on its way: air around something thick that spins."""
    b = Bench(0.30, seed)
    t = np.arange(len(b.y)) / R
    for low, high, g in ((500, 1500, 1.0), (1500, 3800, 0.6)):
        b.add(0, breath(b, 0.29, low, high, 0.5), g)
    b.y *= 0.75 + 0.25 * np.sin(2 * np.pi * 34 * t)
    return b.y


def ring(seed):
    """Ears that have had too much: a few high tones that die slowly."""
    b = Bench(3.2, seed)
    t = np.arange(len(b.y)) / R
    for f, g in ((3150, 1.0), (3172, 0.7), (4720, 0.25)):
        b.y += g * np.sin(2 * np.pi * f * t + b.rng.uniform(0, 6.28))
    hush = sosfilt(butter(2, [300, 1400], "band", fs=R, output="sos"), b.noise(3.2))
    b.y += 0.5 * hush[: len(b.y)] / np.abs(hush).max()
    b.y *= np.minimum(1, t / 0.05) * np.exp(-t / 0.95) * np.minimum(1, (t[-1] - t) / 0.4)
    return b.y


# How each is made, how many there are of it, and how loud.
SOUNDS = {
    "pin": (pin, 2, 0.42), "pin_back": (pin_back, 2, 0.36), "lever": (lever, 3, 0.52), "throw": (throw, 3, 0.34),
    "chosen": (chosen, 2, 0.26), "bounce": (bounce, 4, 0.55), "clank": (clank, 3, 0.55), "levelled": (levelled, 2, 0.85), "hiss": (hiss, 3, 0.40),
    "blast": (blast, 4, 0.97), "blast_far": (blast_far, 3, 0.85), "ring": (ring, 1, 0.30),
}
