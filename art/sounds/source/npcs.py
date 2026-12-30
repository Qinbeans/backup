"""What the welder and the deer sound like, what everybody is hit with, and the way out. The voices of the others are in people.py.
Each is named after what it does in the game."""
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


def hit(seed):
    """The wrench, on the one who plays."""
    b = Bench(0.5, seed)
    b.add(0, b.thump(170, 52, 0.055), 1.0).add(0, b.burst(180, 1100, 0.022), 0.9)
    return b.add(0.002, b.metal(900, 4200, 0.028), 0.18).drive(1.8).y


def clank(seed):
    b = Bench(0.7, seed)
    b.add(0, b.burst(1500, 9000, 0.004, 0.0001), 0.8).add(0, b.metal(720, 6200, 0.060, 40), 1.0)
    return b.add(0, b.thump(260, 130, 0.02), 0.4).hall(0.25, 0.14).y


def flesh(seed):
    b = Bench(0.35, seed)
    b.add(0, b.thump(210, 82, 0.022), 0.9).add(0, b.burst(260, 1300, 0.014), 1.0)
    return b.add(0.012, b.crunch(0.09, 500, 2600, 60, 0.004, 0.03, 0.005), 0.4).y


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


CHEST = ((190, 1.0), (420, 0.8), (900, 0.25))                         # large, and behind steel


def hiss(b, seconds, low=2600, high=9000):
    """Gas that gets out."""
    x = band(b.noise(seconds), low, high) + 0.4 * band(b.noise(seconds), 1200, 1500)
    return x / (np.abs(x).max() + 1e-9)


def flame(b, seconds):
    """Fire under pressure: a deep rumble that flutters, and what rushes over it."""
    n = int(seconds * R)
    t = np.arange(n) / R
    grid = np.arange(0, seconds + 0.03, 0.03)
    flutter = np.interp(t, grid, b.rng.uniform(0.45, 1, len(grid)))
    x = 1.0 * band(b.noise(seconds), 60, 320)[:n] * flutter + 0.5 * band(b.noise(seconds), 320, 1500)[:n] * flutter ** 2
    x = x + 0.22 * band(b.noise(seconds), 1500, 5200)[:n]
    return x / (np.abs(x).max() + 1e-9)


def welder_breathe(seed):
    """Slow, behind the mask, with a valve that ticks."""
    b = Bench(3.2, seed)
    b.add(0, breath(b, b.vary(1.2), 380, 1700, 0.7, 0.6), 0.7).add(1.25, b.clack(1400, 0.008, 0.3), 0.12)
    return b.add(1.4, breath(b, b.vary(1.5), 130, 620, 0.2, 0.5), 1.0).y


def welder_notice(seed):
    """A groan, and the lance knocks on the plate."""
    b = Bench(1.7, seed)
    b.add(0, voice(b, b.vary(1.0), 52, 44, CHEST, 0.9, 0.12), 1.0)
    for at in (0.75, 0.98):
        b.add(at, b.metal(420, 4200, 0.09, 40), 0.55).add(at, b.thump(200, 110, 0.03), 0.4)
    return b.hall(0.4, 0.22).y


def welder_wind_up(seed):
    """The gas comes first, then three sparks. Whoever hears it has about a second."""
    b = Bench(1.0, seed)
    b.add(0, hiss(b, 0.95) * np.linspace(0.25, 1, int(0.95 * R)), 0.5)
    for at in (0.3, 0.5, 0.7):
        b.add(at, b.scrape(0.05, 2200, 8000, 120, 0.2), 0.8).add(at + 0.045, b.clack(2300, 0.006, 0.2), 0.9)
    return b.y


def welder_light(seed):
    b = Bench(0.8, seed)
    b.add(0, b.thump(120, 46, 0.09), 1.0).add(0, b.burst(80, 900, 0.09, 0.01), 1.0)
    return b.add(0.02, flame(b, 0.7) * np.exp(-np.arange(int(0.7 * R)) / R / 0.3), 0.7).y


def welder_roar(seed):
    """Begins and ends silent, as they overlap in the game."""
    b = Bench(1.2, seed)
    return b.add(0, flame(b, 1.2) * np.sin(np.pi * np.linspace(0, 1, int(1.2 * R))) ** 1.2).y


def welder_burn(seed):
    """What it does to the one who plays."""
    b = Bench(0.35, seed)
    b.add(0, breath(b, 0.3, 500, 3800, 0.15), 1.0).add(0, b.crunch(0.25, 1500, 7000, 70, 0.01, 0.1, 0.003), 0.5)
    return b.add(0, b.thump(110, 60, 0.03), 0.5).y


def welder_weak(seed):
    """The bottle rings, and leaks."""
    b = Bench(1.0, seed)
    b.add(0, b.metal(330, 3600, 0.22, 26), 1.0).add(0, b.burst(1200, 8000, 0.004, 0.0001), 0.6)
    t = np.arange(int(0.8 * R)) / R
    return b.add(0.02, hiss(b, 0.8)[: len(t)] * np.exp(-t / 0.3), 0.7).y


def welder_hurt(seed):
    b = Bench(0.7, seed)
    return b.add(0, voice(b, b.vary(0.45), b.vary(82), 50, CHEST, 0.9, 0.015), 1.0).add(0.2, breath(b, 0.3, 300, 1400, 0.2), 0.25).y


def welder_die(seed):
    """It goes down slowly: knees, then all of the plate, then the gas."""
    b = Bench(3.0, seed)
    b.add(0, voice(b, 1.4, 74, 30, CHEST, 1.0, 0.03), 0.9)
    for at, much in ((0.5, 0.5), (1.33, 1.0)):
        b.add(at, b.thump(95, 36, 0.10), much).add(at, b.metal(260, 3800, 0.12, 44), 0.6 * much).add(at, b.burst(120, 900, 0.05), 0.5 * much)
    t = np.arange(int(1.4 * R)) / R
    return b.add(1.5, hiss(b, 1.4)[: len(t)] * np.exp(-t / 0.5), 0.22).hall(0.35, 0.2).y


def welder_step(seed, k):
    """Heavy boots, with iron on them."""
    b = Bench(0.45, seed)
    b.add(0, b.thump(b.vary(92), 40, 0.05), 1.0).add(0, b.burst(150, 1400, 0.02), 0.6)
    return b.add(0.03, b.metal(700, 4600, 0.03, 24), 0.22).add(b.vary(0.13), b.rattle(0.1, 1400, 6000, 4), 0.12).y


GULLET = ((330, 1.0), (760, 0.9), (1650, 0.35))                       # long, and open at the end


def deer_breathe(seed):
    """It pulls at the grass, and chews."""
    b = Bench(1.6, seed)
    b.add(0, breath(b, 0.16, 1500, 6000, 0.7), 0.5)
    for at in (0.5, 0.86, 1.22):
        b.add(b.vary(at, 0.05), b.crunch(0.11, 500, 2600, 60, 0.004, 0.04, 0.01), b.rng.uniform(0.5, 0.9))
    return b.y


def deer_notice(seed):
    """A bark: short, hoarse, and it carries over the hill."""
    b = Bench(1.5, seed)
    b.add(0, voice(b, b.vary(0.26), b.vary(400), 210, GULLET, 0.8, 0.006), 1.0).add(0, breath(b, 0.2, 500, 2600, 0.1), 0.45)
    return b.hall(0.7, 0.2, 2600).y


def deer_hurt(seed):
    b = Bench(0.6, seed)
    return b.add(0, voice(b, b.vary(0.34), b.vary(520), 360, GULLET, 0.9, 0.01), 1.0).add(0, breath(b, 0.2, 700, 3000, 0.1), 0.4).y


def deer_die(seed):
    """A last breath, and it falls into the grass."""
    b = Bench(1.5, seed)
    b.add(0, voice(b, 0.5, 430, 170, GULLET, 1.0, 0.01), 0.8).add(0.1, breath(b, 0.8, 300, 1800, 0.1), 0.6)
    b.add(0.6, b.thump(120, 48, 0.06), 1.0).add(0.6, b.burst(300, 1500, 0.03), 0.4)
    return b.add(0.74, b.thump(140, 60, 0.03), 0.4).y


def deer_step(seed, k):
    """Two hooves in soft ground, nearly at once."""
    b = Bench(0.24, seed)
    for at in (0.0, b.vary(0.055, 0.2)):
        b.add(at, b.thump(b.vary(150, 0.1), 62, 0.022), b.rng.uniform(0.7, 1)).add(at, b.clack(b.vary(900, 0.15), 0.006, 0.3), 0.3)
        b.add(at, b.burst(400, 2400, 0.012), 0.25)
    return b.y


# How many of each, and how loud at most.
WELDER = {"breathe": (welder_breathe, 3, 0.42), "notice": (welder_notice, 2, 0.75), "wind_up": (welder_wind_up, 2, 0.75), "light": (welder_light, 2, 0.85), "roar": (welder_roar, 4, 0.75), "burn": (welder_burn, 3, 0.60), "weak": (welder_weak, 2, 0.80), "hurt": (welder_hurt, 3, 0.60), "clank": (clank, 3, 0.60), "flesh": (flesh, 3, 0.50), "die": (welder_die, 2, 0.85)}
DEER = {"breathe": (deer_breathe, 3, 0.16), "notice": (deer_notice, 3, 0.80), "hurt": (deer_hurt, 2, 0.60), "flesh": (flesh, 3, 0.50), "die": (deer_die, 2, 0.65)}
# Those that do not walk as people do: how loud their steps are.
STEPS = {"welder": (welder_step, 4, 0.60), "deer": (deer_step, 6, 0.50)}
