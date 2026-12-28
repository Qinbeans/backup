"""What somebody sounds like who is badly hurt: a man's laboured breath, in and out, and grunts through closed teeth at every step with a broken leg. Without a mask for the player, and with one for whoever wears it."""
import numpy as np
from scipy.signal import butter, lfilter, sosfilt

from synth import R, Bench

# As long as the rules let a breath take, in seconds (crates/backup-sim/src/injuries/heaving.rs): until it is in, and until it is out.
IN, OUT = 50 / 60, 115 / 60


def throat(x, formants):
    """Through a mouth: one resonance for each (pitch, width, how loud)."""
    y = np.zeros_like(x)
    for pitch, width, loud in formants:
        r = np.exp(-np.pi * width / R)
        y += loud * lfilter([1 - r], [1, -2 * r * np.cos(2 * np.pi * pitch / R), r * r], x) * np.sqrt(pitch / width)
    return y


def level(x):
    return x / (np.sqrt((x**2).mean()) + 1e-9)


def swell(n, points):
    """Smoothly from one (part, how loud) to the next."""
    t = np.linspace(0, 1, n)
    at, loud = np.array(points).T
    i = np.clip(np.searchsorted(at, t, "right") - 1, 0, len(at) - 2)
    p = np.clip((t - at[i]) / (at[i + 1] - at[i]), 0, 1)
    return loud[i] + (loud[i + 1] - loud[i]) * p * p * (3 - 2 * p)


def folds(b, seconds, pitches, rough=0.3):
    """Vocal folds: they open slowly and shut at once. No two pulses are alike, and `rough` ones even less."""
    n = int(seconds * R)
    f = np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(pitches)), pitches)
    x, at, odd = np.zeros(n), 0.0, False
    while at < n - 1:
        period = R / f[int(at)] * (1 + b.rng.normal(0, 0.008 + 0.02 * rough))
        loud = (1 + b.rng.normal(0, 0.04 + 0.10 * rough)) * (1 - 0.35 * rough * odd)
        i, m = int(at), int(period * 0.62)
        t = np.arange(m) / m
        pulse = np.where(t < 0.72, 0.5 - 0.5 * np.cos(np.pi * t / 0.72), np.cos(np.pi / 2 * (t - 0.72) / 0.28))
        m = min(m, n - i)
        x[i : i + m] += pulse[:m] * loud
        at, odd = at + period, not odd
    return np.diff(x, prepend=0)


def air(b, seconds, low, high):
    x = b.noise(seconds)
    return level(sosfilt(butter(2, [low, high], "band", fs=R, output="sos"), x))


def mask(x):
    """Behind rubber and a filter: dull, and a little like in a tube."""
    y = sosfilt(butter(2, 1500, "low", fs=R, output="sos"), x)
    tube = sosfilt(butter(2, [520, 680], "band", fs=R, output="sos"), x)
    return y + 0.8 * tube


def heave(seed, masked=False):
    """In through an open mouth, a catch, and out again with a little voice in it. Evenly: a flutter makes a horse of it."""
    b = Bench(2.15, seed)
    big = b.vary(1.04, 0.04)
    x = throat(air(b, IN * b.vary(0.95, 0.03), 300, 6900), [(810 * big, 270, 0.50), (1590 * big, 270, 0.80), (2670 * big, 350, 0.60), (3900 * big, 600, 0.45)])
    b.add(0, level(x) * swell(len(x), [(0, 0), (0.25, 0.45), (0.71, 1.0), (0.93, 0.6), (1, 0)]), 0.50)
    x = throat(air(b, (OUT - IN) * b.vary(0.89, 0.05), 150, 6900), [(740 * big, 190, 1.0), (1280 * big, 215, 0.67), (2550 * big, 320, 0.35), (3500 * big, 500, 0.36)])
    b.add(IN + 0.03, level(x) * swell(len(x), [(0, 0), (0.11, 1.0), (0.35, 0.7), (0.7, 0.28), (1, 0)]))
    start = b.vary(119, 0.08)
    x = folds(b, b.vary(0.37, 0.1), [start, start * 1.04, start * 0.86], 0.4)
    x = throat(x, [(740 * big, 90, 1.0), (1280 * big, 130, 0.40), (2550 * big, 200, 0.12)])
    b.add(IN + 0.05, level(x) * swell(len(x), [(0, 0), (0.15, 1.0), (0.45, 0.6), (1, 0)]), b.rng.uniform(0.45, 0.80))
    if masked:
        b.y = mask(b.y)
    return b.y


def grunt(seed, masked=False):
    """Held back, through closed teeth: the throat opens with a knock, hums for a moment, falls, and lets the rest of the air go."""
    b = Bench(0.6, seed)
    big = b.vary(1.0, 0.05)
    long, start = b.vary(0.21, 0.22), b.vary(126, 0.13)
    x = folds(b, long, [start * 0.92, start * 1.12, start, start * 0.72], b.rng.uniform(0.2, 0.5))
    x = level(throat(x, [(400 * big, 80, 1.0), (1420 * big, 130, 0.40), (2400 * big, 200, 0.15), (3600 * big, 320, 0.10)]))
    teeth = throat(air(b, long, 600, 7000), [(1420 * big, 300, 1.0), (2400 * big, 300, 0.8), (3800 * big, 700, 0.6)])
    x = x + 0.28 * level(teeth)[: len(x)]
    b.add(0.01, x * swell(len(x), [(0, 0), (0.10, 1.0), (0.55, 0.8), (1, 0)]))
    x = throat(air(b, b.vary(0.18, 0.2), 300, 7000), [(520 * big, 250, 0.5), (1500 * big, 350, 0.9), (2600 * big, 450, 0.7), (3900 * big, 700, 0.4)])
    b.add(0.01 + long * 0.85, level(x) * swell(len(x), [(0, 0), (0.15, 1.0), (1, 0)]), b.rng.uniform(0.25, 0.40))
    if masked:
        b.y = mask(b.y)
    return b.y


# How many of each, and how loud at most.
SOUNDS = {"heave": (heave, 6, 0.30), "grunt": (grunt, 8, 0.26)}
MASKED = {"heave": (heave, 4, 0.42), "grunt": (grunt, 6, 0.50)}
