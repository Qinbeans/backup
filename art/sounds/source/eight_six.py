"""What the Jukebox and the XRC sound like. A wide, slow bullet from a short case: little crack, and most of it is a low push.
The Jukebox is thin and light, and its one spring is heard. The XRC has the long piston of the HYNA in a stiffer body."""
import dna
import long_rifles
import rifles
from guns import MANY, ONCE
from synth import Bench

SHOT = {
    "jukebox": dict(crack=0.85, mid=(290, 1500), decay=0.056, low=(118, 38), body=0.135, top=7500, tail=(0.70, 0.27)),
    "xrc": dict(crack=0.95, mid=(270, 1650), decay=0.064, low=(126, 37), body=0.145, top=8200, tail=(0.82, 0.30)),
}
PITCH = {"jukebox": 0.98, "xrc": 0.82}
LOOSE = {"jukebox": 0.05, "xrc": 0.07}
for of in (dna, long_rifles, rifles):
    of.PITCH.update(PITCH)
    of.LOOSE.update(LOOSE)
rifles.SHOT.update({"jukebox": SHOT["jukebox"] | dict(ring=0.0, spring=0.30)})


def fire(gun, seed, last=False):
    s, p = SHOT[gun], PITCH[gun]
    b = Bench(2.0, seed)
    d = b.vary(s["decay"])
    b.add(0, b.burst(2300, 12000, 0.0042, 0.0001), 1.4 * s["crack"])
    b.add(0.0016, b.burst(s["mid"][0], s["mid"][1], d * 1.8, 0.0004), 2.5)     # the blast
    b.add(0.001, b.burst(600, s["top"], d * 0.7, 0.0003), 0.9)
    b.add(0.006, b.burst(90, 460, d * 3.8, 0.003), 1.15)
    b.add(0, b.thump(*s["low"], b.vary(s["body"])), 0.90)
    b.drive(2.7)
    if gun == "jukebox":                                                        # everything goes back into a short tube
        b.add(b.vary(0.022, 0.08), b.clack(1150 * p, 0.015, 0.5), 0.36).add(0.030, b.metal(620, 2100, 0.12, 9), 0.10)
        b.add(b.vary(0.060, 0.08), b.clack((820 if last else 1080) * p, 0.024 if last else 0.016, 0.7), 0.60 if last else 0.42)
    else:
        b.add(b.vary(0.028, 0.08), b.clack(840, 0.024, 0.9), 0.46)
        b.add(b.vary(0.072, 0.08), b.clack(690 if last else 990, 0.028 if last else 0.018, 0.8), 0.66 if last else 0.46)
    b.hall(*s["tail"])
    return b.drive(1.4).y


def dry_fire(gun, seed):
    """Both have two stages: a little slack, then a clean hammer."""
    b, p = Bench(0.35, seed), PITCH[gun]
    b.add(0, b.clack(1800 * p, 0.005, 0.15), 0.16).add(0.026, b.clack(1700 * p, 0.013, 0.45), 1.0)
    return b.add(0.029, b.metal(1500 * p, 6000, 0.030), 0.22).y


def trigger(gun, seed):
    b, p = Bench(0.2, seed), PITCH[gun]
    return b.add(0, b.clack(2350 * p, 0.005, 0.15), 1.0).add(0.011, b.clack(2900 * p, 0.004, 0.05), 0.3).y


ALIKE = {"fire": (fire, MANY), "fire_last": (lambda gun, seed: fire(gun, seed, True), ONCE), "dry_fire": (dry_fire, ONCE),
         "trigger": (trigger, ONCE), "magazine_in": (long_rifles.magazine_in, ONCE)}
# One has its handle at the back, like an AR-15, and the other a knob on its side, like the HYNA.
SOUNDS = {"jukebox": rifles.OWN | ALIKE, "xrc": dna.OWN | ALIKE}
