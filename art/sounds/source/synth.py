"""Building blocks for sounds made from nothing: blasts, clicks, ringing metal, scrapes. Then the PS1."""
import numpy as np
from numba import njit
from scipy.signal import butter, resample_poly, sosfilt

R = 44100


class Bench:
    """One sound being put together. The same seed always gives the same sound."""

    def __init__(self, seconds, seed):
        self.y = np.zeros(int(seconds * R))
        self.rng = np.random.default_rng(seed)

    def add(self, at, x, gain=1.0):
        i = int(max(0, at) * R)
        x = x[: max(0, len(self.y) - i)]
        self.y[i : i + len(x)] += x * gain
        return self

    def vary(self, x, by=0.06):
        return x * (1 + self.rng.uniform(-by, by))

    def noise(self, seconds):
        return self.rng.standard_normal(int(seconds * R))

    def burst(self, low, high, decay, attack=0.0004, seconds=None):
        """Noise between two pitches that dies away."""
        n = self.noise(seconds or decay * 7)
        t = np.arange(len(n)) / R
        x = sosfilt(butter(2, [low, min(high, R * 0.49)], "band", fs=R, output="sos"), n)
        return x / (np.abs(x).max() + 1e-9) * np.exp(-t / decay) * np.minimum(1, t / attack)

    def thump(self, start, end, decay, fall=0.018):
        """The low body of a hit: a tone that falls quickly."""
        t = np.arange(int(decay * 7 * R)) / R
        return np.sin(2 * np.pi * (end * t + (start - end) * fall * (1 - np.exp(-t / fall)))) * np.exp(-t / decay) * np.minimum(1, t / 0.0008)

    def metal(self, low, high, decay, modes=34, tilt=0.8):
        """Struck metal: many uneven tones close together, each dying at its own speed. Too many to hear a note."""
        t = np.arange(int(decay * 8 * R)) / R
        x = np.zeros_like(t)
        for f in np.exp(self.rng.uniform(np.log(low), np.log(high), modes)):
            fade = decay * self.rng.uniform(0.35, 1.25) * (low * 2 / (f + low)) ** 0.35
            x += self.rng.uniform(0.3, 1) * (low / f) ** (1 - tilt) * np.sin(2 * np.pi * f * t + self.rng.uniform(0, 6.28)) * np.exp(-t / fade)
        return x / (np.abs(x).max() + 1e-9) * np.minimum(1, t / 0.0002)

    def clack(self, pitch, decay=0.012, weight=0.5, bright=0.75):
        """Two hard parts meeting. They never meet once: a few contacts within a few thousandths of a second."""
        n = int(max(decay * 9, 0.09) * R)
        x = np.zeros(n)
        at, g = 0.0, 1.0
        for _ in range(self.rng.integers(2, 5)):
            i = int(at * R)
            for part, k in ((self.burst(2500, 12000, 0.0016, 0.0001), 0.75), (self.metal(max(pitch, 900), 8800, decay, tilt=bright), 0.95), (self.burst(500, 1900, 0.005), weight * 0.42)):
                part = part[: n - i]
                x[i : i + len(part)] += part * k * g
            at, g = at + self.rng.uniform(0.0025, 0.0075), g * self.rng.uniform(0.35, 0.7)
        return x

    def scrape(self, seconds, low, high, rough=90, rise=0.5):
        """One part sliding along another, catching as it goes."""
        n = self.noise(seconds)
        t = np.linspace(0, 1, len(n))
        x = sosfilt(butter(2, [low, high], "band", fs=R, output="sos"), n)
        catch = np.interp(np.arange(len(n)), np.arange(0, len(n) + R // rough, R // rough), self.rng.uniform(0.25, 1, len(np.arange(0, len(n) + R // rough, R // rough))))
        shape = np.minimum(1, t / max(rise, 0.01)) * np.minimum(1, (1 - t) / 0.12)
        return x / (np.abs(x).max() + 1e-9) * catch * shape

    def crunch(self, seconds, low, high, grains, attack=0.006, fade=0.05, size=0.004):
        """Grit under a sole: hundreds of tiny breaks, thick at first and then thinning out."""
        n = int(seconds * R)
        t = np.arange(n) / R
        shape = np.minimum(1, t / attack) * np.exp(-t / fade)
        x = np.zeros(n)
        for i in self.rng.choice(n, grains, p=shape / shape.sum()):
            m = int(self.rng.uniform(0.5, 2) * size * R)
            m = min(m, n - i)
            x[i : i + m] += self.rng.standard_normal(m) * np.exp(-np.arange(m) / (m / 4 + 1)) * self.rng.uniform(0.15, 1) * shape[i] ** 0.3
        x = sosfilt(butter(2, [low, high], "band", fs=R, output="sos"), x)
        return x / (np.abs(x).max() + 1e-9)

    def rattle(self, seconds, low, high, hits):
        """Loose parts and a spring settling: a run of tiny contacts, each weaker."""
        x = np.zeros(int((seconds + 0.06) * R))
        for at in np.sort(self.rng.uniform(0, seconds, hits)):
            part = self.metal(low, high, 0.006, 14)
            i = int(at * R)
            part = part[: len(x) - i]
            x[i : i + len(part)] += part * self.rng.uniform(0.3, 1) * (1 - 0.8 * at / seconds)
        return x

    def hall(self, amount, decay, dull=2600):
        """The dead factory around it: a few hard walls, then what is left."""
        n = int(decay * 5 * R)
        ir = self.rng.standard_normal(n) * np.exp(-np.arange(n) / (decay * R)) * 0.16
        for at, g in ((0.019, 0.8), (0.031, 0.6), (0.047, 0.65), (0.071, 0.4), (0.103, 0.35)):
            ir[int(at * R)] += g * 3
        ir = sosfilt(butter(1, dull, "low", fs=R, output="sos"), ir)
        ir /= np.sqrt((ir**2).sum())
        size = 1 << int(np.ceil(np.log2(len(self.y) + n)))
        wet = np.fft.irfft(np.fft.rfft(self.y, size) * np.fft.rfft(ir, size), size)[: len(self.y)]
        self.y = self.y + wet * amount
        return self

    def drive(self, amount):
        """Too loud for the microphone, on purpose."""
        self.y = np.tanh(self.y / (np.abs(self.y).max() + 1e-9) * amount)
        return self


FILTERS = np.array([[0, 0], [60, 0], [115, -52], [98, -55], [122, -60]]) / 64


@njit(cache=True)
def _adpcm(x, filters):
    """The PS1's sound chip: 28 samples at a time, 4 bits each, guessed from the two before."""
    out = np.zeros(len(x))
    a = b = 0.0
    best = np.zeros(28)
    keep = np.zeros(28)
    for s in range(0, len(x) - 27, 28):
        lowest = 1e30
        ba = bb = 0.0
        for f in range(5):
            for shift in range(13):
                step = 2.0 ** (12 - shift)
                p, q, err = a, b, 0.0
                for i in range(28):
                    guess = p * filters[f, 0] + q * filters[f, 1]
                    v = min(7.0, max(-8.0, np.round((x[s + i] - guess) / step)))
                    y = min(32767.0, max(-32768.0, guess + v * step))
                    err += (x[s + i] - y) ** 2
                    keep[i] = y
                    q, p = p, y
                if err < lowest:
                    lowest, ba, bb = err, p, q
                    best[:] = keep
        out[s : s + 28] = best
        a, b = ba, bb
    return out


def ps1(y, rate=22050, loud=0.95):
    """One channel, few samples a second, 4 bits each."""
    assert R % rate == 0, rate
    y = resample_poly(y, 1, R // rate)
    y = y / (np.abs(y).max() + 1e-9) * loud * 32767
    y = np.append(y, np.zeros(-len(y) % 28))
    return _adpcm(y, FILTERS) / 32768, rate


def trim(y, rate, floor=0.004):
    """Ends where it can no longer be heard."""
    on = np.nonzero(np.abs(y) > floor)[0]
    y = y[: min(len(y), on[-1] + rate // 50)] if len(on) else y[: rate // 20]
    n = min(len(y), rate // 60)
    y[-n:] *= np.linspace(1, 0, n)
    return y
