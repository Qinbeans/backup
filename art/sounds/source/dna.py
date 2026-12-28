"""What the HYNA and the Canis sound like. Relatives of the AR-15s, with the same magazine, but a heavy piston knocks about
in them instead of a spring that sings. In the Canis all of that happens next to an ear."""
import rifles
from guns import MANY, ONCE
from synth import Bench

SHOT = {
    "hyna": dict(crack=1.30, mid=(400, 1950), decay=0.058, low=(150, 48), body=0.098, top=9000, tail=(0.64, 0.25), knock=(760, 0.62)),
    "canis": dict(crack=1.20, mid=(470, 2250), decay=0.054, low=(160, 52), body=0.088, top=8500, tail=(0.60, 0.24), knock=(640, 0.95)),
}
PITCH = {"hyna": 0.90, "canis": 0.80}
LOOSE = {"hyna": 0.14, "canis": 0.06}                                          # the HYNA has a stock that is never still
rifles.PITCH.update(PITCH)
rifles.LOOSE.update(LOOSE)


def fire(gun, seed, last=False):
    s = SHOT[gun]
    pitch, near = s["knock"]
    b = Bench(1.8, seed)
    d = b.vary(s["decay"])
    b.add(0, b.burst(2700, 15000, 0.0036, 0.00005), 1.5 * s["crack"])          # the bullet is faster than the sound of it
    b.add(0.0012, b.burst(s["mid"][0], s["mid"][1], d * 1.7, 0.0002), 2.5)     # the blast
    b.add(0.001, b.burst(800, s["top"], d * 0.7, 0.0002), 1.0)
    b.add(0.005, b.burst(140, 620, d * 3.2, 0.002), 0.85)
    b.add(0, b.thump(*s["low"], b.vary(s["body"])), 0.62)
    b.drive(2.7)
    b.add(b.vary(0.026, 0.08), b.clack(pitch, 0.026, 0.9), 0.55 * near)         # piston and bolt arrive at the back, all at once
    b.add(0.027, b.metal(pitch, 4200, 0.045, 18), 0.22 * near)
    b.add(b.vary(0.066, 0.08), b.clack(pitch * (0.82 if last else 1.3), 0.030 if last else 0.020, 0.9), (0.75 if last else 0.55) * near)
    b.hall(*s["tail"])
    return b.drive(1.4).y


def dry_fire(gun, seed):
    """The Canis has a long bar between finger and hammer, and one hears it bend, slide and let go."""
    b, p = Bench(0.4, seed), PITCH[gun]
    if gun == "canis":
        b.add(0, b.scrape(0.070, 1200, 5200, 70, 0.6), 0.22).add(0.040, b.clack(1200 * p, 0.007, 0.2), 0.25)
        return b.add(0.078, b.clack(1250 * p, 0.018, 0.6), 1.0).add(0.082, b.metal(1000, 4600, 0.034), 0.24).y
    b.add(0, b.clack(1650 * p, 0.007, 0.2), 0.30).add(0.024, b.clack(1650 * p, 0.013, 0.45), 1.0)
    return b.add(0.027, b.metal(1400 * p, 5800, 0.028), 0.22).add(0.034, b.rattle(0.055, 1800, 7600, 7), LOOSE[gun]).y


def trigger(gun, seed):
    b, p = Bench(0.22, seed), PITCH[gun]
    if gun == "canis":
        b.add(0, b.scrape(0.030, 1500, 6000, 80, 0.5), 0.35)
    return b.add(0.018 if gun == "canis" else 0, b.clack(2200 * p, 0.006, 0.18), 1.0).add(0.030, b.clack(2700 * p, 0.004, 0.05), 0.3).y


def slide_back(gun, seed):
    """The knob on the side, with all the weight behind it."""
    b, p = Bench(0.5, seed), PITCH[gun]
    b.add(0, b.clack(1700 * p, 0.009, 0.25), 0.5).add(0.012, b.scrape(0.135, 1300, 7600, 95, 0.25), 0.52)
    return b.add(0.146, b.clack(780 * p, 0.032, 0.95), 1.0).add(0.150, b.metal(900 * p, 5000, 0.045), 0.3).add(0.156, b.rattle(0.070, 1700, 7200, 7), LOOSE[gun]).y


def slide_forward(gun, seed):
    b, p = Bench(0.5, seed), PITCH[gun]
    b.add(0, b.clack(1900 * p, 0.007, 0.2), 0.3).add(0.005, b.scrape(0.050, 1700, 9200, 150, 0.2), 0.42).add(0.034, b.metal(2200, 8000, 0.010), 0.2)
    b.add(0.054, b.clack(740 * p, 0.038, 1.1), 1.0).add(0.066, b.clack(1250 * p, 0.014, 0.4), 0.5)
    return b.add(0.058, b.metal(820 * p, 5200, 0.056), 0.36).add(0.070, b.rattle(0.060, 1700, 7200, 7), LOOSE[gun]).y


def magazine_in(gun, seed):
    """Into the Canis it goes by feel: it knocks against the rim twice before it finds the way."""
    b, p, late = Bench(0.6, seed), PITCH[gun], 0.0
    b.add(0, b.clack(1000 * p, 0.010, 0.35, 0.55), 0.42)
    if gun == "canis":
        late = 0.085
        b.add(0.050, b.clack(1180 * p, 0.009, 0.3, 0.55), 0.34)
    b.add(0.020 + late, b.scrape(0.105, 1300, 6800, 90, 0.3), 0.42).add(0.122 + late, b.clack(820 * p, 0.020, 1.0, 0.62), 1.0)
    return b.add(0.128 + late, b.clack(2400 * p, 0.009, 0.1), 0.62).add(0.130 + late, b.metal(1500, 6000, 0.030), 0.24).y


OWN = rifles.OWN | {
    "fire": (fire, MANY), "fire_last": (lambda gun, seed: fire(gun, seed, True), ONCE), "dry_fire": (dry_fire, ONCE), "trigger": (trigger, ONCE),
    "slide_back": (slide_back, ONCE), "slide_forward": (slide_forward, ONCE), "magazine_in": (magazine_in, ONCE)}
SOUNDS = {gun: OWN for gun in SHOT}
