"""How the pieces move. The rules stretch every clip to their own times."""
import shared                                                                        # finds what is next
from clips import NO, back, clip, ease, selector, track

OUT, IN, CLOSED = ("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.53)
BACK, PULLED = -36, -38                                                              # how far the Mk7's bolt goes, and its handle
OPENS, DRAWN = -60, -34                                                              # how far the Beret's is turned, and drawn back


def magazine(ahead):
    """Straight down out of the well, and then ahead, away from the grip."""
    return track(
        "magazine",
        ease((0.08, NO), (0.3, [0, 0, -32]), (0.7, [0, ahead, -225]), (1.3, [0, ahead * 0.2, -62]), (1.66, [0, 0, -9]), (1.78, [0, 0, -9]), (1.83, NO)),
        ease((0.08, NO), (0.3, NO), (0.7, [14, 0, 0]), (1.3, [10, 0, 0]), (1.6, NO)))


CHECK = clip(1.5, [track("magazine", ease((0.08, NO), (0.45, [0, 0, -36]), (1.05, [0, 0, -36]), (1.32, [0, 0, -4]), (1.45, NO)))])
TRIGGER = track("trigger", keys=ease((0, NO), (0.02, [-14, 0, 0]), (0.05, [-14, 0, 0]), (0.066, NO)))

MK7 = {
    "fire": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)], [0.036, back(BACK)], [0.066, NO]]), TRIGGER]),
    "fire_last": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)]]), TRIGGER]),
    "check_magazine": CHECK,
    "reload": clip(1.9, [magazine(10)], OUT, IN),
    # The bolt stays back by itself. The handle is pulled to let it go.
    "reload_empty": clip(2.7, [
        magazine(10), track("charging_handle", ease((2.0, NO), (2.36, back(PULLED)), (2.46, back(PULLED)), (2.53, NO))),
        track("bolt", ease((0, back(BACK)), (2.3, back(BACK)), (2.36, back(BACK - 1)), (2.46, back(BACK - 1)), (2.53, NO))),
    ], OUT, IN, CLOSED),
    "selector": selector(3),
}
# The hand needs a moment to get to the knob. Then up, back, forward and down, and only the ends are slow.
UP, SHUT = [0, OPENS, 0], back(DRAWN)
BERET = {
    # Nothing moves but the trigger: the case stays where it is until somebody works the bolt.
    "fire": clip(0.066, [TRIGGER]),
    "fire_last": clip(0.066, [TRIGGER]),
    "check_magazine": CHECK,
    "reload": clip(1.9, [magazine(12)], OUT, IN),
    "work_bolt": clip(1, [track(
        "bolt",
        ease((0, NO), (0.30, NO), (0.45, SHUT), (0.50, SHUT), (0.66, NO), (1, NO)),
        ease((0, NO), (0.20, NO), (0.32, UP), (0.64, UP), (0.76, NO), (1, NO)))], ("back", 0.45)),
    "selector": clip(1, [track("selector", keys=[[0, NO], [1, [-90, 0, 0]]])]),
}
CLIPS = {"mk7": MK7, "beret": BERET}
