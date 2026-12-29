"""Shots through a silencer. Not the shot itself made quieter: no crack, no deep tone and no echo, or it sounds like a ball in
a hall. Only gas that is let out quickly, a tight "thwip" that sinks, and then the gun's own parts, which one hears now."""
import numpy as np
from scipy.signal import butter, sosfilt

from synth import R, Bench


def squeezed(b, seconds, start, end, attack):
    """Noise that begins softly and gets darker while it lasts, as something wet does."""
    n = b.noise(seconds)
    t = np.arange(len(n)) / R
    bands = np.geomspace(start, end, 6)
    x, total = np.zeros(len(n)), np.zeros(len(n))
    where = np.clip(t / (seconds * 0.45), 0, 1) * (len(bands) - 1)
    for i, pitch in enumerate(bands):
        part = sosfilt(butter(2, [pitch * 0.55, pitch * 1.35], "band", fs=R, output="sos"), n)
        weight = np.clip(1 - np.abs(where - i), 0, 1)
        x, total = x + part / (np.abs(part).max() + 1e-9) * weight, total + weight
    x *= np.minimum(1, t / attack) ** 1.5 * np.exp(-t / (seconds * 0.24)) / total
    return x / (np.abs(x).max() + 1e-9)


def muffled(shot, seed):
    """`shot` is what the open gun sounds like: a big one lasts longer and is darker."""
    b = Bench(0.5, seed)
    big = (shot["body"] - 0.04) / 0.12                                               # 0 for a pistol, 1 for the longest rifle
    long = b.vary(0.055 + 0.035 * big)
    b.add(0, squeezed(b, long, 2800 - 900 * big, 700 - 250 * big, 0.0012), 1.4)       # the gas
    b.add(0.001, b.burst(200, 650, 0.011 + 0.006 * big, 0.0012), 0.8)                 # what one feels of it
    b.drive(1.4)
    b.add(b.vary(0.034, 0.08), b.clack(1500 - 500 * big, 0.007, 0.3), 0.34)           # back, and forward again
    b.add(b.vary(0.066, 0.08), b.clack(1250 - 400 * big, 0.008, 0.4), 0.31)
    b.y = sosfilt(butter(2, 7000, "low", fs=R, output="sos"), b.y)
    return b.y
