"""What the K47, K74, K74U and K9 sound like. Loose parts of heavy steel: everything that moves rattles. The K47 is a deep bark,
the K74 a sharp crack, the K74U spits all of its flame out, and of the K9, which is slower than sound, one hears mostly the bolt."""
import dna
import rifles
from guns import FEW, MANY, ONCE
from synth import Bench

SHOT = {
    "k47": dict(crack=1.25, mid=(360, 2000), decay=0.060, low=(146, 46), body=0.115, top=9000, tail=(0.80, 0.27)),
    "k74": dict(crack=1.45, mid=(520, 2700), decay=0.046, low=(170, 56), body=0.085, top=11000, tail=(0.72, 0.25)),
    "k74u": dict(crack=1.30, mid=(450, 2900), decay=0.060, low=(158, 50), body=0.105, top=12000, tail=(0.78, 0.30)),
    "k9": dict(crack=0.0, mid=(300, 1500), decay=0.050, low=(130, 46), body=0.105, top=6000, tail=(0.55, 0.20)),
}
PITCH = {"k47": 0.86, "k74": 0.94, "k74u": 0.98, "k9": 0.90}
LOOSE = {"k47": 0.42, "k74": 0.34, "k74u": 0.42, "k9": 0.26}
for module in (rifles, dna):
    module.PITCH.update(PITCH)
    module.LOOSE.update(LOOSE)


def fire(gun, seed):
    s = SHOT[gun]
    b = Bench(1.9, seed)
    d = b.vary(s["decay"])
    if s["crack"]:
        b.add(0, b.burst(2700, 16000, 0.0036, 0.00005), 1.5 * s["crack"])        # the bullet is faster than the sound of it
    b.add(0.0014, b.burst(*s["mid"], d * 1.6, 0.0002), 2.5)                     # the blast
    b.add(0.001, b.burst(700, s["top"], d * 0.7, 0.0002), 0.95)
    b.add(0.005, b.burst(120, 560, d * 3.2, 0.002), 0.95)
    b.add(0, b.thump(*s["low"], b.vary(s["body"])), 0.78)
    b.drive(2.9)
    bolt = 0.62 if gun == "k9" else 0.46
    b.add(b.vary(0.024, 0.08), b.clack(860, 0.022, 0.8), bolt)                  # the long piston arrives at the back
    b.add(b.vary(0.026, 0.08), b.metal(1700, 6200, 0.030), bolt * LOOSE[gun])
    b.add(b.vary(0.070, 0.08), b.clack(1040, 0.018, 0.8), bolt)
    b.hall(*s["tail"])
    return b.drive(1.4).y


def pull(gun, seed):
    """The handle, all the way back."""
    b, p = Bench(0.45, seed), PITCH[gun]
    b.add(0, b.clack(1700 * p, 0.009, 0.3), 0.45).add(0.010, b.scrape(0.130, 1500, 7200, 70, 0.25), 0.44)
    return b.add(0.146, b.clack(820 * p, 0.024, 0.9), 1.0).add(0.149, b.metal(1300, 6000, 0.045), 0.36).y


def let_go(gun, seed):
    b, p = Bench(0.45, seed), PITCH[gun]
    b.add(0, b.scrape(0.045, 1700, 7600, 60, 0.2), 0.34).add(0.030, b.metal(2200, 8000, 0.014), 0.24)
    return b.add(0.056, b.clack(880 * p, 0.026, 1.0), 1.0).add(0.060, b.metal(1200, 5600, 0.055), 0.40).y


def rocked_out(gun, seed):
    """The catch in front of the trigger, and the rear end coming down."""
    b, p = Bench(0.45, seed), PITCH[gun]
    b.add(0, b.clack(2100 * p, 0.010, 0.2), 0.75).add(0.030, b.clack(980 * p, 0.018, 0.7, 0.6), 0.70)
    return b.add(0.045, b.scrape(0.110, 1000, 5600, 70, 0.3), 0.42).y


def rocked_in(gun, seed):
    """Its front hooks in, and then its rear end is pulled up until the catch snaps."""
    b, p = Bench(0.55, seed), PITCH[gun]
    b.add(0, b.clack(1150 * p, 0.014, 0.6, 0.6), 0.60).add(0.020, b.scrape(0.110, 1000, 5800, 75, 0.3), 0.36)
    b.add(0.150, b.clack(760 * p, 0.024, 1.0, 0.6), 1.0).add(0.156, b.clack(2300 * p, 0.012, 0.1), 0.72)
    return b.add(0.154, b.metal(1300, 5600, 0.040), 0.24).y


def lever(gun, seed):
    """The loudest there is: a long strip of sheet metal that scrapes, and drops into its dent."""
    b, p = Bench(0.30, seed), PITCH[gun]
    b.add(0, b.scrape(0.050, 1900, 8200, 90, 0.3), 0.50).add(0.052, b.clack(1500 * p, 0.018, 0.6), 1.0)
    return b.add(0.054, b.metal(1800, 6800, 0.030), 0.40).y


# The bolt closes after the last round as after any other, so there is no `fire_last`.
OWN = {name: made for name, made in dna.OWN.items() if name != "fire_last"} | {
    "fire": (fire, MANY), "slide_back": (pull, ONCE), "slide_forward": (let_go, ONCE), "magazine_out": (rocked_out, ONCE),
    "magazine_in": (rocked_in, ONCE), "selector": (lever, ONCE)}
SOUNDS = {gun: OWN for gun in SHOT}
