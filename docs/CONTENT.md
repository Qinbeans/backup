# Content packs

Decided: weapons, creatures, items and the rest are data files, so that content can be
added or changed without touching code. Dungeon and Friends tested the idea; this is the
same system with what it taught us. The format below is a proposal.

```mermaid
flowchart LR
  core["packs/core<br/>the game's own"] --> load
  mod["Another pack<br/>depends on core"] --> load
  load["Load in dependency order<br/>resolve extends, check everything"] --> reg["Registry<br/>core:g9, core:ugv_saw"]
  reg -- "numbers and rules" --> sim["backup-sim"]
  reg -- "models, clips, sounds" --> game["Game only"]
  load -- "hash of the rules" --> net["Must match to play together"]
```

## What is data

| Kind | Holds |
| --- | --- |
| `weapon` | Size of magazine, calibre, fire rate, recoil, reload stages, points for sights |
| `ammo`, `magazine` | Damage, penetration, speed, pellets, how many go on a tile, what fits what |
| `item` | Medicine, armour, backpacks, secured containers (tag `container`), loot: size in tiles, the grid inside if it holds things, weight, price, effect |
| `item` with the tag `attachment` | A part for a gun: which places it fits, places it adds, what it cannot be used with, what it changes, its model. Looks, such as paint, are a kind that changes no numbers. One that can be switched on says so in `shines`: `as` a `torch` or a `laser`, its colour, and how much further off enemies see it. One that is `infrared` is only seen with night vision |
| `npc` | What it wears, holds and carries, each with its chance to be looted; health by limb, senses, movement, attacks with their wind-up, and `experience`, what killing one teaches |
| `raid` | Its waves: who comes, how many, how fast and for how long; how long the way out is open; and the flood at the end |
| `container` | What can be in a car or something else that stands around in a level, and how likely |
| `recipe` | What can be made at the workbench: what it uses up, the level it needs, what comes before, and what it gives |
| `trader` | Call sign and talk, what is sold, what is bought, and for how much |
| `map` | Somewhere a raid can be: its name and place in the region, which code builds its level, who comes, and its light, fog, mist, dust and sky, at each hour of the day |

## Layout

One folder for each thing, with everything it needs, so it can be copied or deleted whole:

```
packs/core/
  pack.json
  weapons/g9/          weapon.json  g9.vox  g9.rig.json  sounds/fire_1.wav
  ammo/slug/           ammo.json
  npcs/bandit_a.json   who somebody is; bandit_b.json is another with the same body
  npcs/bandit/         bandit.vox  bandit.rig.json  sounds/notice_1.wav
  items/bandage/       item.json    bandage.vox
  arms/bare_hands/     the hands one sees, one folder for each pose. work_gloves/ and dark_gloves/ are the same with something on. And the sleeves
  player/              player.vox  player.rig.json: the player's own body, with a piece for each thing worn. art/models/player/make.py makes it
  looks/shirt.json     what one can look like: face.json, hair.json and pants.json beside it
  magazines/g9_magazine/  magazine.json
  raids/factory.json
  maps/factory.json    maps/region.png is the picture they are places in
  papers/papers.json   what is written on the papers that can be read, beside their pictures and the letters of each hand.
                       art/papers/make.py draws those
  containers/car.json  what can be in a car; van.json and lorry.json beside it
  cars/saloon.vox      what one looks like, in three colours. art/models/cars/make.py makes them
  traders/foreman.json
  recipes/extra_shelf.json
  splash/sad_bun_480.png  who made the game, once for each height; art/splash/make.py draws them
```

```json
{
  "$schema": "../../../schemas/weapon.json",
  "id": "g9",
  "name": "G9",
  "price": 450,
  "tags": ["sidearm", "gun"],
  "model": "g9.rig.json",
  "calibre": "core:9mm",
  "magazines": ["core:g9_magazine"],
  "muzzle": {"round": "core:9mm", "speed": 360},
  "selector": ["semi"],
  "fire": {"rounds_per_minute": 400},
  "recoil": {"up": 1.4, "side": 0.3, "recover_ms": 180},
  "spread": {"hip": 2.0, "aimed": 0.15},
  "reload": [
    {"stage": "magazine_out", "ms": 500},
    {"stage": "magazine_in", "ms": 700},
    {"stage": "slide_forward", "ms": 300}
  ],
  "check_ms": 1300,
  "handling": {"held": [0.098, -0.140, -0.300], "eye": 0.21, "raise_ms": 200, "draw_ms": 480, "stow_ms": 350}
}
```

**Something that is only swung** says `swing` instead of all that is about shots (`calibre` to `handling`):
`"swing": {"takes_ms": 1600, "reach": 2.0, "damage": 110, "pushes": 160, "breath": 1700, "draw_ms": 1200, "stow_ms": 900}`.
It lands halfway. Its rig needs the points `grip`, where the left fist nearly is, and `muzzle`, its end at the head, and goes ahead from
the one to the other. Its `sounds` are `draw`, `swing`, `body`, `armour` and `wall`. The Breaker's hammer is one.

`selector` lists the positions of the lever in order, at most four and none twice: `safe`, `semi`,
`pump`, `bolt`, `auto`, `2-round`, `3-round` and `4-round`. A gun begins in the first that fires, and B goes
to the next, such as `["safe", "semi", "3-round"]`. One pull fires a whole burst, even if the trigger
is let go. A rig can have a piece named `selector`, and a clip of that name that is at each position
after as many seconds as its number, from 0: the lever turns there under the thumb. With a point `ring`,
the left hand turns it there. The clip can move other pieces too, such as a `safety`. `pump` is for guns with a tube: on `semi`, those load the next shell by themselves.
`bolt` is for guns with magazines, and only `safe` can be beside it. The last stage of their `reload` is called `bolt` and not
`slide_forward`: so long the bolt takes, after a new magazine and after each shot.

Somebody to fight has a file of their own, and several can share a body. `loot` is the chance,
in percent, that a thing can be taken from them. `part` is what shows it on the model: it is
gone from there once it is broken or taken.

```json
{
  "id": "bandit_b",
  "name": "Bandit",
  "model": "bandit/bandit.rig.json",
  "wears": [{"item": "core:backpack", "part": "backpack", "loot": 100}],
  "equipped": {"item": "core:g9", "loot": 50},
  "inventory": [
    {"item": "core:g9_magazine", "loot": 90},
    {"item": "core:medkit", "loot": 30}
  ],
  "health": {"head": 35, "torso": 70, "left_arm": 30, "right_arm": 30, "left_leg": 35, "right_leg": 35}
}
```

What somebody holds can have parts on it, in `fitted`, by the names of the gun's places. They are
seen on the gun, and whoever takes it gets them too:

```json
"equipped": {
  "item": "core:smg9",
  "fitted": {"sight": "core:eyeotek_holo", "barrel": "core:long_pipe", "muzzle": "core:hush_can"},
  "loot": 100
}
```

Of rounds, and in a magazine, there can be some number between two, `"count": [6, 24]`. Without that
there are as many as go on a tile or into it.

A gun that takes `magazines` has a place for one by itself, called `magazine`: it is not among its
`places`, and no part can have that name. A magazine is `part_of` a gun: seen closely, it looks like the piece of that name in the gun. On its
tiles it has a still picture, `tile/tile.vox`, with a voxel for each pixel, and so do rounds. When
one inspects them, rounds are shown as one of them, `round/round.vox`.
`art/models/magazines/tiles.py` makes those of magazines, and `art/models/rounds/make.py` those of rounds. For larger and smaller ones see [Magazines of more sizes](#magazines-of-more-sizes).

An npc's `attack` has a `penetration` too: what its blows or shots get through armour with.

An npc's body and how it moves:

| Field | What it says |
| --- | --- |
| `voxel` | How large a voxel is, in metres. The same model can be a larger or a smaller person with it |
| `gun_size` | How large the gun in its hand is drawn, times what it is with everybody else. Without this it is 1 |
| `health` | How much each limb takes: `head`, `torso`, `left_arm`, `right_arm`, `left_leg` and `right_leg`. All six have to be there. Left is the body's own left. A file from before 0.5 with `arms` or `legs` is refused |
| `limbs` | Which parts of the model count as each of those six. Each part is a box that can be hit, as it is in the model at rest: 14 at most. Feet that are parts of their own, `foot_left` and `foot_right`, go with the shins and are no boxes |
| `machine` | `true` for one: sparks, scrap and smoke instead of blood, and no breath. Its model has the part `hull`, three pictures of each track, `track_left_0` to `track_left_2` and the same on the right, of which the first belongs to a limb, and the points `lamp` and `smoke` |
| `shown` | Parts that are only seen, such as a cap or a gun |
| `guards` | Parts that are plates and never wear out: `level` is as with armour, and `stops` how much of a hit they take, in percent, from rounds up to that level |
| `weak` | Parts that are hurt more, and how many times as much |
| `cover` | The part, one of its limbs, that it holds before the others. Nothing hits it while it braces or recovers, and only its lower half or so while it sticks in the ground |
| `air` | For one with a `current`: the `part` that this comes out of, how much damage that `holds`, and the part `torn`, one of `shown`, that is seen once it is broken. Then there is no more current, its blows take 1.4 times as long, and it turns as much slower |
| `faction` | `bandits`, `raiders`, `hunters` or `solenya`: they stand together, and fight the other factions. Without it one is only after the player |
| `tactics` | How well it fights: `none`, `clumsy`, `trained`, `drilled` or `expert`. Left out it is `none`, for machines and whoever hunts by a plan of their own. A `clumsy` one fumbles, the others get behind something, run there and listen, each a little better than the one before |
| `flinches`, `staggers` | How much one hit has to do before it interrupts them, a little or for longer |
| `moves.half_width`, `moves.height` | The body, in metres. They only come from and go where it fits |
| `moves.strides` | How far one round of the walk clip and of the run clip takes them, in metres. The clip follows the way, so feet do not slide |
| `moves.weaves` | How far they turn from side to side while they hunt, in degrees |
| `calls` | Telling others where a player is: those of the faction `of`, or of its own if it has one (then without `of`), up to `within` metres away. It has to see the player for `takes_ms` first, standing still, and then not for `every_ms`. They only learn the place. Whoever `tracks` knows it anyway. Not together with `hunts`, `flees` or `charges`. Left out, it calls nobody |

And in its `attack`:

| Field | What it says |
| --- | --- |
| `limbs` | Where it hits, `head`, `torso`, `arms` or `legs`, and how often each compared with the others. Which arm or leg depends on the side that it comes from |
| `hits`, `shots`, `between_ms` | For one that shoots: how many of 100 hit, how many come at once, and the time between them |
| `reload_ms` | For one that shoots and does not hunt: how long it stands there each time its magazine is empty, with the clip `reload`. The bolt is heard before each time it fires. Without this it takes no time |
| `sprays` | Fire. It goes `reach` metres, `degrees` to each side, for `lasts_ms`, and does the `damage` every `every_ms` to whoever stands in it. It follows at `turns_per_second`. Walls stop it |
| `charges` | Running somebody down: `from` and `to` how far away, at what `speed`, for `lasts_ms` at most, after `wind_up_ms`. It turns only `turns_per_second` degrees meanwhile, does its own `damage`, and is `dazed_ms` against a wall. `every_ms` it can again. Whoever it hits sees double for a moment. With `lobs` it does so when somebody is too close for a shell, and needs the clips `lower`, `charge` and `dazed`. `stride` is as in `moves` |
| `quakes` | A shock along the ground, for one that slams its `cover` into the ground: it begins `within` so many metres, after `wind_up_ms`, and runs up to `reach` metres at `speed`, `degrees` to each side. It hurts the legs of everybody on the ground there with its own `damage`, goes up slopes, and neither through walls nor up on things. It stands there for `lasts_ms`, and `every_ms` it can again. Not together with `charges` or `hunts` |
| `stamps` | The same, for one that `quakes`, to all sides around it, for whoever is beside or behind it, `within` so many metres |
| `current` | Current through the floor, for one with `air`, which are its coils then: after `wind_up_ms` everything of metal, every grating and every wet floor within `reach` metres is live for `lasts_ms`, and hurts the legs of everybody who stands on it every `beats_ms` with its own `damage`. Other floors are safe, and so is being in the air. `every_ms` it can again, as soon as somebody stands on such a floor, seen or not. Uses the clips and sounds `brace` and `quake`. Not together with `quakes`, `charges` or `hunts` |
| `lobs` | Shells in a high arc, for one whose `hunts.as` is `leader`: `from` and `to` how far away, after `wind_up_ms`, in the air for `flies_ms`, `every_ms` at most. They hurt whoever is less than `wide` metres from where one lands, up to `damage`, and land up to `aside` metres from where they were meant to |

- **Clips:** every rig has `stand`, `walk`, `run`, `startled`, `hurt` and `die`. One that hits has `wind_up` and
  `swing`, one that shoots `aim` and `shoot`, one that sprays all three of `wind_up`, `spray` and `swing`, one that charges also
  `brace`, `charge` and `dazed`, one that lobs also `brace` and `lob`, one that quakes `brace` and `quake`, one that stamps `rear` and `stamp`, and one that `mends` the clip `mend` (`art/models/mending/mend.py`).
  Those with `tactics` can have `sprint`, `duck`, `kneel_aim`, `kneel_shoot` and `fumble` (`art/models/tactics/tactics.py`). With `duck` in its rig one
  kneels, and is a fifth smaller then. Without the others it uses `run`, `aim`, `shoot` and `hurt`
  and the sound `mend`.

**`mends`**, for one who falls back and treats itself once it is badly hurt. It runs to the nearest place where no player sees
it, kneels down, and its guards go for whoever is after it:

| Field | Meaning |
| --- | --- |
| `below` | It does so once its torso has less than this left, in percent of all it has |
| `times` | How often in a raid. One that was spoilt counts too |
| `takes_ms`, `gets` | How long it kneels, and how much its torso gets back at the end of it, in percent of all it has |
| `spoils` | As much damage in that time spoils it, and it fights on. So does a grenade beside it |
| `speed`, `within` | How fast it runs there, in metres a second, and how far away that is at most |

**`throws`**, for one who has grenades in its `inventory`. It throws them only at somebody whom it has seen and who then stays
behind something:

| Field | Meaning |
| --- | --- |
| `grenade` | The full id. It has as many as there are in its inventory, and what it threw is not on its body |
| `from`, `to` | How near and how far away somebody is, in metres |
| `after_ms` | How long they have been out of its sight |
| `wind_up_ms` | How long it is seen and heard before it throws |
| `every_ms`, `percent` | How often it thinks about it, and how likely it is each time |

**`launches`**, for one with a launcher in its hand (`equipped`), or under the gun there (`fitted`), and rounds for it in its `inventory`:

| Field | Meaning |
| --- | --- |
| `round` | The full id of the rounds. It fires as many as its inventory says at most, and what is left is on its body |
| `flat` | Whether it fires straight at whom it sees, as with the C11. If not, it fires in an arc, also at where it saw them last |
| `from`, `to` | How near and how far away somebody is, in metres. `from` is not less than the round's `wakes_m` |
| `wind_up_ms` | From 800. It raises the launcher for so long, and is heard. The shot goes where they were then |
| `every_ms` | How long it waits after each shot |
| `backs_off` | Whether it gets away from whoever is nearer than `from`. Without it, it does what `attack` says |

It never fires while one of its own is where the shot would land, or in the way of one that is `flat`. With a `cover` it stays behind that as it does. With a launcher in its hand, its `attack` is a blow, with a `damage` of its own and no `hits`:

```json
"equipped": {"item": "core:mkgl", "loot": 100},
"inventory": [{"item": "core:40mm_he", "loot": 60, "count": [3, 4]}],
"launches": {"round": "core:40mm_he", "from": 16, "to": 60, "wind_up_ms": 1500, "every_ms": 5000, "backs_off": true}
```
- **Who shoots without a gun** in `equipped` has it in the model. The flash, or the flame, is at the rig's point
  `nozzle`, and the shot is `fire` in its own sounds. With a wind-up of more than a second it plays `spin_up`.
- **Sparks come** out of what is left of its coils at the rig's point `leak`.
- **Eyes glow red** if the rig has the points `eye_left` and `eye_right`, until whoever it is dies. Fog does not hide them.
- **Models** come from `art/models/<name>/make.py`. `art/models/posing.py` poses them and puts feet and
  hands on the floor, and `art/models/giant.py` is the body that all bosses share.

Whatever a level says can be searched, apart from bodies, is a container. What is in one is said by its kind, in
`containers/<id>.json`:

```json
{
  "id": "car",
  "says": "In the car",
  "full": 45,
  "things": [
    {"item": "core:scrap", "loot": 45},
    {"item": "core:9mm", "loot": 26, "count": [8, 30]}
  ]
}
```

- `says` is written over what is in it. `full` is the chance, in percent, that there is anything in it at all. Then each
  of the `things` is there by its own chance, `loot`. They have the same fields as what an npc carries, but for
  `part`.
- With `"on": "core:moor"` a thing is only there on that map, even if such containers stand on others too.
- The list can be as long as one likes. What finds no room in the 7 by 9 tiles is left out, the smallest first.
- The number of the raid and that of the container decide, so it is the same however often a raid is
  played again.
- Where they stand is code. `Level::park` leaves a car, which is a container by itself. For something else, such as a
  locker, push a `Container::new(kind, middle, size, facing)` to `Level::containers`, and write a file for its
  kind.

A raid is a list of waves, with at most 200 enemies in all of them, together with 8 of the flood and those who roam. Of each group, `count` come, chosen from `of`. `together` are there at
once, and one more every `every_s` seconds:

```json
{
  "id": "factory",
  "waves": [
    {"groups": [{"of": ["core:bandit_a", "core:bandit_b"], "count": 5}], "together": 2, "every_s": 12, "lasts_s": 300}
  ],
  "way_out_s": 60,
  "flood": {"of": ["core:bandit_a", "core:raider_a"], "every_s": 5}
}
```

A raid on a large map can have more, which `raids/moor.json` does:

```json
{
  "quiet_s": 90,
  "roamers": {
    "groups": [
      {"of": ["core:sniper"], "count": 7},
      {"of": ["core:hunter"], "count": 6, "together": 2}
    ],
    "again_s": 200
  },
  "ways_out": [3, 5],
  "ways_apart_m": 220
}
```

- In a large level nobody finds all of a wave. There it can have `kills` and `most` instead of `lasts_s`: it is over once the
  player has killed so many, whoever that was. Until then one more comes every `every_s`, as long as fewer than `most` are
  alive, and whoever is far off and has lost the player makes room. The groups say who comes, and when all of them have been
  there, they come again. Best is a few more of them than `kills`, so that bodies stay.
- `roamers` are there from the beginning, between the waves as well, and count for none of them. `together` is how many
  of them keep to each other. After `again_s` somebody else comes for one who is dead, far from the player; with 0 nobody does.
  Without `roamers` there are only the waves.
- A group with `"holds": true` holds the guarded place of a level (`Level::guarded`), all of them together, and nobody comes again
  for them. Whom they guard there is said by `boss`, see below.
- `quiet_s` is how long the first wave is waited for. For nothing but the hunt give the waves few enemies.
- `ways_out` is how many open at once, from the first number to the second, another each time. There is one without it, and at
  most 5. They are at least `ways_apart_m` from each other if there is room for that, and up to 400. Where there are several,
  the nearest is so near that whoever sets out at once and walks gets there within `way_out_s`. Where there are several, they
  open only under the open sky.

The boss of a map, with those who guard them, is said by `boss`:

```json
{
  "boss": {
    "who": "core:raw_tank",
    "with": {"of": ["core:raw_tank_guard_mk4", "core:raw_tank_guard_c11"], "count": 4},
    "comes": [5, 10]
  }
}
```

- `comes` are the numbers of the waves with which they come, 4 seconds after its beginning. The first time they always do, and
  after that only if they were killed. Their body stays, and the next one has everything again. Players are told both times.
- `0` in `comes` is from the beginning: then they are far from the players, know of none, and nobody is told. If they come again
  with a later wave, that is far off too. So somebody who walks about, and `hunts`, is `"comes": [0, 10]`.
- `place` is where they stay: `"guarded"` for the place that the level has for that (`Level::guarded`), or three numbers in
  metres, as in `"place": [160, 12, 160]`. They appear within 12 metres of it, out of sight of all players and 15 metres from
  them, or else come from elsewhere and go there. For that their own `hunts.as` has to be `leader`, or they have `moves.keeps`: so many
  metres from there they go for somebody, and then back. Those with them stand before one like that, do not get out of the way when hit, shoot past him,
  and all run at whoever has left him with less than a third. Without `place` they come for
  the players. No way out opens within `keeps` and 10 metres of a `place` like that.
- No wave waits for a boss who has a `place`, or is there from the beginning. For the others it does, as for everybody in it.
- `with` can be left out. It is up to 8, as evenly from `of` as it goes, and all of these `hunts` as `guard`: they appear around
  the boss, stay as near as their `keeps`, are told where whoever the boss goes for is, and go round to the sides once the boss
  is within 18 metres of them. Every other one with `tracks` runs at whoever loads or treats a wound. Once the boss is dead those with
  `tracks` come for the players. Those who were killed come again with the boss, and the
  others go on with the next one.
- Everything that a boss and those with them wear, hold and carry has `"loot": 100`. A test looks at that for each map.

Somebody better than the others, who comes more often the longer a raid takes, is said by `elite`:

```json
{
  "elite": {
    "of": [{"is": "core:elite_raider_mk4", "share": 30}, {"is": "core:elite_raider_mk7", "share": 5}],
    "instead_of": ["core:raider_a", "core:raider_b"],
    "percent": [0, 0, 0, 15, 25, 35, 50, 65, 80, 95],
    "second": [0, 0, 0, 0, 0, 0, 0, 10, 20, 35],
    "at_once": 1
  }
}
```

- `percent` has a number for each wave: in so many of a hundred raids one of them comes in it. In `second` of a hundred there are
  two in it. The numbers are the same for a party.
- Who it is each time is drawn from `of`. One with a `share` of 30 comes twice as often as one with 15.
- They take the place of the first of `instead_of` that is in that wave, so there are no more enemies for it. A wave with a number
  needs a group of nobody but those, or the raid is refused.
- With `every_s` the numbers are not for the waves but for so many seconds each, from the beginning of the raid, and there can be as many
  as one likes. They come at any moment of that time, beside everybody else, and `instead_of` is not needed. The Moor has it, as its waves
  last until enough are dead.
- No more than `at_once` are alive at the same time. The next one waits until 20 seconds after the last one has died, and the wave waits
  with them.

What several npcs share can be said once, in the folder of their model: `npcs/elite_raider/elite_raider.json` is `abstract`, and
`npcs/elite_raider_mk7.json` begins with `"extends": "core:elite_raider"` and says only what is different. Lists are replaced as a whole.
**To add a type of elite raider:** copy one of the `npcs/elite_raider_*.json`, give it its `id`, the gun with its parts, the magazines and rounds in its
`inventory`, an `attack` that suits the gun, and in `shown` a scarf of its own colour (`SCARVES` in
`art/models/elite_raider/make.py`), and add it to `of` in the raids. It goes no further from a player than four fifths of
its `reach`. The tests in `tests/elite.rs` and `tests/kinds.rs` have a list of all types.

Whoever roams needs `hunts` in its file, and anybody else may have it too:

```json
{
  "equipped": {"item": "core:mk4", "fitted": {"sight": "core:bodger_mount", "scope": "core:maelstrom_rasor"}, "loot": 100},
  "attack": {"reach": 360, "wind_up_ms": 2600, "recover_ms": 1700, "hits": 82},
  "hunts": {"as": "sniper", "notices_ms": 1900, "hears_shots": 7, "leaves_after": 3}
}
```

- `as` is `sniper`, who watches from the `lookouts` of a level, `hunter`, who walks around and follows footprints and sounds,
  or `elite`, who comes from the side like a hunter, but gets behind something when hit from afar and after `leaves_after` shots, and loads there.
  With `tracks` in its `senses` an elite learns every 20 seconds about where the player is. Nobody comes in the place of a dead one.
  A `guard` stays around its place, or around the `leader` it came with, and shoots from cover, or `launches` and has no
  gun. Neither goes further from there than `keeps` metres.
  A `leader` needs `attack.lobs` and no gun.
  A `stalker` follows one player, the one who is alone if there are several: far off, out of sight, and fast where nobody sees it. It aims once they stand
  still in the open, load, treat a wound or shoot, and only from where it is out of sight after a few steps and has a way on from there. After
  `leaves_after` shots it is gone at the speed of `flees`, in metres a second, and does not shoot for half a minute. It keeps away from whoever comes near, and
  fights if there is nothing to get behind. Others can hurt it, but always leave it a third. It gets better once nobody has hit it for 45 seconds;
  what it wears does not. Its sounds also need `crack`, which is heard near whoever a round of it passes.
- `notices_ms` is how long it takes to be sure that somebody is there who walks upright 100 metres away. Less from nearby and for who runs,
  more for who crouches, lies or keeps still.
- `hears_shots` is how many times as far off as others it hears a shot, and after `leaves_after` shots it goes somewhere
  else.
- **The gun decides the rest:** without `damage` and `penetration` they are those of its usual round. How fast that
  flies, how many are in the gun, how long it takes to load and the least time from one shot to the next come
  from it as well. So another gun is one line. `reach` and `sees` go up to 400 metres, and no further than a round flies in
  0.6 seconds.

An animal has `flees` instead of an `attack`, and no `faction`:

```json
{"flees": {"near": 20, "hears_shots": 3, "far": 50}}
```

- `near`: from how near it runs from somebody who walks, in metres. `far`: how far it runs.
- `hears_shots` is as above. From a shot within three times `near` it runs, and at others it lifts its head.
- Its model needs the clip `alert`, for when it listens, and none for blows. `stand` is how it grazes.

A map is somewhere a raid can be. `place` is where its dot is on `maps/region.png`, from the left and from
the top, as a share of it, and `roads` are the maps that dotted lines go to:

```json
{
  "id": "forest",
  "name": "Forest",
  "says": "Open ground. Whoever moves is seen",
  "place": [0.3125, 0.38],
  "roads": ["core:factory"],
  "level": "forest",
  "raid": "core:forest",
  "air": {
    "day": {"highest": [0.55, 0.72, -0.42], "stars": 260, "hours": [
      {"at": 0, "light": [0.19, 0.24, 0.31], "shines": [0.5, 0.62, 0.78], "sky": [9, 14, 32], "stars": 1,
       "fog": {"color": [30, 39, 51], "from": 5, "to": 38}},
      {"at": 12, "light": [0.52, 0.56, 0.54], "shines": [1.05, 1.0, 0.86], "sky": [92, 122, 150],
       "fog": {"color": [126, 142, 138], "from": 8, "to": 64}}
    ]},
    "wind": 0.3,
    "thick": 0.55,
    "places": [{"from": [34, 0, 0], "to": [44, 2.8, 40], "thick": 0.95}]
  }
}
```

- **`level` is code**: a function that makes one from a number, listed by name in `src/content/maps.rs`.
  A new map that uses one there needs no code at all.
- Without `level` and `raid`, a map is shown with a lock.
- `lies` is what is on the floor there in some raids: `[{"item": "core:dam_blueprint", "loot": 15, "at": [[62, 24, 12]]}]`.
  `loot` is the chance in percent, and `at` are the places where it can be then, one of them: x, up and z in metres, where
  somebody can stand.
- `air` is what one sees by and through. `light` comes from everywhere, and 1.0 is as bright as things are
  painted. `fog` starts at `from` and hides everything at `to`, in metres. `wind` is how loud that is, from
  0 to 1. Without `air` it is as in the test room.
- `day`, also in `air`, takes the place of `light` and `fog` outdoors, and brings the sky, the sun and the moon.
  `hours` are from 2 to 10 moments of the day in their order, each `at` an hour from 0 to 24, and between two of them
  everything is between theirs. `shines` is the light of the sun, or from 20:00 to 6:00 of the moon, which throws
  shadows; both fade by themselves near the horizon. `highest` is the way to them in the middle of their way: right, up
  and back. `sky` is its colour straight up, and at the horizon it is that of the fog. `stars` of the day is how many there
  are, and `stars` of an hour how much is seen of them, from 0 to 1. Without a `day` there is a ceiling, and it is always
  as light. A day takes three and a half hours, see `DAY` in `crates/backup-sim/src/time.rs`. To look at one hour:
  `--map forest --start 60,60,0,0 --time 21:30`.
- `clouds`, also in `air`, is the `color` of those that lie on a mountain, seen from above at the brightest time of
  the day; at others they are as dark as everything. Where they are is made with the level, in
  `crates/backup-sim/src/level/clouds.rs`, as enemies do not see through them either. In a level without any it does nothing.
- `thick`, also in `air`, is how much dust or mist hangs there, from 0 to 1. It is what the beams of
  lasers and torches are seen in, and does nothing else: at 0 a laser is hardly more than its dot, at 0.25 one has
  to look for its beam, and at 0.6 beams are plain. Without it, it is 0.25. `places` are up to 8 boxes
  where it is different, such as a dusty hall or the mist over a stream, `from` their lowest corner `to` their
  highest in metres: x, up and z. Around them it changes over a metre, and where they overlap the
  later one counts.
- `mist`, also in `air`, lies low, as over water: `{"up_to": 23.9, "fades": 1.6, "hides": 0.6}` is up to that
  height, fades over so many metres there, and hides so much of what is far away. It has the colour of the fog.
- `dry`, also in `air`, is true where it hardly ever rains: ground, rock, plaster and leaves are then drawn with the
  `dry_` textures, in the colours of dust and dead grass.
- `inside` is what `light` and `fog` are where no daylight gets to, at the brightest hour of the day; at night they are darker too:
  `{"light": [0.15, 0.18, 0.18], "fog": {"color": [9, 11, 12], "from": 2.5, "to": 24}}`. Daylight gets about 9 metres into a
  building or down a flight of stairs, less with each. Without `inside`, it is as bright in there as outdoors.
- A level with a `lake` has still water at that height. Its deep part is made of `Lake`, which nobody gets into, and
  the shallow part of `Water`. North and south of such a level the land goes on until the fog hides it.
- A level with an open sky sets `has_sky`. Its ground is made of earth, grass, gravel, sand, water and rock,
  which are drawn with slopes, and its trees are planted with `Level::plant`
  (`crates/backup-sim/src/level/tree/`). `rooms/forest` and `rooms/dam` are examples.
- `lookouts` of a level are heights to watch from, and `goes_on` says that there is land on all sides of it. A large
  level is kept in cubes of 16 cells, where one of a single block takes no room. `rooms/moor` is an example.
- Textures are drawn by `tools/textures/generate.py`, and those for outdoors by `outdoors.py` beside it.
  `dry.py` draws some of those again for dry land.

A shotgun has no `magazines` but a tube, and `spread.pellets`, how far each pellet can be off:

```json
{
  "extends": "core:shotgun_base",
  "id": "bernard",
  "name": "Bernard",
  "model": "bernard.rig.json",
  "tube": {"holds": 5, "shells": ["core:00_buck", "core:no_4_buck", "core:slug", "core:flechette"]},
  "muzzle": {"round": "core:00_buck", "speed": 400},
  "handling": {"held": [0.109, -0.157, -0.300], "eye": 0.34, "raise_ms": 330, "draw_ms": 700, "stow_ms": 500}
}
```

A shotgun may have `magazines` instead, as the Saba does. A gun tagged `shotgun` throws shells when
it is fired or pumped, and any other throws brass.

### Rounds

One folder in `ammo` for each kind. A gun with magazines takes every kind of its `calibre`, a
shotgun those that its `tube` names, and there is room for eight kinds. A magazine names the
`calibres` of the rounds that go into it. It takes any mix of them, 60 at most.

Every round needs a line for the loose ones in `src/content/placeholders/`, and one for each kind of magazine that it goes into, which
the guns name in their `fed_by`: without it nobody can load it. A test tells what is missing.

A round is a tracer with `"tracer": {"lights": 5, "burns_out": 800, "color": [255, 92, 48]}`: from where to where one sees it
fly, in metres, and in which colour. To give a calibre its tracers, add the round, one line for the loose ones and one for each
kind of magazine in `src/content/placeholders/tracers.rs`, and those magazines to what feeds the guns.

What an enemy fires is what is in its gun. Its magazine can have a `pattern` in the enemy's `inventory`:

```json
{"item": "core:stanag_magazine", "loot": 100, "pattern": ["core:5_56", "core:5_56", "core:5_56_tracer"]}
```

These are loose rounds by their full ids, at most 6, from the bottom of the magazine up and over again. The last
one in is fired first. A gun with a tube has the `pattern` in `equipped`. Of the magazines that fit the gun, the first
in the file is the one in it, and others of the same `item` are loaded alike. Each shot is one of these rounds:
its line and the colour of that if it is a tracer, how fast it flies, its `penetration`, unless `attack` says one for all
of them, and its damage. `damage` in `attack` is that of the gun's usual round, and another does more or less in
proportion. For one kind only, name that one. **Without a `pattern` every shot is the usual round of the gun**, whatever
the magazine is. On the body one finds what is left, in the same order. How loud a shot is still goes by the
usual round.

```json
{
  "id": "9mm_armour_piercing",
  "name": "9 mm armour piercing",
  "tags": ["ammo"],
  "price": 180,
  "calibre": "core:9mm",
  "pellets": 1,
  "damage": 29,
  "penetration": 38,
  "speed": 440,
  "pattern": 1.0,
  "recoil": 1.1,
  "loud": 1.1,
  "stack": 50
}
```

`pattern`, `recoil` and `loud` multiply the gun's own. A gun's `muzzle` names its usual round and
the `speed`, in metres a second, at which that leaves its barrel. A barrel part changes it with
`speed` in its `changes`. Every round leaves a gun as much faster or slower than its own `speed`
as the usual one does, and its `penetration` goes up and down with it. Slower than sound, 340
metres a second, it is much quieter.

### What goes off

A round, or an item, goes off with `bursts`:

```json
"bursts": {"damage": 120, "reach": 4.0, "splinters": {"count": 320, "damage": 28, "penetration": 12, "reach": 13}},
"wakes_m": 14
```

- `damage` is that of the blast in the middle. It gets less up to `reach` metres away. Whoever is a third
  behind something takes a third less, and whoever is all behind it takes none. In a small room it is stronger. Armour does not help against it.
- `splinters` fly in all directions, up to `reach` metres. They are like small shots: something in the way stops them, and armour with a
  good level too. Left out, there are none.
- `wakes_m`, of a round only, is how far it flies until it goes off at all. Nearer, it only hits with its own `damage`.

**A grenade** is an item with the tag `grenade`, and with `bursts` in `grenade`, beside `fuse_ms`, how long it takes when the lever is off, and `speed`, how
fast it leaves the hand in metres a second. With `wakes_ms` it goes off where it hits something, once it has been in the air for so long, and `fuse_ms` is for the case that it never does.

### Launchers

A gun with `bursts` in its rounds. What else is different:

- **A drum** is a `tube` whose `pump` takes 0 ms: nothing is worked by hand between the shots. `holds` is what is in there beside the round
  before the barrel, so 5 for six rounds, and 0 for a single one.
- **`launcher`** on a part names the weapon that hangs there, with everything it comes with but its stock. It goes in the place `handguard`,
  and the gun has a second trigger then.
- **`ranges_to_m`** on a sight that is no scope: it is set for the distance with the wheel, up to so many metres.

### Silencers that stay

**`built_in`** on a gun are changes that nothing takes off, such as `{"loud": 0.3, "flash": 0.0}`.

### Another calibre

A part can make its gun fire something else, with a `muzzle` like the gun's own:

```json
{
  "id": "blk_barrel",
  "muzzle": {"round": "core:300_blk", "speed": 660}
}
```

- **The calibre is that of the round.** With the part on, the gun has that calibre's rounds, speed,
  kick and noise, and takes magazines with those rounds in them. Its own `calibre` and `muzzle` are
  for what it comes with, so nothing in `comes_with` brings another.
- **A magazine for both** names both in its `calibres`. The list of the gun's `magazines` stays as
  it is. The game has a thing for each kind of round in it, as for any magazine.
- **`calibres` on a part** are the only ones that it goes with, such as a brake too narrow for a
  wider bullet. Without that it goes with all.
- **Nothing of another calibre gets in.** A magazine or a brake for another one is refused. While
  the magazine in the gun has rounds in it, the barrel cannot be changed to another calibre, and the
  game says to take it out first. An empty one can stay. A round that was ready to fire comes out
  when the barrel is changed in a raid.

### Magazines of more sizes

A gun can take magazines of several sizes, which all hold a different number. Its `magazines` lists them, and the first is what
it comes with:

```json
"magazines": ["core:g9_magazine", "core:g9_17_round_magazine", "core:g9_33_round_magazine", "core:g9_drum_magazine"]
```

```json
{
  "id": "g9_drum_magazine",
  "name": "G9 drum magazine",
  "description": "Fifty rounds in a drum under a pistol. It weighs more than the pistol does.",
  "tags": ["magazine"],
  "price": 390,
  "calibres": ["core:9mm"],
  "holds": 50,
  "part_of": "core:g9",
  "changes": {"magazine_ms": 1.7, "raise_ms": 1.4}
}
```

- **`changes`** is what handling a gun with it takes, as a part of what the gun says: `magazine_ms` for taking it out and for
  putting it in, `raise_ms` for raising the gun to the eye. Both are 1 without it, and from 0.5 to 2.5.
- **`part_of`** tells what it fits: whatever takes the first magazine of that gun. All that a gun lists have to be of one such
  family, and no two of a family can hold as many: the rules and the recordings tell them apart by that alone. Of two guns that share their magazines, but come with another one each, both list the same ones, each with its own
  first, and all of them are `part_of` the same gun.
- **Its model** is `ID.vox` with `ID.points.json` beside its magazine.json. The point `magazine` goes on the gun's point of that
  name. Without a model it is the piece `magazine` of the gun that it is `part_of`. The upper end of all has to be alike, as the round
  on top, the clips and the hand are those of the first. `art/models/magazines/make.py` makes them from that one: a line
  there says how many layers more or fewer, and how large the drum is. Those of the K guns and of the Shaft come from
  their own scripts, `art/models/k_rifles/make.py` and `art/models/quiet/make.py`, as they are bent too much for it, and those of
  the Jukebox and the XRC from `art/models/eight_six/make.py`.
- **Its tiles** are `tile/tile.vox`, from `art/models/magazines/tiles.py`: the whole magazine from the side as it is in the gun, or
  a drum from the front. A line in `ALL` names its family, on how many tiles it is, and how many rows are free at the foot. A line
  in `FAMILIES` gives a family its colour, how wide it is, how it leans or bends, and what is on it, as on the real one. Only the number
  of rounds is written on a tile, so that has to be enough to tell the gun: draw it large, and look at it beside the others.
- **The rounds on its tiles** are level between its lips at the point `round`, with one of a second kind at `second`: `models::still`
  takes both. Each kind of round has a `tile_round` as long as there is room in the magazines that it is for (4 pixels for 9 mm, 6 for
  those of a STANAG, 7 for larger ones and shells), and a `tile_end` as it is seen from the front, in drums.

To add one: a line in both scripts beside each other, its folder, its id in the `magazines` of its guns, a line in
`src/content/placeholders/magazines.rs` with the id of the usual one, its weight without rounds and its tiles, and a trader. That line
makes a thing for each round that the usual one is there with, called as that one but with the other name:
`g9_drum_magazine_hollow_point`. The one that another gun of the family comes with has a line with `of_a_gun`, and its things name their
round in full: `jukebox_magazine_8_6_blk_subsonic`. That gun names them in its `fed_by`, before the usual ones. Who has an enemy carry it can use those names too.

How they compare: a short one has some two thirds of the rounds, takes one tile and is quicker (`magazine_ms` 0.85, `raise_ms` 0.95).
A long one is a tile longer and slower (1.2 and 1.1). A drum takes four tiles or six, and is slow (from 1.7, and from 1.35).

### Prices and traders

Every weapon, item, magazine and kind of round has a `price`, what a new one costs: of rounds a
full tile of them, `stack`, and of a magazine one without rounds. A thing without one is an error.
A file without `model` is allowed, for loot that has none yet. It cannot be looked at closely.

A file in `traders` for each trader, with as many as a pack likes:

```json
{
  "id": "night_nurse",
  "call_sign": "NIGHT NURSE",
  "deals_in": "medicine",
  "place": 0,
  "charisma": 0,
  "says": ["Still bleeding? Good.", "It means you are alive."],
  "sells": {
    "0": ["core:bandage"],
    "5": ["core:medkit"]
  },
  "buys": ["medicine"],
  "asks": 100,
  "pays": 50
}
```

`buys` are `tags`: of what has one of them, or `"*"` for everything. `asks` and `pays` are percent of
what a thing is worth, from 100 up and below 100, so that nothing is gained by buying and selling
back. `place` is where on the list. `charisma` is what somebody needs before they deal with them at all, from 0,
which everybody has at the start, to 10. `sells` is what is for sale by the charisma that it takes, which cannot be
less than the trader's own. What is closed stays on their list and says what it takes, and the gunbench does not show it.
The usual magazine and rounds of a gun that somebody has already are never closed. Give the parts and the rounds that
a gun comes with no higher number than the gun: a test looks at that. A call sign has at most 12 letters, `deals_in` 15, and each line
of `says` 30. A trader that the game has no picture of gets a plain one.

The types to choose from on a trader's list follow from the same `tags`: `gun`, `ammo`, `magazine`,
`armour`, `medicine`, and `backpack` or `clothes` as GEAR. An `attachment` is listed by the place on a
gun that takes it, such as `sight` or `muzzle`, and one for a place that the game does not know is under
PARTS. Anything else is under OTHER.

### Optics

An attachment with a `dot` is a sight that one looks through:

```json
"dot": {
  "glass": [14, 19], "light": [255, 48, 28],
  "sets": [{"moa": 1, "ring": 68, "mark": "lines"}, {"moa": 1}]
}
```

- `glass` is how wide and high its glass is around the point `aim`, in voxels, and `light` a colour.
- `sets` are what the key for sights and the wheel go through, from the brightest to the dimmest. `moa` is how wide the dot is and `ring` how wide the
  ring around it, both in minutes of angle, `mark` is `lines`, `triangle` or `cross`, and `bright` goes
  from 0 to 1.
- `zoom`, such as `[1, 3, 6]`, makes it a scope: the key and the wheel go through the zooms, which get closer
  one by one, `sets` has one entry, and `moa` counts at the last zoom. Its details say how far it zooms.
- `"thermal": true` makes it show how warm things are, instead of light.
- `ranges_to_m`, such as `400`, lets a scope be set for distances from 50 m up to that one, in steps of 50 m.
  Without it, it stays at 50 m.
- `finds_range_to_m`, such as `600`, makes a scope measure how far off something is and set itself for that, four times a second. Further off, or
  at the sky, it shows `---` and stays as it was. It goes without `ranges_to_m`.
- A scope goes on a mount, not on the gun: the gun has the places `sight` and `scope`, and the mount brings the
  point `scope`.

**A second sight** sits at an angle beside the first one, and the gun is rolled over by 45 degrees for it. It says so in `canted`:

```json
"canted": {"raise_ms": 0.88, "aimed": 1.35}
```

- That is how long it takes to raise the gun to it, and how far off shots are, as parts of what the gun does without the parts at `sight`
  and `scope`. Whatever those change counts only for the first sight. The part's `changes` count for the gun as always.
- It can have a `dot` with one entry in `sets`, and no `zoom` or `ranges_to_m`: it is always set for 50 m.
- **A gun offers it with two things:** the place `canted` in its `places`, and a point `canted` in the middle of the top of a rail. Leave 6 voxels
  of rail ahead of that point and 6 behind it. The point can be on any piece. If it is only on a part, such as a cover or a mount at the side that carries a rail, the place
  is there with that part and goes with it, like `scope` with a mount.
- For irons there is also a point `canted_front` further ahead, on top of a rail of the same height, with 4 voxels either way. Every handguard that can be
  on the gun has its own. Without one there is no front, so do not offer irons there.
- The part has the points `canted`, where it is clamped on, and `aim_canted`, where one looks through it. That is as far to the right and up
  from the barrel as the first sight is above it: 18.4 voxels each way for one that is 26 above. With two pieces, `rear` has both, and `front` the point `front`.
- The test `a_second_sight_has_room_beside_everything_else` finds what goes through it or hides what one sees.

- **It needs something to aim with first**, `"needs": [["main_sight"]]`. So everything one aims with at `sight` or `scope`, irons too, has the tag
  `main_sight`. A bare mount has not.

**A magnifier** stands behind a holo or a dot and enlarges all of it. It says so in `magnifier`:

```json
"magnifier": {"zoom": 3.25, "view": 1.0, "raise_ms": 1.18, "aimed": 0.72}
```

- **`zoom`** is how much nearer things are, and `view` how much of the usual width one sees. `raise_ms` and `aimed` count only while it is up and
  one does not use the second sight. The part's `changes` count always.
- **It needs `[["tall_dot"]]`.** That is the tag of the sights whose window is 20 voxels above the rail. Behind a lower one it would hide the dot.
- **A gun offers it with two things:** the place `magnifier`, and a point `magnifier` on top of the rail, 28 voxels behind the point `sight`. The rail goes
  on for 12 voxels behind that. A part that carries a rail, such as a cover, can bring the point instead.
- **Its model has two pieces.** `mount` has the point `magnifier`, where it is clamped on, and `hinge`, around which it swings. The other piece has to be called
  `hinge`, and has the point `aim_magnifier` in the middle of the eyepiece.
- A second sight that would be in its way goes to the point `canted_front`.
- The test `a_magnifier_has_room_behind_the_sight_and_aside` finds what goes through it.

**Rails, slots and what moves on a part:**

- **`ID.rails.json` and `ID.slots.json`** are written by `art/models/rails.py PACK` off the voxels. Run it after any change to a model. The first has rows of
  teeth, the second rows of slots that a short rail is screwed to, Em-lock or Keymood (`art/models/ar15/slots.py`). The game does not read the second yet.
- **Short rails** (`art/models/rail_sections/make.py`) have a model for each side: `ID.vox` for below, `left/left.vox` and `right/right.vox`. The point `under`, `left`
  or `right` goes to the rear end of the first slot that they take, on the surface. `takes` in their `slots.json` is how many they cover.
- **A scope that zooms** has the pieces `body` and `zoom_ring`. The clip `zoom` turns the ring from the least to the most, and the point `zoom` is where a hand
  takes its lever.
- **Irons that fold** have the pieces `rear_leaf` on `rear` and `front_leaf` on `front`, and the clip `flip` lays them flat. Those of the SMG9 are in one, so both are on `body`.
  Irons lie flat while the eye is at another sight on the same gun: canted ones until it is rolled over to them, and those on top while it is rolled over to a
  sight at the side. With no second sight they stand.
- **What is clamped to a rail** reaches around its teeth: 3 voxels deep, 4 to 5 from the middle, and under them from 3. Its bars lie in the gaps, 2 to 4 voxels
  after the point and every 4 from there. So its point is on a tooth, a multiple of 4 from its rear end.
- **A grip below the barrel** has the point `fore`, where the left hand is. Beside the middle it is a grip that leans over, and in the middle the palm lies below it.
  A grip that no arm gets to is not held: the hand is then on the handguard, as it is without one, where no light, laser or rail is in its way.

### What a part needs, and what it cannot be with

Any attachment can say what has to be on the gun before it, and what cannot be there with it:

```json
"needs": [["core:shurfire_prong"], ["core:mk4_barrel", "core:faxxon_stub"]],
"not_with": ["core:feather_bolt", "light_bolt"]
```

- **`needs`** are lists, and of each one part has to be on the gun, at whatever place. Here it is the prong, and one of the
  two barrels.
- **`not_with`** are parts that cannot be on the gun at the same time. It counts both ways, so one of the two saying it is enough.
- An entry with a `:` is one part. Without, it is a tag, and means every part with that among its `tags` that goes on the gun.
- **Only for one gun:** the gun's own file can say more of a part, in `parts`. The Cheeky stock clamps right onto the HYNA, but on the SMG9:
  `"parts": {"core:cheeky_stock": {"needs": [["core:rear_rail"]]}}`.
- **A place that comes with a part is the same rule.** `scope` with a mount, or `muzzle` on a barrel, needs no
  entry: the game sees it in the points of the models.
- The game does the rest. It refuses and says what is missing or in the way, tells in which order to fit things, and takes
  off what cannot stay without another part, to lay it down beside it.
- Every gun has to be possible, as it comes, in the hands of others and in what they leave behind. What would need itself, or
  something that never goes on that gun, could never be fitted. `cargo test every_part_goes_on_every_gun` tries all of
  them.

### Recipes

A file in `recipes` for each thing that can be made at the workbench:

```json
{
  "id": "second_locker",
  "name": "Second locker",
  "says": "Somebody else's. Cut loose, and welded on to yours.",
  "place": 1,
  "after": "core:extra_shelf",
  "level": 5,
  "needs": [
    {"item": "core:scrap", "count": 8},
    {"item": "core:welding_rods", "count": 2}
  ],
  "gives": {"stash_rows": 20}
}
```

- **`needs`** are from one to five kinds of thing, each once, from 1 to 99 of it. Only what can be used up will do:
  not guns, magazines, rounds, armour, or things that hold others.
- **`level`** is the level of crafting, which is Intelligence, from 3 to 10.
- **`after`** is the recipe that has to be made before. Without it there is none.
- **`gives`** is one thing. `{"stash_rows": 20}` is how many rows of tiles the stash has then, in all: more
  than the 13 of the start and more than the recipe before, and at most 40. `"range"` opens the range in the
  Workshop, `"gunbench"` the gunbench and `"radio"` the market in the Terminal, and no recipe comes after those. Another kind of thing to make, such as an item, would be another name here.
- **`place`** is where on the list. A `name` has at most 15 letters, and `says` 80.
- **An id is kept in the save** once it is made, so it should not change.

### The range

`range/range.json` is what stands on the range. Distances are in metres, `away` from where one stands and `across` from the
middle, to the right:

- **`boards`** are plain ones, each with a sign by a wall that says how far away it is, by turns to the left and to the right.
- **`targets`** are shaped like people. `npc` is one of `npcs/target_*.json`, and `moves` makes it ride on a rail from `across` to
  `to` and back, at `speed` metres a second.
- **`air`** is like that of a map.

The lane is 310 metres long, and 6 wide to each side. **A target** is an npc that `extends` `core:target` and says what it `wears`. Its `name` is
what is told of a hit, so it is short. It has as much health as a player, and never comes to a raid.

### Papers

A thing that is held up and read when it is inspected. The item and its model are like any other. What is on it is in
`papers/papers.json`:

```json
{"item": "core:dam_blueprint", "picture": "dam_blueprint.png", "size": [288, 180], "lines": [
  {"hand": "chalk", "ink": [232, 196, 120], "at": [22, 66], "says": "MIND"}
]}
```

- **`says` can be changed freely**: nothing has to be made anew, and it is no part of what has to be equal to play together.
- `picture` is drawn pixel for pixel, at most 292 by 184. `size` is how large it is.
- `page_of` is only for a page: the map that it belongs to, such as `core:moor`. In the stash it says below a page how many
  of those of its map one has. A page is found on that map only, and its id begins with the map's.
- `hand` is a font beside the file: `print`, `pencil`, `ink`, `chalk`, `grease` or `pen`. `print`, `chalk` and `grease` have
  only capitals.
- `at` is the upper left corner of a line, which is 11 pixels high. `cargo test papers` tells what does not fit, or is over
  something else.
- The pictures come from `art/papers/make.py`, out of the ground plan of each level, and those of the pages from `pages.py`
  beside it. Do not add anything that would help a player.

### Gloves

An item with `"hands": "work_gloves"` is worn on the hands, which then look
like the ones in that folder of `arms/`. It has every pose that `bare_hands` has. Poses are only made
for one side, and mirrored where the other hand takes them.

An npc that `wears` gloves names them with `"part": "gloves"`. Its hands are at the points `hand` (at
the gun, or a fist) and `loose` or `support` (the left one, hanging or at the gun) of its rig.

### Looks

What the player can look like is in `looks/`, one file for each kind: `face`, `hair`, `shirt` and `pants`.
Each is a list, and the first one is what everybody begins with:

```json
{"looks": [
  {"id": "short_brown", "name": "Short, brown", "shows": ["short_hair"]},
  {"id": "short_grey", "name": "Short, grey", "shows": ["short_hair"], "colours": {"4a3626": "8a8884"}}
]}
```

- **`colours`** says what the colours of the models become. A face is on the head, the neck and bare hands,
  a shirt on the body above the belt and on the arms, also those one sees in a raid, and pants on
  everything from the belt down to the boots. So a shirt never changes the pants.
- **`shows`** is only for hair: the pieces of `player/player.rig.json` that are there, whose names end with
  `_hair`. What a helmet fills is left out of them.
- There is no field for a number, and any other field is an error: a look changes nothing but the look.
- A `name` has at most 16 letters. **An id is kept in the save**; if it is gone, the first look
  of that kind takes its place.

What is worn shows the piece of the player's rig that has the name of the item's folder, such as `helmet` or
`plate_carrier`. An item without one is not seen on the figure. The rig has the clips `hold`, with a gun, and
`stand`, without, and the points `hand`, `support` and `loose` like an npc. The others are for how friends are seen in a raid, and
`src/render/friend/pose.rs` puts them together: `upright`, `jog`, `sprint`, `crouched` and `creep` are for the legs, `ready`, `aimed`,
`lowered`, `raised`, `load`, `look`, `work`, `strike`, `mend` and `hurt` for the arms, and `prone`, `crawl`, `prone_work` and `die` for
all of the body.

### Armour

An item with `armour` covers a `limb`, unless it is a plate or a mask: `head`, `torso`, `arms` or `legs`. What covers arms or legs
covers both of them, and has one amount that hits on either wear. It ends at the elbows and above the knees: hits on the parts `forearm_`, `hand_`
and `shin_` of a model go past it. Such things go on the places `arms` and `legs` of a vest, and each is seen as two parts of the model of whoever wears
the vest, named like the item with `_left` and `_right`. Its `level` is what it stops: `I`, `IIA`,
`II`, `IIIA`, `III`, `III+` or `IV`. `lasts` is how many points it has, and a hit that would do 60 damage
takes 6 of them. See [GAME.md](GAME.md), "Rounds and armour", for how that meets `penetration`.

A mask is an item with the tag `mask`. It has its own place on a person, whatever the helmet, and `armour` without a `limb` as a plate has, or none if it
only is to be looked at. It stops what comes from the front and hits the head, before the helmet.

Goggles are an item with `night`, whose `phosphor` is the colour of their picture, and `tubes` how many they have: 1, 2 or 4. What it `shows` is `light` if
it is left out, or `warmth`, or `outlines`. They go to the place `goggles` of a helmet, which
lists those that it takes as below. On a person goggles and masks are a part of the model with the name of the item, and goggles turn about their joint when they
are flipped up.

```json
"night": {"phosphor": [70, 255, 96], "tubes": 2}
```

What carries plates has the `places` `front` and `back`, with the plates that go there, and in
`comes_with` those that are in it when it is new:

```json
"places": {"front": ["core:level_iii_plate"], "back": ["core:level_iii_plate"]},
"comes_with": {"front": "core:level_iii_plate"}
```

An npc can wear used armour: `"left": 40` is 40 percent of it, with the plates in it.

A gun lists the `places` it has for attachments, with what fits each, and in `comes_with` what
is fitted at first. The attachment says what it multiplies in `changes`, such as
`{"shell_ms": 0.65}`. `slide_ms` is how long the slide or bolt of an empty gun takes to go home. In `recoil`, `jump` and `push` are only what is seen of the gun: how far
it tips up and comes back.

**What a gun comes with is made of items too**, so that it can be taken off, sold and replaced. Such
an item has no model of its own but says which piece of the gun's it is:

```json
"part_of": {"gun": "core:smg9", "piece": "barrel"}
```

- `needs` names the places without which the gun cannot be fired. It has to come with something at
  each. While one is empty, the gun lies on red.
- `without` says what changes while a place is empty, with the fields of an item's `changes`: without its
  stock the SMG9 is raised faster and kicks much more.
- An empty place shows nothing, even if the gun's model has a piece of that name.
- A place whose point is on another place's piece, as the muzzle is on the barrel, is only there
  with something on that one. What is on it comes off with it, and stays if the other is only replaced.
- **A place can come with a part.** The gun lists it in `places`, but has no point of that name. It is there while
  a part that has the point is on, and only then: `choke` with a barrel that has threads, `sight` with a rail,
  `left` and `under` with a slotted pump. Parts at several places can bring the same one: on a K47 a cover with a rail and a mount
  at the side both bring `sight`, and `not_with` keeps them from being there together. In the stash, places that are not there yet have a faint mark once what they wait for is pointed at.
- **What a place is called on the screen** is in `src/menus/places.rs`, once for cards, windows and messages: `under` is the
  Lower rail, `rail` the Sight rail, `canted` the Canted sight. A new place with a plain name needs nothing there.
- `"more_shells": 2` makes a tube hold two more. No tube holds more than 8. Shells that a shorter tube has no room for
  are given back.
- `"longer": 1` makes the gun take one more tile while the part is on it. There has to be room for that.
- In `changes`, `pattern` is how wide shot spreads, and `flat` how much wider than high: at 4 it is twice as wide and half
  as high. Neither does anything to a single bullet.
- **A sight can be two pieces:** a rig with `rear`, which has the points `sight` and `aim`, and `front`. The front
  goes to the point furthest ahead whose name begins with `front_on_`, such as `front_on_barrel` or
  `front_on_handguard`. Parts bring those points, as they do `left` or `muzzle`.
- **A gun with a `selector`** can have a piece and a clip of that name: at second N the lever is where it
  belongs in the Nth position, counted from 0.
- **A trigger that each shot pushes forward again** has `"again": {"rate": 0.8, "recoil": 1.3, "hip": 1.3, "aimed": 1.8}`.
  Held on `semi`, it goes on firing, at this part of the gun's rate, which is never more than 1. The others are what
  it multiplies from the second shot of a pull on. Other modes stay as they are.
- **A stock that folds** has `"folds": {"ms": 1100, "longer": -1, "changes": {"recoil": 1.6}}`: how long it takes,
  how many tiles longer the gun gets with the stock set the other way than it comes, and what that changes on
  top of the part's own `changes`. Guns come with the SMG9's stock open and the ADD's folded, so for the
  ADD `longer` is 1. Every gun it fits needs a clip `fold` in its rig, from the way it comes to the other one.
- The gun's own `price` and weight are those of what is left without these parts.

**Hands find their places by names.** The right one is at the point `grip`, and the left one at `support`,
or around the right one if that is near. To reload, the left one takes the piece `magazine` by its lower
end, and closes the gun from above at `slide`, `charging_handle` or `bolt`, whichever there is first.
A charging handle of which most is hidden has a point `pull`, where the hand takes it.
Shells go in under the `port`.

**A gun that is pumped** has a piece `pump` with the point `support` on it, so that the left hand goes
with it. Its rig has the clips `pump`, played while it is worked, `fire_pump`, a shot on `pump` that moves only
the trigger, and `close`, in which the bolt of an empty gun on `semi` goes home while the pump
stays still. `fire` and `fire_last` are shots on `semi`. It also needs the sounds `slide_back` and
`slide_forward` for that bolt.

**A gun whose bolt is worked by hand** has a piece `bolt` with a point `bolt_knob` on it, where the right hand goes
after each shot. Its rig has a clip `work_bolt`: up, back, forward, down. Its marker `back` is when the bolt is all the way back and
the case flies out. The bolt stays closed in `fire`, and there is no `fire_last`.

Angles are in degrees. `held` and `eye` are metres seen from the eye: right, up, back.

## Rules

- **The core game is a pack like any other.** If it needs something a pack cannot do, the
  format is extended, never bypassed.
- **Ids carry their pack:** `core:g9`. A pack can add things, replace one, or build on
  one with `extends`. Packs load in dependency order.
- **Only build on something meant for it.** Shared bases are marked `"abstract": true` and
  never appear in the game. In Dungeon and Friends goblins extended the bandit, so every
  change to the bandit changed goblins too.
- **Shotguns share an abstract base**, `core:shotgun_base`, so a new one states only its
  differences. The `ammo` holds the damage, not the gun. The four rifles do the same with `core:rifle_base`, which
  has all their places: what is added there goes on every one of them.
- **No made-up scores for the radar diagram.** The game works them out from the real numbers.
- **Weapons, items, magazines and rounds have a `description`**, one or two short sentences that the
  details of a thing end with. Up to about 90 letters fit.
- **Paths stay inside the pack**, relative to the file, or `pack:path` for another pack.
  Never `..`.
- **Data chooses and tunes; code acts.** An `npc` picks behaviours by name ("ambush from
  vents") and sets their numbers. A new kind of behaviour is code. There is no scripting.
- **Checked when loaded:** unknown fields, missing files and impossible numbers are errors
  that name the file and field. `backup content` checks packs without starting the game.
- **Sounds go by their names.** A gun's are in its `sounds` folder: `fire`, `fire_last`, `dry_fire`,
  `trigger`, `draw`, `look_over`, `magazine_out`, `magazine_in`, `slide_back`, `slide_forward`,
  `shell_in`, `pump`, `selector`, and `fire_far` for how a shot sounds from hundreds of metres off: with it an enemy's gun is
  heard up to 1.5 km away, as late as sound takes. With a number at the end, `fire_1.wav` and `fire_2.wav` take turns.
  One that is left out is silent. One that comes from somewhere is mixed to mono. Steps and cases
  are in the pack's own `sounds`, those of all guns' echoes in `sounds/echo`, four of each, and every `.ogg`
  in `music` is played in the menus. An npc's are `breathe`, `notice`, `wind_up`, `swing`, `hit`, `hurt`,
  `clank`, `flesh`, `die`, and `heave` and `grunt` for when it is badly hurt; without those two it has the
  ones in `sounds/injuries`, which are the player's. It can have a `step` of its own as well, and
  `gear`, which is heard with every step: what hangs on it. A welder has `light`, `roar`, `burn` and `weak` for
  its fire and its bottle, one that charges `brace` and `crash`, one that quakes `brace`,
  `quake`, `shaken` for whoever it hits, `rear` and `stamp`, `leak` for when its coils break and `leaking` from then on, and one with a gun in its model `spin_up` and
  `fire`. The core pack's are made by `art/sounds/source/make.py`.
- **Changes show without a restart** in development, between raids.

**JSON rather than YAML:** Dungeon and Friends and VoxEd already use it, and a schema for
each kind, generated from the Rust types, gives completion and errors in the editor. A
`"_"` field holds comments, as before.

Packs are untrusted files: sizes are limited, and nothing in them is run.
