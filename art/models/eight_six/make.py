"""The Jukebox and the XRC, and every part that is made for them. Run from this folder: make.py ../../../packs/core

Each has a magazine of its own, and takes that of the Mk7. The scripts of the long rifles and the AR-15s have to be beside this folder."""
import sys
from pathlib import Path

import common                                                                        # finds the Mk7
import barrels
import jukebox
import muzzles
import xrc
from common import BOLT, BORE, GREY, BRIGHT, GRIP, MAGAZINE, NICKEL, NICKEL_DARK, ROUND, START, STEEL, TRIGGER, write_part, write_rig
from moves import CLIPS

MAGAZINES = {"jukebox": jukebox.jukebox_magazine, "xrc": xrc.xrc_magazine}


def pieces(gun, own):
    """What is cut from either gun's own model."""
    barrel, end = barrels.OWN[gun.__name__]()
    return {
        "body": (gun.body(), GRIP, gun.POINTS),
        "barrel": (barrel, START, dict(muzzle=(0, end, BORE))),
        "charging_handle": (gun.charging_handle(), gun.HANDLE, dict(pull=(0, -8, 91)) if gun is jukebox else {}),
        "selector": (common.selector(gun.SELECTOR[1], gun.SELECTOR[2], 5), gun.SELECTOR, {}),
        "magazine": (MAGAZINES[gun.__name__](), MAGAZINE, dict(round=ROUND)),
        "round": (common.cartridge(), ROUND, {}),
    } | own


def main(pack):
    weapons, items = Path(pack) / "weapons", Path(pack) / "items"
    for gun, title, own in (
            (jukebox, "Jukebox", {
                "stock": (jukebox.jukebox_stock(), jukebox.STOCK, {}), "grip": (jukebox.reptile_grip(), GRIP, {}),
                "trigger": (jukebox.trigger(), TRIGGER, {}), "bolt": (common.bolt(NICKEL_DARK, NICKEL, STEEL), BOLT, {})}),
            (xrc, "XRC", {
                "stock": (xrc.xrc_stock(), xrc.HINGE, {}), "trigger": (xrc.xrc_trigger(), TRIGGER, {}),
                "bolt": (common.bolt(GREY, BRIGHT, STEEL), BOLT, {})})):
        made = pieces(gun, own)
        on = {piece: "body" for piece in made if piece != "body"} | {"round": "magazine"}
        write_rig(weapons / gun.__name__, gun.__name__, title, made, on, CLIPS[gun.__name__])
    for magazine in MAGAZINES.values():
        name = magazine.__name__
        write_part(Path(pack) / "magazines" / name, name, magazine(), dict(magazine=MAGAZINE))
    for make in muzzles.MUZZLES:
        write_part(items / make.__name__, make.__name__, *muzzles.made(make))
    for make in barrels.OTHERS:
        solid, end = make()
        write_part(items / make.__name__, make.__name__, solid, dict(barrel=START, muzzle=(0, end, BORE)))
    write_part(items / "straight_answer", "straight_answer", xrc.straight_answer(), dict(trigger=TRIGGER))


if __name__ == "__main__":
    main(sys.argv[1])
