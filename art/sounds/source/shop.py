"""What a trader's computer says to a deal: one short sound for yes and one for no. And one for news
of the party."""
import numpy as np

from synth import R, Bench


def deal(seed):
    """A drawer unlatches, and a small bell."""
    b = Bench(0.45, seed)
    b.add(0, b.clack(1500, 0.010, 0.5), 0.8)
    t = np.arange(int(0.35 * R)) / R
    for at, pitch in ((0.05, 1318.0), (0.12, 1976.0)):
        b.add(at, np.sin(2 * np.pi * pitch * t) * np.exp(-t / 0.08), 0.7)
    return b.y


def refusal(seed):
    """Two low buzzes."""
    b = Bench(0.36, seed)
    t = np.arange(int(0.11 * R)) / R
    buzz = np.sign(np.sin(2 * np.pi * 116 * t)) * np.minimum(1, t / 0.004) * np.minimum(1, (0.11 - t) / 0.01)
    return b.add(0, buzz, 0.8).add(0.16, buzz, 0.8).y


def notice(seed):
    """Two soft notes going up, twice: somebody else has changed something."""
    b = Bench(0.75, seed)
    t = np.arange(int(0.30 * R)) / R
    for at, pitch in ((0.0, 659.0), (0.11, 880.0), (0.36, 659.0), (0.47, 880.0)):
        tone = np.sin(2 * np.pi * pitch * t) + 0.25 * np.sin(4 * np.pi * pitch * t)
        b.add(at, tone * np.minimum(1, t / 0.006) * np.exp(-t / 0.07), 0.6)
    return b.y
