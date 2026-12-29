"""What the UGVs sound like: the motor of a drill that whines through its gears, tracks that clatter, and servos. One hears
the motor round a corner, long before the lamp. What waits hums so quietly that one has to stand still for it."""
import numpy as np

from npcs import band, clank, hit
from synth import R, Bench


def motor(b, seconds, pitches, load=0.4, gears=6.3):
    """Brushes and gears, at pitches that are spread evenly over the time. load: how rough it runs."""
    n = int(seconds * R)
    t = np.linspace(0, 1, n)
    f = np.interp(t, np.linspace(0, 1, len(pitches)), pitches)
    f = f * (1 + 0.012 * np.interp(t, np.linspace(0, 1, 30), b.rng.uniform(-1, 1, 30)))
    turn = np.cumsum(f) / R
    x = sum(g * np.sin(2 * np.pi * k * turn + p) for k, g, p in ((1, 0.7, 0), (2, 1.0, 1), (3, 0.45, 2), (5, 0.3, 0.5)))
    x = x + 0.35 * np.sin(2 * np.pi * gears * turn) * (0.7 + 0.3 * np.sin(2 * np.pi * turn))
    brushes = band(b.noise(seconds)[:n], 1800, 7000)
    x = x + load * brushes / (np.abs(brushes).max() + 1e-9) * (1 + np.sin(2 * np.pi * 2 * turn))
    return x / (np.abs(x).max() + 1e-9)


def swell(x, rises, falls):
    t = np.arange(len(x)) / R
    return x * np.minimum(1, t / rises) * np.minimum(1, (t[-1] - t) / falls)


def servo(b, seconds, start, end):
    return swell(motor(b, seconds, (start, end, end * 0.98), 0.15, 4.0), 0.02, 0.04)


def spark(b, at, much=0.5):
    for _ in range(int(b.rng.integers(3, 7))):
        b.add(at + b.rng.uniform(0, 0.25), b.burst(2200, 11000, 0.004, 0.0001), much * b.rng.uniform(0.3, 1))
    return b


def drives(low):
    """One stretch of driving. They overlap, and so become one long one."""
    def step(seed):
        b = Bench(0.62, seed)
        by = b.vary(1.0, 0.03)
        b.add(0, swell(motor(b, 0.6, (low * by, low * 1.04 * by, low * by), 0.35), 0.12, 0.25), 0.75)
        for i in range(4):                                            # each link that comes down
            at = 0.05 + i * 0.12
            b.add(b.vary(at, 0.08), b.clack(b.vary(1100, 0.2), 0.006, 0.6), 0.28)
            b.add(b.vary(at, 0.08), b.thump(b.vary(130, 0.1), 70, 0.012), 0.30)
        return b.add(0.02, b.scrape(0.5, 300, 2400, 40, 0.3), 0.16).y
    return step


def waits(seed):
    """A servo that turns the camera, over a faint hum."""
    b = Bench(1.5, seed)
    b.add(0, swell(motor(b, 1.4, (50, 50), 0.05, 2.0), 0.4, 0.5), 0.18)
    b.add(0.3, servo(b, b.vary(0.38, 0.2), b.vary(260), b.vary(310)), 0.5)
    return b.add(0.3 + b.vary(0.42, 0.1), b.clack(2100, 0.004, 0.2), 0.12).y


def notices(low):
    """The camera jerks round, something in it beeps twice, and the motor takes hold."""
    def notice(seed):
        b = Bench(1.3, seed)
        b.add(0, servo(b, 0.16, 420, 520), 0.6)
        t = np.arange(int(0.09 * R)) / R
        for at, f in ((0.2, 1250), (0.34, 1250)):
            b.add(at, swell(np.sign(np.sin(2 * np.pi * f * t)) * 0.5 + np.sin(2 * np.pi * f * t), 0.004, 0.01), 0.35)
        return b.add(0.45, swell(motor(b, 0.75, (low * 0.4, low * 1.3, low), 0.6), 0.04, 0.3), 1.0).hall(0.4, 0.18).y
    return notice


def saw_wind_up(seed):
    """The arm goes up, and the disc howls."""
    b = Bench(0.7, seed)
    b.add(0, servo(b, 0.2, 300, 420), 0.5)
    return b.add(0.02, swell(motor(b, 0.62, (120, 420, 640, 700), 0.8, 7.1), 0.03, 0.12), 1.0).drive(1.4).y


def saw_swing(seed):
    b = Bench(0.6, seed)
    b.add(0, swell(motor(b, 0.5, (700, 640, 380), 0.9, 7.1), 0.01, 0.25), 0.9)
    return b.add(0.05, b.metal(700, 5200, 0.03, 26), 0.35).drive(1.4).y


def saw_hit(seed):
    """Through cloth."""
    b = Bench(0.5, seed)
    b.add(0, b.scrape(0.24, 900, 6500, 160, 0.1), 0.9).add(0, b.thump(190, 80, 0.03), 0.8)
    return b.add(0, swell(motor(b, 0.3, (520, 330), 1.0, 7.1), 0.005, 0.1), 0.5).drive(1.6).y


def air(b, seconds):
    x = band(b.noise(seconds), 1500, 8000)
    return x / (np.abs(x).max() + 1e-9)


def ram_wind_up(seed):
    """A winch draws the head back, tooth by tooth."""
    b = Bench(1.0, seed)
    b.add(0, swell(motor(b, 0.75, (90, 130, 190), 0.7), 0.05, 0.05), 0.8)
    for i in range(9):
        b.add(0.05 + i * 0.075, b.clack(900 + 70 * i, 0.006, 0.5), 0.45)
    return b.drive(1.3).y


def ram_swing(seed):
    b = Bench(0.7, seed)
    b.add(0, b.thump(120, 42, 0.05), 1.0).add(0, b.metal(420, 4200, 0.07, 34), 0.8)
    return b.add(0.02, swell(air(b, 0.3), 0.005, 0.25), 0.4).drive(1.5).y


def ram_brace(seed):
    """The motor howls against its brake for a second."""
    b = Bench(1.5, seed)
    b.add(0, b.scrape(0.25, 200, 1800, 50, 0.3), 0.6)
    b.add(0.1, swell(motor(b, 1.2, (70, 150, 170, 230, 300), 1.0), 0.05, 0.15), 1.0)
    for i in range(7):
        b.add(0.1 + i * 0.05, b.clack(900 + 60 * i, 0.006, 0.5), 0.3)
    return b.drive(1.6).hall(0.45, 0.25).y


def ram_crash(seed):
    b = Bench(1.6, seed)
    b.add(0, b.thump(95, 32, 0.10), 1.1).add(0, b.metal(260, 3600, 0.16, 44), 1.0).add(0, b.burst(200, 3000, 0.03), 0.8)
    b.add(0.1, b.rattle(0.5, 900, 5200, 14), 0.35)
    return spark(b, 0.2).add(0.25, swell(motor(b, 0.8, (150, 60, 30), 0.8), 0.03, 0.4), 0.4).hall(0.5, 0.3).y


def crackle(b, seconds, low=100):
    """Current that finds its way through the air."""
    t = np.arange(int(seconds * R)) / R
    x = band(b.noise(seconds)[: len(t)], 1500, 10000) * (np.sin(2 * np.pi * low * t) > 0.3) * np.interp(t, np.linspace(0, seconds, 24), b.rng.uniform(0.1, 1, 24))
    return x / (np.abs(x).max() + 1e-9)


def mast_wind_up(seed):
    """A coil that fills, higher and higher."""
    b = Bench(0.6, seed)
    b.add(0, servo(b, 0.2, 280, 400), 0.4)
    t = np.arange(int(0.5 * R)) / R
    b.add(0, swell(np.sin(2 * np.pi * np.cumsum(900 + 3200 * t) / R), 0.08, 0.05), 0.4)
    return b.add(0.1, crackle(b, 0.4), 0.4).y


def mast_swing(seed):
    b = Bench(0.5, seed)
    return b.add(0, b.clack(1200, 0.01, 0.6), 0.6).add(0, swell(crackle(b, 0.35), 0.004, 0.15), 0.9).y


def mast_hit(seed):
    b = Bench(0.45, seed)
    return b.add(0, b.burst(900, 9000, 0.012, 0.0001), 1.0).add(0, swell(crackle(b, 0.3), 0.004, 0.12), 0.8).add(0, b.thump(180, 80, 0.02), 0.5).drive(1.5).y


def struck(seed):
    """A round goes through thin sheet, and something inside comes loose."""
    b = Bench(0.6, seed)
    b.add(0, b.burst(900, 7000, 0.006, 0.0001), 0.9).add(0, b.metal(420, 3800, 0.035, 26), 0.9)
    return b.add(0.04, b.rattle(0.18, 1600, 7000, 6), 0.4).y


def hurt(seed):
    """The motor stalls for a moment."""
    b = Bench(0.6, seed)
    b.add(0, swell(motor(b, 0.45, (150, 60, 45, 120), 1.0), 0.01, 0.1), 0.8)
    return spark(b, 0, 0.6).y


def grinds(seed):
    """A broken track that drags over its wheel."""
    b = Bench(0.55, seed)
    b.add(0, b.scrape(0.4, 700, 4200, 45, 0.2), 0.8).add(b.vary(0.2, 0.3), b.clack(800, 0.012, 0.7), 0.5)
    return b.add(0, swell(motor(b, 0.45, (85, 60, 80), 1.0), 0.03, 0.15), 0.4).y


def labours(seed):
    """The motor, on what is left of the battery."""
    b = Bench(1.5, seed)
    return spark(b.add(0, swell(motor(b, 1.35, (45, 90, 40, 80, 35), 0.8), 0.15, 0.4), 0.8), 0.5, 0.3).y


def dies(seed):
    """It runs down, the arm falls, and then only the battery fizzes."""
    b = Bench(2.4, seed)
    spark(b, 0, 0.8).add(0, swell(motor(b, 1.1, (190, 120, 60, 18), 0.7), 0.01, 0.2), 1.0)
    b.add(0.62, b.thump(120, 50, 0.04), 0.7).add(0.62, b.metal(320, 3200, 0.07, 30), 0.6).add(0.7, b.rattle(0.3, 1200, 6000, 8), 0.3)
    return b.add(0.9, swell(crackle(b, 1.2, 60), 0.2, 0.9), 0.22).hall(0.35, 0.18).y


def weak(seed):
    b = Bench(0.8, seed)
    return spark(b.add(0, b.metal(300, 2600, 0.05, 30), 0.9).add(0.02, swell(crackle(b, 0.5), 0.005, 0.3), 0.7), 0.05, 0.8).drive(1.4).y


COMMON = {"breathe": (waits, 4, 0.16), "hurt": (hurt, 4, 0.50), "clank": (clank, 3, 0.60), "flesh": (struck, 3, 0.55), "die": (dies, 2, 0.75), "grunt": (grinds, 4, 0.45), "heave": (labours, 3, 0.40)}
MACHINES = {
    "ugv_saw": COMMON | {"notice": (notices(150), 2, 0.70), "wind_up": (saw_wind_up, 2, 0.75), "swing": (saw_swing, 3, 0.65), "hit": (saw_hit, 3, 0.90), "step": (drives(150), 6, 0.46)},
    "ugv_ram": COMMON | {"notice": (notices(85), 2, 0.75), "wind_up": (ram_wind_up, 2, 0.75), "swing": (ram_swing, 3, 0.75), "hit": (hit, 3, 0.95), "step": (drives(85), 6, 0.56),
                         "brace": (ram_brace, 2, 0.90), "crash": (ram_crash, 2, 0.90), "weak": (weak, 2, 0.75)},
    "ugv_mast": COMMON | {"notice": (notices(210), 2, 0.70), "wind_up": (mast_wind_up, 2, 0.60), "swing": (mast_swing, 3, 0.60), "hit": (mast_hit, 3, 0.80), "step": (drives(210), 6, 0.40)},
}
