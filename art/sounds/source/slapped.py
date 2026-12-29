"""Shots of the 8.6 guns through a silencer: a hard, flat slap with a little body, and gas behind it. A heavy bullet that is
slower than sound, and a lot of gas from a short case. Hardly any bass, or it thuds, and no tone, or it squeaks."""
import numpy as np
from scipy.signal import butter, sosfilt, sosfiltfilt

from muffled import muffled
from synth import R, Bench


def whole(y):
    return y / np.abs(y).max()


def high(y, pitch, order):
    return butter(order, pitch, "high", fs=R, output="sos"), y


def breath(y, seed, much):
    """A narrow breath of noise that bends down, as when something wet lets go."""
    b, long = Bench(0.5, seed), 0.030
    n = b.noise(long)
    u = np.arange(len(n)) / R / long
    x = np.zeros(len(n))
    for pitch, weight in ((2300, 1 - u), (1700, u)):
        x += sosfilt(butter(2, [pitch * 0.86, pitch * 1.16], "band", fs=R, output="sos"), n) * weight
    x = whole(x * np.sin(np.pi * u) ** 1.5)
    i = int(0.007 * R)
    y[i : i + len(x)] += much * x
    return whole(y)


def edge(shot, k):
    """Skin on a hard surface: nearly all of it in the first few thousandths, and a second hit right behind it."""
    b = Bench(0.5, 1300 + k)
    b.add(0, b.burst(1800, 7000, 0.0028, 0.00003), 1.6).add(0.0002, b.burst(1000, 3400, 0.0075, 0.00008), 2.0)
    b.add(b.vary(0.011, 0.08), b.burst(1300, 4800, 0.0045, 0.00005), 0.7)
    b.drive(3.0)
    gas = whole(sosfiltfilt(*high(whole(muffled(shot, 700 + k)), 900, 4)))
    return breath(sosfilt(*high(whole(b.y) + 0.30 * gas, 450, 4)), 900 + k, 0.10)


def body(shot, k):
    """The same hand, heard fuller."""
    b = Bench(0.5, 1300 + k)
    b.add(0, b.burst(1100, 5200, 0.0035, 0.00005), 1.5).add(0.0004, b.burst(650, 2100, 0.011, 0.0002), 2.0)
    b.add(b.vary(0.0085, 0.1), b.burst(900, 3000, 0.0077, 0.0002), 0.75)
    b.drive(2.2)
    return sosfilt(*high(whole(0.62 * whole(muffled(shot, 700 + k)) + 1.5 * whole(b.y)), 260, 2))


def slapped(shot, k):
    """The `k`th of them. Both are one hit, so they are clipped together."""
    return np.tanh(1.5 * whole(0.55 * whole(edge(shot, k)) + 0.45 * whole(body(shot, k))))
