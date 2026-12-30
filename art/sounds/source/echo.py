"""What comes back of a shot from the walls around it, without the shot itself: a house, a long narrow tunnel, a wide low vault and
a hall. All guns share them. Each is a bang that bounces around a box of that size, and what is high dies first. After a
silencer there is less to bounce, and it is over sooner: a full tail behind a soft shot sounds like a ball in a gym."""
import numpy as np
from scipy.signal import butter, sosfilt

from synth import Bench, R

# How long, high and wide in metres, how much the walls give back of what is low and what is high, and in seconds how early it
# begins, and how long it takes until only a third is left (`fades` in src/audio/echo/mod.rs has the same).
PLACES = {
    "room": ((6.0, 2.7, 4.5), (0.74, 0.58), 0.006, 0.055),
    "tunnel": ((60.0, 2.6, 3.0), (0.86, 0.74), 0.010, 0.170),
    "vault": ((50.0, 4.0, 13.0), (0.80, 0.68), 0.016, 0.210),
    "hall": ((38.0, 9.5, 30.0), (0.77, 0.64), 0.028, 0.300),
}
SOUND = 343.0
# How much shorter it is after a silencer.
SOONER = 0.45
# How evenly it falls, from 0, as it bounces, to 1, and how far its peaks may stand out.
EVEN = 0.8
CREST = 1.8


def bounces(b, size, back, seconds):
    """When what bounced comes back, how loud, and how much of it is high."""
    far = seconds * SOUND
    here = np.array([size[0] * 0.43, 1.5, size[2] * 0.39])
    ear = here + [0.5, 0.1, 0.3]
    most = [min(int(far / n) + 1, 60) for n in size]
    along = []
    for axis, count in enumerate(most):
        k = np.arange(-count, count + 1)
        at = np.where(k % 2 == 0, k * size[axis] + here[axis], (k + 1) * size[axis] - here[axis]) - ear[axis]
        along.append((at, np.abs(k)))
    x, y, z = np.meshgrid(*(at for at, _ in along), indexing="ij", sparse=True)
    i, j, k = np.meshgrid(*(n for _, n in along), indexing="ij", sparse=True)
    away, met = np.sqrt(x * x + y * y + z * z).ravel(), (i + j + k).ravel()
    on = (met > 0) & (away < far)
    away, met = away[on], met[on]
    # Real walls are rough: the more of them, the less of a clean copy is left.
    late = away / SOUND * (1 + b.rng.uniform(-0.012, 0.012, len(away)) * np.minimum(met, 6))
    turned = np.where(b.rng.uniform(0, 1, len(away)) < np.minimum(met * 0.12, 0.5), -1.0, 1.0)
    return [np.bincount((late * R).astype(int), turned * share**met / away, int(seconds * R * 1.1)) for share in back]


def fold(x, y):
    size = 1 << int(np.ceil(np.log2(len(x) + len(y))))
    return np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(y, size), size)[: len(x)]


def echo(place, seed, soft=False):
    size, back, begins, fades = PLACES[place]
    if soft:
        fades, back = fades * SOONER, [share**2.2 for share in back]
    seconds = fades * 6
    b = Bench(seconds, seed)
    low, high = bounces(b, size, back, seconds)
    split = butter(2, 900, "low", fs=R, output="sos"), butter(1, 900, "high", fs=R, output="sos")
    came = sosfilt(split[0], low[: len(b.y)]) + sosfilt(split[1], high[: len(b.y)])
    bang = Bench(0.12, seed + 1)
    if soft:
        bang.add(0, bang.burst(350, 2200, 0.012, 0.001), 1.0)
    else:
        bang.add(0, bang.burst(260, 1800, 0.018, 0.0006), 1.4).add(0, bang.burst(900, 5200, 0.007, 0.0004), 1.3).add(0, bang.thump(150, 70, 0.022), 0.20)
    wet = fold(came, bang.y)
    wet = sosfilt(butter(2, [130 if soft else 85, 4200], "band", fs=R, output="sos"), wet)
    t = np.arange(len(wet)) / R
    # The first walls would stand out like a second shot, and the last ones be lost behind the first. Held to an even fall it is
    # heard below a loud gun, and still bounces.
    level = np.sqrt(np.convolve(wet**2, np.hanning(R // 16) / np.hanning(R // 16).sum(), "same")) + 1e-9
    wet = wet / level**EVEN
    wet /= np.sqrt((wet**2).mean()) * CREST
    # It swells behind the shot, not on top of it, and its end is no edge.
    swells = np.clip(t / (begins * 2), 0, 1) ** 2 * np.clip((seconds - t) / (seconds * 0.2), 0, 1)
    b.y = np.tanh(wet) * np.exp(-t / fades) * swells
    return b.y
