"""What enemies sound like: somebody behind a gas mask. And the way out. Each is named after what it does in the game."""
import numpy as np
from scipy.signal import butter, sosfilt

from synth import R, Bench


def band(x, low, high, order=2):
    return sosfilt(butter(order, [low, high], "band", fs=R, output="sos"), x)


def breath(b, seconds, low, high, peak=0.4, hollow=0.0):
    """Air through a filter: noise that swells and fades, evenly. A flutter makes a horse of it.
    `hollow` is how much of the mask one hears around it."""
    n = b.noise(seconds)
    t = np.linspace(0, 1, len(n))
    shape = np.where(t < peak, np.sin(np.pi / 2 * t / peak), np.cos(np.pi / 2 * (t - peak) / (1 - peak))) ** 1.5
    x = band(n, low, high)
    x = x / (np.abs(x).max() + 1e-9)
    if hollow:
        tube = band(n, 520, 640) + 0.6 * band(n, 1150, 1330)
        x = x + hollow * tube / (np.abs(tube).max() + 1e-9)
    return x / (np.abs(x).max() + 1e-9) * shape


def voice(b, seconds, start, end, formants=((420, 1.0), (980, 0.5), (2300, 0.16)), rough=0.5, attack=0.03):
    """A throat, as heard through a mask: pulses that wander, through a mouth that hardly opens."""
    n = int(seconds * R)
    t = np.linspace(0, 1, n)
    wander = np.interp(t, np.linspace(0, 1, 24), b.rng.uniform(-1, 1, 24))
    f = (start + (end - start) * t**0.7) * (1 + 0.10 * rough * wander)
    phase = np.cumsum(f) / R
    pulse = (1 - phase % 1) ** 3 - 0.25
    pulse *= 1 - rough * 0.6 * (np.floor(phase) % 2)
    air = b.noise(seconds) * 0.35
    x = sum(g * band(pulse + air * rough, p * 0.82, p * 1.2) for p, g in formants)
    shape = np.minimum(1, t * seconds / attack) * (1 - t) ** 0.8
    x = sosfilt(butter(1, 1900, "low", fs=R, output="sos"), x)
    return x / (np.abs(x).max() + 1e-9) * shape


def breathe(seed):
    """In through the filter, a small valve, and out into the rubber."""
    b = Bench(2.6, seed)
    into = b.vary(0.85, 0.08)
    b.add(0, breath(b, into, 900, 3200, 0.6, 0.35), 0.55)
    b.add(into + 0.03, b.clack(1700, 0.004, 0.1), 0.06)
    return b.add(into + 0.12, breath(b, b.vary(1.15, 0.08), 260, 1100, 0.22, 0.7), 1.0).y


def notice(seed):
    b = Bench(1.1, seed)
    b.add(0, breath(b, 0.22, 900, 3600, 0.8), 0.7)
    return b.add(0.20, voice(b, b.vary(0.5), 96, 128, rough=0.8), 1.0).hall(0.35, 0.16).y


def wind_up(seed):
    b = Bench(0.8, seed)
    b.add(0, breath(b, 0.62, 800, 3800, 0.88), 0.9)
    return b.add(0.04, voice(b, 0.55, 78, 118, rough=0.9, attack=0.25), 0.8).y


def swing(seed):
    b = Bench(0.45, seed)
    for low, high, g in ((300, 900, 1.0), (900, 2600, 0.55)):
        b.add(0, breath(b, b.vary(0.30), low, high, 0.45), g)
    return b.add(0.02, voice(b, 0.24, 150, 98, rough=0.8), 0.7).y


def hit(seed):
    """The wrench, on the one who plays."""
    b = Bench(0.5, seed)
    b.add(0, b.thump(170, 52, 0.055), 1.0).add(0, b.burst(180, 1100, 0.022), 0.9)
    return b.add(0.002, b.metal(900, 4200, 0.028), 0.18).drive(1.8).y


def hurt(seed):
    b = Bench(0.5, seed)
    return b.add(0, voice(b, b.vary(0.30), b.vary(175), 104, rough=0.75, attack=0.012), 1.0).add(0.2, breath(b, 0.22, 600, 2400, 0.2), 0.25).y


def clank(seed):
    b = Bench(0.7, seed)
    b.add(0, b.burst(1500, 9000, 0.004, 0.0001), 0.8).add(0, b.metal(720, 6200, 0.060, 40), 1.0)
    return b.add(0, b.thump(260, 130, 0.02), 0.4).hall(0.25, 0.14).y


def flesh(seed):
    b = Bench(0.35, seed)
    b.add(0, b.thump(210, 82, 0.022), 0.9).add(0, b.burst(260, 1300, 0.014), 1.0)
    return b.add(0.012, b.crunch(0.09, 500, 2600, 60, 0.004, 0.03, 0.005), 0.4).y


def die(seed):
    b = Bench(2.0, seed)
    b.add(0, voice(b, 0.75, 150, 62, rough=1.0, attack=0.02), 1.0)
    b.add(0.55, breath(b, 0.9, 380, 1500, 0.12, 0.4), 0.5)
    b.add(0.62, b.thump(120, 46, 0.075), 0.9).add(0.62, b.burst(150, 900, 0.035), 0.5)
    return b.add(0.86, b.clack(1050, 0.03, 0.6), 0.4).add(0.95, b.rattle(0.12, 900, 5200, 5), 0.14).hall(0.3, 0.16).y


def round_click(seed):
    """A round pushed under the lips of a magazine."""
    b = Bench(0.16, seed)
    b.add(0, b.scrape(0.030, 1400, 7200, 70, 0.4), 0.35)
    return b.add(0.026, b.clack(2300, 0.007, 0.15), 1.0).y


def rustle(seed):
    """Going through somebody's pockets."""
    b = Bench(0.6, seed)
    for at in (0.0, b.vary(0.16, 0.2), b.vary(0.31, 0.2)):
        b.add(at, b.scrape(b.vary(0.15, 0.2), 900, 6500, 70, 0.4), b.rng.uniform(0.5, 1))
    return b.add(b.vary(0.3), b.rattle(0.05, 2200, 7500, 3), 0.12).y


def ring(b, seconds, notes, wobble=5.0):
    """A deep glassy tone out of several that drift against each other."""
    t = np.arange(int(seconds * R)) / R
    x = np.zeros_like(t)
    for f, g in notes:
        x += g * np.sin(2 * np.pi * f * t + 0.8 * np.sin(2 * np.pi * b.vary(wobble, 0.3) * t) + b.rng.uniform(0, 6.28))
    return x / np.abs(x).max()


GLOW = ((55, 1.0), (82.5, 0.7), (110.6, 0.6), (165.5, 0.35), (221, 0.22), (331, 0.12))


def portal_open(seed):
    b = Bench(2.4, seed)
    t = np.arange(int(2.2 * R)) / R
    b.add(0, breath(b, 0.8, 300, 3000, 0.95), 0.7)
    b.add(0.72, b.thump(140, 38, 0.20), 1.0).add(0.72, b.burst(300, 4000, 0.09), 0.5)
    return b.add(0.2, ring(b, 2.2, GLOW) * np.minimum(1, t / 0.5) * np.exp(-np.maximum(0, t - 0.6) / 0.6), 0.8).hall(0.5, 0.3).y


def portal_hum(seed):
    """Two seconds that begin and end silent: they overlap in the game."""
    b = Bench(2.4, seed)
    t = np.linspace(0, 1, int(2.4 * R))
    x = ring(b, 2.4, GLOW, 3.0)[: len(t)] + 0.12 * band(b.noise(2.4), 400, 1400)[: len(t)]
    return b.add(0, x * np.sin(np.pi * t[: len(x)]) ** 2).y


def portal_through(seed):
    b = Bench(1.8, seed)
    t = np.arange(int(1.6 * R)) / R
    sweep = np.sin(2 * np.pi * np.cumsum(900 * np.exp(-t / 0.35) + 50) / R) * np.exp(-t / 0.5)
    return b.add(0, sweep, 0.6).add(0, breath(b, 1.0, 400, 5000, 0.15), 0.9).add(0.05, b.thump(120, 34, 0.25), 0.9).hall(0.6, 0.4).y


def swarm(seed):
    """Many of them, all over the factory, and an old siren."""
    b = Bench(3.6, seed)
    t = np.arange(int(3.2 * R)) / R
    f = 210 + 150 * np.minimum(1, t / 1.3) - 60 * np.maximum(0, t - 2.0)
    phase = np.cumsum(f) / R
    siren = np.sign(np.sin(2 * np.pi * phase)) * 0.4 + np.sin(2 * np.pi * phase)
    b.add(0, band(siren, 180, 1500) * np.minimum(1, t / 0.4) * np.minimum(1, (3.2 - t) / 0.8), 0.5)
    for k in range(9):
        b.add(b.rng.uniform(0.3, 2.2), voice(b, b.rng.uniform(0.5, 0.9), b.rng.uniform(80, 130), b.rng.uniform(110, 190), rough=0.9), b.rng.uniform(0.25, 0.7))
    return b.hall(0.9, 0.35, 1600).y


# How many of each, and how loud at most.
BANDIT = {"breathe": (breathe, 4, 0.30), "notice": (notice, 2, 0.70), "wind_up": (wind_up, 2, 0.75), "swing": (swing, 3, 0.60), "hit": (hit, 3, 0.90), "hurt": (hurt, 4, 0.60), "clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50), "die": (die, 2, 0.75)}
