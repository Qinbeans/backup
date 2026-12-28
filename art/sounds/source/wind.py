"""Wind in the tops of conifers: each gust begins and ends silent, and they overlap in the game."""
import numpy as np

from npcs import band
from synth import R, Bench


def gust(seed, seconds=8.0):
    b = Bench(seconds, seed)
    t = np.linspace(0, 1, int(seconds * R))
    # How hard it blows, which never stays the same for long.
    knots = np.linspace(0, 1, 11)
    blows = np.interp(t, knots, b.rng.uniform(0.35, 1.0, len(knots)))
    low = band(b.noise(seconds), 90, 320)[: len(t)]
    needles = band(b.noise(seconds), 500, 2300)[: len(t)]
    # It hisses more in the needles the harder it blows.
    x = low * blows * 1.0 + needles * blows**2.5 * 0.55
    return b.add(0, x * np.sin(np.pi * t) ** 2).y
