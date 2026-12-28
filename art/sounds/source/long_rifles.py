"""What the Mk7 and the HUNTX sound like. Twice the powder of an AR-15, so the blast sits lower and lasts longer. The Mk7 is
a heavy relative of those. On the HUNTX nothing moves by itself: after the shot there is only the hill, and then the bolt."""
import dna
import rifles
from guns import FEW, MANY, ONCE
from synth import Bench

SHOT = {
    "mk7": dict(crack=1.55, mid=(330, 1900), decay=0.066, low=(138, 42), body=0.125, top=9500, tail=(0.86, 0.30)),
    "huntx": dict(crack=1.75, mid=(270, 1700), decay=0.082, low=(120, 36), body=0.160, top=9000, tail=(1.10, 0.36)),
}
PITCH = {"mk7": 0.84, "huntx": 0.78}
LOOSE = {"mk7": 0.05, "huntx": 0.0}
rifles.PITCH.update(PITCH)
rifles.LOOSE.update(LOOSE)
dna.PITCH.update(PITCH)
dna.LOOSE.update(LOOSE)


def fire(gun, seed, last=False):
    s = SHOT[gun]
    b = Bench(2.6 if gun == "huntx" else 2.1, seed)
    d = b.vary(s["decay"])
    b.add(0, b.burst(2600, 16000, 0.0040, 0.00005), 1.5 * s["crack"])          # the bullet is faster than the sound of it
    b.add(0.0014, b.burst(s["mid"][0], s["mid"][1], d * 1.7, 0.0002), 2.6)     # the blast
    b.add(0.001, b.burst(700, s["top"], d * 0.7, 0.0002), 1.0)
    b.add(0.006, b.burst(110, 520, d * 3.6, 0.002), 1.05)
    b.add(0, b.thump(*s["low"], b.vary(s["body"])), 0.80)
    b.drive(3.0)
    if gun == "mk7":
        b.add(b.vary(0.028, 0.08), b.clack(820, 0.022, 0.8), 0.42)              # piston and bolt arrive at the back
        b.add(b.vary(0.074, 0.08), b.clack(700 if last else 980, 0.028 if last else 0.018, 0.8), 0.62 if last else 0.44)
    b.hall(*s["tail"])
    return b.drive(1.4).y


def fire_far(gun, seed):
    """From beyond a hill: no crack and nothing bright, but a dull knock that rolls away over the ground."""
    s = SHOT[gun]
    b = Bench(3.6, seed)
    b.add(0, b.burst(120, 640, 0.070, 0.006), 1.6).add(0.002, b.thump(s["low"][0] * 0.8, s["low"][1], 0.20), 0.8)
    b.add(0.012, b.burst(300, 1300, 0.045, 0.008), 0.35)
    for k in range(7):                                                          # each slope gives it back, later and duller
        at = 0.16 + k * 0.21 * b.vary(1, 0.25)
        b.add(at, b.burst(90, max(260, 620 - k * 55), 0.16 + k * 0.035, 0.05), 0.42 * 0.72**k)
    b.hall(1.6, 0.42)
    return b.y


def slide_back(gun, seed):
    if gun == "mk7":
        return dna.slide_back(gun, seed)
    b = Bench(0.6, seed)                                                        # turned up, and drawn back through its sleeve
    b.add(0, b.clack(1500, 0.012, 0.4), 0.60).add(0.004, b.metal(1700, 6500, 0.030), 0.18).add(0.060, b.scrape(0.150, 1700, 8200, 60, 0.2), 0.42)
    return b.add(0.214, b.clack(900, 0.026, 0.9), 1.0).add(0.217, b.metal(1200, 6000, 0.055), 0.32).y


def slide_forward(gun, seed):
    if gun == "mk7":
        return dna.slide_forward(gun, seed)
    b = Bench(0.7, seed)                                                        # forward, a round goes in on the way, and turned down
    b.add(0, b.scrape(0.150, 1600, 7600, 55, 0.2), 0.40).add(0.070, b.metal(2100, 8000, 0.016), 0.26)
    b.add(0.160, b.clack(1000, 0.020, 0.8), 0.72).add(0.262, b.clack(760, 0.030, 1.1), 1.0)
    return b.add(0.265, b.metal(1000, 5400, 0.060), 0.34).y


def dry_fire(gun, seed):
    if gun == "mk7":
        return dna.dry_fire(gun, seed)
    b = Bench(0.35, seed)                                                       # a stiff spring and a pin, no hammer
    return b.add(0, b.clack(2300, 0.005, 0.1), 0.25).add(0.012, b.clack(1900, 0.014, 0.5), 1.0).add(0.014, b.metal(1800, 7200, 0.045), 0.30).y


def magazine_in(gun, seed):
    b, p = Bench(0.55, seed), PITCH[gun]
    b.add(0, b.clack(940 * p, 0.011, 0.4, 0.55), 0.42).add(0.022, b.scrape(0.120, 1100, 6200, 80, 0.3), 0.44)
    b.add(0.142, b.clack(720 * p, 0.024, 1.1, 0.62), 1.0).add(0.148, b.clack(2200 * p, 0.010, 0.1), 0.60)
    return b.add(0.146, b.metal(900 if gun == "huntx" else 1400, 5400, 0.045), 0.34 if gun == "huntx" else 0.16).y


OWN = dna.OWN | {
    "fire": (fire, MANY), "fire_far": (fire_far, FEW), "dry_fire": (dry_fire, ONCE), "slide_back": (slide_back, ONCE),
    "slide_forward": (slide_forward, ONCE), "magazine_in": (magazine_in, ONCE)}
SOUNDS = {
    "mk7": OWN | {"fire_last": (lambda gun, seed: fire(gun, seed, True), ONCE)},
    # Its last shot is like every other.
    "huntx": {name: made for name, made in OWN.items() if name != "fire_last"}}
