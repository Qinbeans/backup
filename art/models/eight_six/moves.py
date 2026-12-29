"""How the pieces move. The rules stretch every clip to their own times."""
import common                                                                        # finds what is next
from clips import NO, back, clip, ease, selector, track
from jukebox import SLIDES

OUT, IN, CLOSED = ("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.53)
BACK, PULLED = -36, -38                                                              # how far the bolt goes, and the handle

MAGAZINE = track(
    "magazine",
    ease((0.08, NO), (0.3, [0, 0, -32]), (0.7, [0, 10, -225]), (1.3, [0, 2, -62]), (1.66, [0, 0, -9]), (1.78, [0, 0, -9]), (1.83, NO)),
    ease((0.08, NO), (0.3, NO), (0.7, [14, 0, 0]), (1.3, [10, 0, 0]), (1.6, NO)))
TRIGGER = track("trigger", keys=ease((0, NO), (0.02, [-14, 0, 0]), (0.05, [-14, 0, 0]), (0.066, NO)))
BOTH = {
    "fire": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)], [0.036, back(BACK)], [0.066, NO]]), TRIGGER]),
    "fire_last": clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)]]), TRIGGER]),
    "check_magazine": clip(1.5, [track("magazine", ease((0.08, NO), (0.45, [0, 0, -36]), (1.05, [0, 0, -36]), (1.32, [0, 0, -4]), (1.45, NO)))]),
    "reload": clip(1.9, [MAGAZINE], OUT, IN),
    # The bolt stays back by itself. The handle is pulled to let it go.
    "reload_empty": clip(2.7, [
        MAGAZINE, track("charging_handle", ease((2.0, NO), (2.36, back(PULLED)), (2.46, back(PULLED)), (2.53, NO))),
        track("bolt", ease((0, back(BACK)), (2.3, back(BACK)), (2.36, back(BACK - 1)), (2.46, back(BACK - 1)), (2.53, NO))),
    ], OUT, IN, CLOSED),
    "selector": selector(2),
}
CLIPS = {
    # Its stock slides in along the sides. That of the XRC turns to the left on its hinge.
    "jukebox": BOTH | {"fold": clip(1, [track("stock", [[0, NO], [1, back(SLIDES)]])])},
    "xrc": BOTH | {"fold": clip(1, [track("stock", keys=[[0, NO], [1, [0, 0, -180]]])])},
}
