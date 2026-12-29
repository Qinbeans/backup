"""How the pieces move. The magazine is rocked: its rear end comes down first, around the catch at its front. Nothing holds
the bolt back after the last round, so that shot looks like every other, and the handle is pulled after each reload of an empty gun."""
from clips import NO, back, clip, ease, track

BACK = -34                                                                           # how far the bolt goes
OUT, IN, CLOSED = ("magazine_out", 0.78), ("magazine_in", 1.83), ("slide_forward", 2.60)

SHOT = [
    track("bolt", [[0, NO], [0.017, back(BACK)], [0.036, back(BACK)], [0.066, NO]]),
    track("trigger", keys=ease((0, NO), (0.02, [-16, 0, 0]), (0.05, [-16, 0, 0]), (0.066, NO)))]
MAGAZINE = track(
    "magazine",
    ease((0.08, NO), (0.3, [0, 2, -4]), (0.7, [0, 24, -250]), (1.3, [0, 14, -54]), (1.60, [0, 3, -5]), (1.83, NO)),
    ease((0.08, NO), (0.3, [26, 0, 0]), (0.7, [38, 0, 0]), (1.3, [36, 0, 0]), (1.60, [28, 0, 0]), (1.83, NO)))
CLIPS = {
    "fire": clip(0.066, SHOT),
    "fire_last": clip(0.066, SHOT),
    "check_magazine": clip(1.5, [track(
        "magazine", ease((0.08, NO), (0.45, [0, 12, -36]), (1.05, [0, 12, -36]), (1.30, [0, 3, -5]), (1.45, NO)),
        ease((0.08, NO), (0.30, [24, 0, 0]), (0.45, [28, 0, 0]), (1.05, [28, 0, 0]), (1.30, [24, 0, 0]), (1.45, NO)))]),
    "reload": clip(1.9, [MAGAZINE], OUT, IN),
    "reload_empty": clip(2.8, [MAGAZINE, track("bolt", ease((2.02, NO), (2.42, back(BACK)), (2.50, back(BACK)), (2.60, NO)))], OUT, IN, CLOSED),
    # Up, where it shuts the slot of the handle, then the middle, and down.
    "selector": clip(2, [track("selector", keys=[[0, [9, 0, 0]], [1, NO], [2, [-9, 0, 0]]])]),
}


def folding(away, turn):
    """A hinge so far beside the middle, and the clip that turns the stock around it."""
    return away, clip(1, [track("stock", keys=[[0, NO], [1, [0, 0, turn]]])])


# The K47 and K74 come with stocks that do not fold, and take one that goes to the right.
FOLDS = {"k47": folding(8, 180), "k74": folding(8, 180), "k74u": folding(-8, -180), "k9": folding(-8, -180)}
