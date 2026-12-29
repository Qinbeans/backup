"""How the pieces move. The rules stretch every clip to their own times."""
import shared                                                                        # finds what is next
from clips import NO, back, clip, ease, track

OUT, IN, CLOSED = ("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.53)
BACK = -26                                                           # how far the bolt goes: a round is 56 mm long
FIRED = track("trigger", keys=ease((0, NO), (0.02, [-14, 0, 0]), (0.05, [-14, 0, 0]), (0.066, NO)))
SHOT = clip(0.066, [track("bolt", [[0, NO], [0.017, back(BACK)], [0.036, back(BACK)], [0.066, NO]]), FIRED])


def magazine(ahead):
    """Its front edge hangs on a hook: it is rocked out ahead and down, and the same way in again."""
    return track(
        "magazine",
        ease((0.08, NO), (0.3, [0, 1, -5]), (0.7, [0, ahead, -225]), (1.3, [0, ahead * 0.3, -58]), (1.66, [0, 1, -5]), (1.83, NO)),
        ease((0.08, NO), (0.3, [20, 0, 0]), (0.7, [28, 0, 0]), (1.3, [28, 0, 0]), (1.66, [20, 0, 0]), (1.83, NO)))


def clips(ahead, selector, **more):
    out = magazine(ahead)
    return {
        "fire": SHOT,
        # Nothing holds the bolt after the last one. It shuts on an empty chamber, like that of an AK.
        "fire_last": SHOT,
        "check_magazine": clip(1.5, [track(
            "magazine", ease((0.08, NO), (0.45, [0, 6, -34]), (1.05, [0, 6, -34]), (1.32, [0, 1, -4]), (1.45, NO)),
            ease((0.08, NO), (0.45, [22, 0, 0]), (1.05, [22, 0, 0]), (1.32, [14, 0, 0]), (1.45, NO)))]),
        "reload": clip(1.9, [out], OUT, IN),
        "reload_empty": clip(2.7, [
            out, track("bolt", ease((0, NO), (2.08, NO), (2.36, back(BACK)), (2.44, back(BACK)), (2.53, NO)))], OUT, IN, CLOSED),
        "selector": selector,
    } | more


# The lever goes down for both ways to fire, and the button across the guard tells them apart.
LEVER = track("safety", keys=[[0, NO], [1, [-24, 0, 0]], [2, [-24, 0, 0]]])
FOLD = clip(1, [track("stock", keys=[[0, NO], [1, [0, 0, -180]]])])
SHAFT = clips(8, clip(2, [LEVER, track("selector", [[0, [-1.5, 0, 0]], [1, [-1.5, 0, 0]], [2, [1.5, 0, 0]]])]), fold=FOLD)
THREADCUTTER = clips(8, clip(2, [LEVER, track("selector", [[0, [1.5, 0, 0]], [1, [1.5, 0, 0]], [2, [-1.5, 0, 0]]])]))
# One lever for all of it: up is safe, then automatic, and down is one at a time.
THUNDERSTORM = clips(6, clip(2, [track("selector", keys=[[n, [-12 * n, 0, 0]] for n in range(3)])]))
