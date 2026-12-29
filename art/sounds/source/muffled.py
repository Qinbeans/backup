"""Shots through a silencer. Not the shot itself made quieter: no crack, and no hard beginning. The gas is squeezed out of the
can, a soft and wet thump that sinks, with a breath of air after it and the gun's own parts, dull, behind it."""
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
    """`shot` is what the open gun sounds like: a deep one stays the deeper one."""
    b = Bench(1.2, seed)
    low, high = shot["mid"]
    deep, body = shot["low"], shot["body"]
    long = b.vary(0.11 + body * 0.75)
    b.add(0, squeezed(b, long, min(high, 1500) * 0.85, low * 0.42, 0.0045), 1.6)       # the squish
    b.add(0.003, b.thump(deep[0] * 0.95, deep[1] * 1.1, b.vary(body * 0.60), 0.030), 0.75)
    b.add(0.016, squeezed(b, long * 1.7, 2600, 900, 0.018), 0.20)                     # air
    b.drive(1.3)
    b.add(b.vary(0.040, 0.08), b.burst(260, 1300, 0.012, 0.0015), 0.16)               # what moves in the gun
    b.add(b.vary(0.078, 0.08), b.burst(320, 1700, 0.010, 0.0012), 0.13)
    b.hall(shot["tail"][0] * 0.35, shot["tail"][1] * 0.6, 1100)
    b.y = sosfilt(butter(2, 3600, "low", fs=R, output="sos"), b.y)
    return b.drive(1.05).y
