"""The Mk7 and the HUNTX, their magazines, and every part that is made for them. Run from this folder: make.py ../../../packs/core
Then run ../folding/fold.py ../../../packs/core/weapons, which hangs their stocks on hinges.

The scripts of the AR-15s have to be beside this folder."""
import sys
from pathlib import Path

import barrels
import huntx
import mk7
import muzzles
from moves import CLIPS
from shared import BORE, GRIP, TRIGGER, write_part, write_rig


def own(gun, trigger):
    """What is cut from either gun's own model."""
    barrel, end = barrels.OWN[gun.__name__]()
    stock = getattr(gun, f"{gun.__name__}_stock")()
    return {
        "body": (gun.body(), GRIP, gun.POINTS),
        "barrel": (barrel, barrels.START, dict(muzzle=(0, end, BORE))),
        "stock": (stock, gun.STOCK, {}),
        "trigger": (trigger(), TRIGGER, {}),
        "selector": (gun.selector(), gun.SELECTOR, {}),
        "magazine": (gun.magazine(), gun.MAGAZINE, dict(round=gun.ROUND)),
        "round": (gun.cartridge(), gun.ROUND, {}),
    }


def pieces(gun):
    if gun == "mk7":
        guard, places = mk7.mk7_handguard()
        return own(mk7, mk7.mk7_trigger) | {
            "handguard": (guard, mk7.HANDGUARD, places), "grip": (mk7.mk7_grip(), GRIP, {}), "bolt": (mk7.bolt(), mk7.BOLT, {}),
            "charging_handle": (mk7.mk7_handle(), mk7.HANDLE, mk7.PULL)}
    return own(huntx, huntx.huntx_trigger) | {"bolt": (huntx.huntx_bolt(), huntx.BOLT, dict(bolt_knob=huntx.KNOB))}


def main(pack):
    weapons, items = Path(pack) / "weapons", Path(pack) / "items"
    for gun, title in (("mk7", "Mk7"), ("huntx", "HUNTX")):
        made = pieces(gun)
        on = {piece: "body" for piece in made if piece != "body"} | {"round": "magazine"}
        write_rig(weapons / gun, gun, title, made, on, CLIPS[gun])
    for make in muzzles.MUZZLES:
        write_part(items / make.__name__, make.__name__, *muzzles.made(make))
    for make in barrels.OTHERS:
        solid, end = make()
        write_part(items / make.__name__, make.__name__, solid, dict(barrel=barrels.START, muzzle=(0, end, BORE)))
    guard, places = mk7.mk7_long_handguard()
    write_part(items / "mk7_long_handguard", "mk7_long_handguard", guard, dict(handguard=mk7.HANDGUARD) | places)
    for make, points in (
            (mk7.dtt_mk7, dict(trigger=TRIGGER)), (mk7.mk7_backward_handle, dict(charging_handle=mk7.HANDLE) | mk7.PULL),
            (huntx.tuba_stage_trigger, dict(trigger=TRIGGER)), (huntx.huntx_fixed_stock, dict(stock=huntx.STOCK)),
            (huntx.greased_bolt, dict(bolt=huntx.BOLT, bolt_knob=huntx.KNOB))):
        write_part(items / make.__name__, make.__name__, make(), points)


if __name__ == "__main__":
    main(sys.argv[1])
