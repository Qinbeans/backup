"""Louder without a higher peak: what stands out is held back, so that all of a short sound comes closer to it."""
import numpy as np
from scipy.ndimage import maximum_filter1d
from scipy.signal import sosfiltfilt, butter

from synth import R


def pressed(y, by):
    """`by` so many decibels. The gain follows slowly, so that it still sounds the same."""
    y = y / np.abs(y).max() * 10 ** (by / 20)
    high = maximum_filter1d(np.abs(y), int(0.0025 * R) | 1)
    follow = np.maximum(sosfiltfilt(butter(1, 260, "low", fs=R, output="sos"), high), 1e-6)
    return np.tanh(y / np.maximum(follow, 1) * 1.2)
