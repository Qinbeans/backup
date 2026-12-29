"""What the quiet guns in 9x39 sound like. No bullet of theirs breaks the sound barrier, so there is no crack. From the Shaft and
the Threadcutter there is a cough of gas, and then the bolt, which nothing hides. The Thunderstorm has no silencer unless one
puts it on: a short dull boom, and everything that moves is beside the ear."""
import dna
import rifles
from guns import MANY, ONCE
from synth import Bench

PITCH = {"shaft": 0.96, "threadcutter": 0.92, "thunderstorm": 0.82}
LOOSE = {"shaft": 0.13, "threadcutter": 0.03, "thunderstorm": 0.09}               # three tubes on a hinge, wood, and a magazine that wobbles
rifles.PITCH.update(PITCH)
rifles.LOOSE.update(LOOSE)
dna.PITCH.update(PITCH)
dna.LOOSE.update(LOOSE)
# How big each is, for `muffled.py`: what one hears of those that have a silencer on them.
SHOT = {"shaft": dict(body=0.090), "threadcutter": dict(body=0.100), "thunderstorm": dict(body=0.105)}
GAS = {"shaft": (0.040, 0.30), "threadcutter": (0.050, 0.22)}                     # how long it takes to leave, and how loud the bolt is beside it


def cough(gun, seed, last=False):
    b, p = Bench(1.1, seed), PITCH[gun]
    long, bolt = GAS[gun]
    long = b.vary(long)
    b.add(0, b.burst(260, 1500, long, 0.0010), 1.7).add(0.001, b.burst(1500, 6200, long * 0.55, 0.0008), 0.55)
    b.add(0.010, b.burst(500, 2600, long * 2.4, 0.010), 0.34).add(0, b.thump(150, 62, 0.055), 0.70)
    b.drive(1.5)
    b.add(b.vary(0.024, 0.08), b.clack(1050 * p, 0.018, 0.7), 1.6 * bolt).add(0.026, b.metal(900, 4600, 0.030, 14), 0.8 * bolt)
    b.add(b.vary(0.062, 0.08), b.clack(1350 * p, 0.016, 0.6), 1.9 * bolt).add(0.066, b.rattle(0.040, 1800, 7200, 7), LOOSE[gun])
    if last:                                                                     # it shuts on nothing
        b.add(0.068, b.metal(1500, 6200, 0.050), 0.9 * bolt)
    return b.hall(0.30, 0.10).drive(1.2).y


def boom(gun, seed, last=False):
    b = Bench(1.6, seed)
    d = b.vary(0.060)
    b.add(0, b.burst(280, 1500, d * 1.7, 0.0004), 2.5).add(0.001, b.burst(700, 6000, d * 0.6, 0.0004), 0.8)
    b.add(0.006, b.burst(120, 560, d * 3.0, 0.002), 0.9).add(0, b.thump(150, 46, b.vary(0.10)), 0.75)
    b.drive(2.4)
    b.add(b.vary(0.026, 0.08), b.clack(760, 0.026, 0.9), 0.50).add(b.vary(0.070, 0.08), b.clack(940, 0.022, 0.9), 0.52)
    if last:
        b.add(0.074, b.metal(1100, 5200, 0.050), 0.30)
    return b.hall(0.58, 0.22).drive(1.3).y


def fire(gun, seed, last=False):
    return (boom if gun == "thunderstorm" else cough)(gun, seed, last)


def magazine_out(gun, seed):
    """The catch, and then it is rocked off its hook."""
    b, p = Bench(0.5, seed), PITCH[gun]
    b.add(0, b.clack(1900 * p, 0.008, 0.2), 0.70).add(0.040, b.clack(1100 * p, 0.012, 0.4, 0.6), 0.50)
    return b.add(0.060, b.scrape(0.150, 1200, 6200, 70, 0.2), 0.34).add(0.200, b.clack(1050 * p, 0.012, 0.3, 0.6), 0.30).y


def magazine_in(gun, seed):
    """The hook finds its edge, it swings back, and the catch snaps over."""
    b, p = Bench(0.6, seed), PITCH[gun]
    b.add(0, b.clack(980 * p, 0.012, 0.4, 0.55), 0.55).add(0.050, b.scrape(0.080, 1100, 5600, 60, 0.3), 0.32)
    b.add(0.150, b.clack(800 * p, 0.022, 1.0, 0.62), 1.0).add(0.156, b.clack(2300 * p, 0.010, 0.1), 0.72)
    return b.add(0.158, b.metal(1400, 5600, 0.034), 0.22).y


def selector(gun, seed):
    """The long lever scrapes over its plate, and one can hear it across a room."""
    b, p = Bench(0.3, seed), PITCH[gun]
    b.add(0, b.clack(1500 * p, 0.008, 0.2), 0.35).add(0.006, b.scrape(0.055, 2200, 9000, 120, 0.3), 0.42)
    return b.add(0.066, b.clack(1750 * p, 0.012, 0.35), 1.0).add(0.068, b.metal(1900, 7600, 0.024), 0.34).y


OWN = dna.OWN | {
    "fire": (fire, MANY), "fire_last": (lambda gun, seed: fire(gun, seed, True), ONCE), "magazine_out": (magazine_out, ONCE),
    "magazine_in": (magazine_in, ONCE), "selector": (selector, ONCE)}
SOUNDS = {gun: OWN for gun in PITCH}
