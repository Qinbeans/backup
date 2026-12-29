"""The quiet guns in 9x39, their magazines, and every part that is made for them. Run from this folder: make.py ../../../packs/core

The scripts of the AR-15s have to be beside this folder."""
import sys
from pathlib import Path

import family
import moves
import thunderstorm
from shared import BORE, cartridge, trigger, write_part, write_rig


def common(gun, magazine):
    return {
        "trigger": (trigger(*gun.TRIGGER[1:]), gun.TRIGGER, {}), "bolt": (gun.bolt(), gun.BOLT, {}),
        "magazine": (magazine, gun.MAGAZINE, dict(round=gun.ROUND)), "round": (cartridge(*gun.ROUND[1:]), gun.ROUND, {})}


def of_the_family(is_wood):
    guard, points = family.quiet_handguard()
    stock = family.birch_stock() if is_wood else family.shaft_stock()
    return {
        "body": (family.body(is_wood), family.GRIP, family.POINTS),
        "silencer": (family.silencer(), family.GUARD, dict(muzzle=(0, family.MUZZLE, BORE))),
        "handguard": (guard, family.GUARD, points), "stock": (stock, family.POINTS["stock"] if is_wood else family.HINGE, {}),
        "safety": (family.lever(), family.LEVER, {}), "selector": (family.switch(), family.SWITCH, {}),
    } | common(family, family.magazine(10 if is_wood else 20))


def of_the_thunderstorm():
    front, points = thunderstorm.sleeve_grip()
    points = {"muzzle" if name == "exit" else name: at for name, at in points.items()}
    return {
        "body": (thunderstorm.body(), thunderstorm.GRIP, thunderstorm.POINTS), "handguard": (front, thunderstorm.GUARD, points),
        "selector": (thunderstorm.lever(), thunderstorm.LEVER, {}),
    } | common(thunderstorm, thunderstorm.magazine())


def main(pack):
    weapons, items = Path(pack) / "weapons", Path(pack) / "items"
    for gun, title, made in (
            ("shaft", "Shaft", of_the_family(False)), ("threadcutter", "Threadcutter", of_the_family(True)),
            ("thunderstorm", "Thunderstorm", of_the_thunderstorm())):
        on = {piece: "body" for piece in made if piece != "body"} | {"round": "magazine"}
        write_rig(weapons / gun, gun, title, made, on, getattr(moves, gun.upper()))
    for name, (solid, points) in (
            ("threadcutter_magazine", (family.magazine(10), dict(magazine=family.MAGAZINE))), ("shaft_30_round_magazine", family.long_magazine())):
        write_part(Path(pack) / "magazines" / name, name, solid, points)
    guard, points = family.quiet_rail_guard()
    can, can_points = thunderstorm.thunderstorm_can()
    for name, solid, points in (
            ("quiet_rail_guard", guard, dict(handguard=family.GUARD) | points), ("quiet_rail_cover", *family.quiet_rail_cover()),
            ("alloy_stock", family.alloy_stock(), dict(stock=family.POINTS["stock"])),
            ("psst_scope", *family.psst_scope()), ("thunderstorm_can", can, dict(handguard=thunderstorm.GUARD) | can_points)):
        write_part(items / name, name, solid, points)


if __name__ == "__main__":
    main(sys.argv[1])
