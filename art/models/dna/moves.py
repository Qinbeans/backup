"""How the pieces move. The rules stretch every clip to their own times."""
import shared                                                                        # finds what is next
from clips import NO, back, clip, ease, track

BACK, PULLED = -32, -34                                                              # how far the bolt goes, and the handle
OUT, IN, CLOSED = ("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.6)


def magazine(ahead, turns):
    """Straight down out of the well, and then `ahead`: away from the grip, which is behind it or in front of it."""
    return track(
        "magazine",
        ease((0.08, NO), (0.3, [0, 0, -30]), (0.7, [0, ahead, -225]), (1.3, [0, ahead * 0.2, -60]), (1.66, [0, 0, -8]), (1.78, [0, 0, -8]), (1.83, NO)),
        ease((0.08, NO), (0.3, NO), (0.7, [turns, 0, 0]), (1.3, [turns * 0.7, 0, 0]), (1.6, NO)))


def clips(ahead, turns):
    """The handle only moves with the bolt when a hand pulls it, not with shots."""
    trigger = track("trigger", keys=ease((0, NO), (0.02, [-14, 0, 0]), (0.05, [-14, 0, 0]), (0.066, NO)))
    taken = magazine(ahead, turns)
    return {
        "fire": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)], [0.036, back(BACK)], [0.066, NO]]), trigger]),
        "fire_last": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)]]), trigger]),
        "check_magazine": clip(1.5, [track("magazine", ease((0.08, NO), (0.45, [0, 0, -34]), (1.05, [0, 0, -34]), (1.32, [0, 0, -4]), (1.45, NO)))]),
        "reload": clip(1.9, [taken], OUT, IN),
        "reload_empty": clip(2.8, [
            taken, track("charging_handle", ease((2.0, NO), (2.38, back(PULLED)), (2.5, back(PULLED)), (2.6, NO))),
            track("bolt", ease((0, back(BACK)), (2.34, back(BACK)), (2.38, back(BACK - 2)), (2.5, back(BACK - 2)), (2.6, NO))),
        ], OUT, IN, CLOSED),
        # Ahead is safe and up is single, at 0 and 1 second.
        "selector": clip(1, [track("selector", keys=[[0, NO], [1, [90, 0, 0]]])]),
    }


CLIPS = {"hyna": clips(10, 16), "canis": clips(-14, -14)}
