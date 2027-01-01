# Backup

The name is the feeling: you are alone, and backup may or may not be coming. Numbers here
are starting points to tune.

## In one paragraph

You go down into a dead factory with what you chose to bring. Things come in waves.
After each wave the way out opens for a short while: leave with what you found, or stay
for the next wave, where both the danger and the loot are better. Die, and everything
you carried is gone. What you bring home goes in your stash, and later your workshop.

## Why it is tense

The tension is one repeated question: **leave now, or one more wave?** Everything else
exists to make that hard to answer.

- **You can lose things.** Gear carried in is lost on death, unless insurance finds it.
  The stash is always safe.
- **You are alone.** A radio voice says backup is on its way. It never says when. In
  multiplayer, backup can be a friend.
- **You never have enough.** Ammunition is counted in magazines, not in a total.
- **You are not told much.** There is no crosshair, ammo counter or enemy marker.
- **You hear it first.** Fog hides things well past the point where you can hear them.
- **Everything takes time.** Reloading, healing and searching all leave you exposed.

## A raid

1. **Prepare.** Pick weapon, magazines, medicine and backpack from the stash. Whoever has no gun that
   fires, and cannot pay for the cheapest one, is given what everybody starts with: a G9, two magazines
   and a small vest with two pockets. So there is always a next raid. It is given once for each raid, or it could be
   sold again and again.
2. **Wave.** Enemies enter from vents, shutters and drains. It ends when all are dead.
3. **Lull, about 45 seconds.** The extraction lift is powered. Search bodies and
   crates, heal, repack magazines, or stand in the lift for 8 seconds to leave.
4. **Lift closes.** The next wave starts. Every third wave is a hard one, with something
   big in it and better crates after.
5. **Out, or dead.** A short report: waves, kills, what was kept or lost.

```mermaid
stateDiagram-v2
  [*] --> Prepare
  Prepare --> Wave: go down
  Wave --> Lull: all enemies dead
  Lull --> Wave: lift closes, harder wave
  Lull --> Out: 8 seconds in the lift
  Wave --> Dead: killed
  Lull --> Dead: bled out, or shot by a rival
  Out --> Prepare: keep everything
  Dead --> Prepare: keep the secured container, insurance may return some
```

A wave should take one to three minutes. There are ten and then the flood; most runs should end by wave 6
to 10.

## Feel

- **Heavy, not slow.** A little weight in starting and stopping. Sprinting is loud,
  lowers the gun and lasts nine seconds, longer with Stamina; a click or R brings the gun up again first. A jump gets you
  onto a crate a metre high, and shots from the air go wide. Steps half a metre high are simply walked up and down. Control crouches and Z lies down: lower is slower, quieter,
  steadier to shoot from, and harder to see and to hit. Hold Q or E to lean: shots come from the leaned eye, and walls stop you. No double jump, no sliding.
- **Guns kick and punish spraying.** Past close range you must aim down the sights: iron
  ones, or a red dot if you have found and fitted one. Recoil climbs and must be pulled down by hand.
- **Magazines are objects.** Reloading swaps one; a half-empty one goes back in the
  pocket half empty. Hold R to check it: the answer is "about half", not "14". Control and R
  counts them, "14 of 15", and takes half as long again. Control and T turns the port up, draws
  the slide or the bolt back halfway and names the round in the chamber, which matters once
  magazines are mixed. Control does not make one crouch then. Any of these looks follows
  another at once, and is broken off like the next one.
  T looks the gun over, one side and then the other. A long one changes hands on the way, so
  that the hand at the grip is always on its own side, and back again; a pistol stays in the
  right one. Aiming or firing breaks off either one
  smoothly, and a shot waits until the gun is back in line. B turns the selector to its next position: the
  gun comes up a little, and the thumb pushes the lever. On safe the trigger only clicks. Each
  gun has the ones that the real one has, safe included, and a new one begins in the first that fires.
  Each gun keeps its position and how its sight is set from raid to raid, but one that was left on safe
  begins ready to fire.
- **A double tap trigger, the DTT, turns semi into something in between.** Each shot kicks the trigger forward
  again, so whoever keeps pulling fires on, a fifth slower than the gun can, with 30% more kick and shots that
  stray 80% further at the eye. The first shot of a pull is as good as ever, and letting go stops it at once. Turning
  the selector, reloading, looking at the gun or changing it ends it too, until the next pull. There is one for each gun
  that takes one, since the real ones do not fit each other's: the DTT AR15 for the four rifles that share their
  parts, the DTT G9 (cheap and rough), the DTT SMG9 (dear and smooth), the DTT Mk7 and the DTT HYNA, which needs the Second cut bolt.
  The numbers above are the DTT AR15's. Raiders carry one now and then. Which real guns take one is in
  [research/2026-12-28-double-tap-triggers.md](research/2026-12-28-double-tap-triggers.md).
- **The Breaker's hammer is only swung** (asked for, since 0.8.0). He always leaves it, no trader sells it, and it is
  worth 6800. It is carried like a gun, weighs 8.6 kg and takes 5 x 2 tiles. The fire key swings it, and so does V: back over
  the right shoulder, down across the view, and a moment until it is up again, 1.6 seconds in all, of which it lands
  after 0.8. It reaches 2 metres, does 110 to a torso and pushes hard enough that everybody but a boss staggers. Each
  swing costs a third of one's breath, and without that it takes half as long again and does half as much. There is
  nothing to load, aim or fit to it.
- **V strikes with the gun in hand**, whichever it is, also an empty one or one with its stock folded. It is
  for whoever is too close to shoot: it reaches 1.3 metres from the eye and lands after half its time, 0.45
  seconds for a light gun and 0.6 for a heavy one. It does 25 to 31 by weight, a tenth more to a head, and
  so it takes two on a bare head, three or four on a bare chest and four or five on a plated one. Armour stops 40 percent of a
  blow and wears by a fifth of it. Whoever is hit staggers for half a second, shoots
  badly for 1.7 in all, and does not stagger again before that is over; bosses take no notice. Each costs a sixth of
  one's breath, a heavy gun more, and without breath it takes half as long again and does half as much.
  It breaks off aiming, looks and reloads, and waits for a shotgun to be pumped. It works
  on stairs, in a crouch and in a jump, but not while lying down ("Not while lying down"). A swing is heard
  as far as a step in a crouch, and a hit as far as somebody running, which is little beside a shot.
- **Guns need room.** Close to a wall, a tree or the floor the gun is pulled in and its muzzle goes
  up, just as far as it has to, so that it never goes through anything. A long one needs more
  room. Until it is down again it cannot be aimed or fired ("Too close"), and its torch and laser
  point where it does. A reload at a wall works as anywhere else.
- **Changing guns takes about a second:** quicker than a reload, but never instant. A pistol comes
  out faster than a shotgun, and changing your mind halfway brings the first one back.
- **The gun never refuses in silence.** If nothing happens, a word in the corner says why:
  "Empty", "No spare magazine".
- **Short, lethal fights.** Two or three good hits kill you or most of them.
- **Enemies are readable.** Each has its own silhouette, sound and wind-up.

### Death and insurance

- **Dying takes everything carried**, except what is in the secured container. So do giving up, which asks first, and
  closing the window. For whoever has signed in so does a crash, as nobody can tell that from closing the game by
  force: the raid is lost the next time that the game is opened. Insurance is not built yet.
- **Secured containers** are worn items that are never lost, and neither is what is inside.
  Everyone starts with the smallest; bigger ones are rare finds or expensive. MAGPIE sells the Tin and the
  Lockbox, and the Strongbox is only found, in the lockers of the police station. Whoever closes the game by
  force in a raid alone keeps what was in it when the raid began.

  | Container | Slots |
  | --- | --- |
  | Tin | 2 |
  | Lockbox | 4 |
  | Strongbox | 6 |

- **They hold small things only:** medicine, rounds, loot, a sight. No guns, armour, loaded
  magazines or other containers, so they soften a death without making it free.
- **They can be filled during a raid.** That it takes a few seconds with both hands busy is not built yet.
  Rounds in it are not loaded from, as they are not at hand.
  Teammates cannot open yours.
- **Insurance** is bought per item before a raid, for a share of its price. If you die,
  insured items may come back to the stash after the next raid or two.
- **It is not certain.** The deeper the wave you died on, the less is recovered. Used
  ammunition, medicine and anything found during the raid cannot be insured.
- **The fee is spent either way**, so insuring everything every time loses money.

### Modes

| Mode | Who is in there | What it is |
| --- | --- | --- |
| **The Tunnels** | You, or your Org, against the factory | PvE. Can be played alone |
| **The Arena** | Rival players and Orgs, with the factory against all of them | PvP with AI |

Both have the same raid: waves, a lull, the lift, and losing what you carry.

### Orgs

- **An Org is a group players create**, with a name and a short tag. Its members play
  together; everyone else in The Arena is a rival.
- **No marks through walls, not even for members.** They wear their Org's armband, so
  look before you shoot: members can hurt each other.
- **Going in as a party** needs no Org at first (decided): friends find each other through Messages. Orgs come
  later, and what they are needed for is decided then.

### Multiplayer (by v1)

The two modes and Orgs are decided. The rest, here and in the details above, is a proposal.

- **Two stashes** (0.6.1): whoever has signed in has theirs at the server, and begins there like everybody. Whoever plays without
  signing in has one of their own on the computer, and neither ever touches the other. In files these are `online/stash2.json`,
  which is only what was seen last, and `stash2.json`. Up to 0.6.2 both were called `stash.json`. That is read once if there is
  no newer one, and stays as it is, as those games would throw away what is in bags. Whoever opens an older game finds
  there what they had before. A game does not begin with a file from a later version, and does not touch it.
- **At home the server decides** what is bought, sold, made, moved and thrown away, and what a raid is begun with. The game does it
  at once and asks for it (`src/online/post.rs`), and both do it with the same functions (`src/trade`). If the server says
  otherwise, what one has is put right, and that is said. Each question has an id and is done once, however often it is asked.
- **Without a connection** nothing can be bought, sold or made there, and no raid begins. A raid that has begun goes on.
- **No player ever hosts a raid with others** (decided). A raid alone in The Tunnels runs on your
  own machine.
- **The Tunnels takes up to 4 players, The Arena up to 8.**
- **Joining late is how backup arrives.** A member who joins during a raid comes down in
  the lift at the next lull. The title keeps its promise, sometimes.
- **One lift, several rivals.** Every lull draws everybody to the same place. That is
  The Arena's version of "one more wave?".
- **One stash for everything**, so what you earn in The Tunnels can be risked in The Arena.
- **Losing the connection during a raid alone** does not end it.
- **As many enemies as for one** (decided), however many go in together, and not more loot.

**A party in The Tunnels**, as the rules have it now (`crates/backup-sim/src/party`). Decided are the friendly fire, that
the waves are not larger, and that a dead friend can be searched. The rest is a proposal:

- **Up to four begin beside each other**, each with a number that they keep. Whoever is alone has the same raid as ever.
- **Those who come are shared out:** each comes for another player in turn, and appears out of sight of everybody. The dead have
  no share. The waves themselves are as large as for one.
- **An enemy goes for whoever it notices first**, and of two for the nearer one. In a fight it stays with them, unless
  another player hits it, is half as far away, or is in sight when the first is not. If they die or leave it goes for the next.
- **Hunters follow the newest footprints** that they find, whose ever they are.
- **Shots hurt friends** and whoever is in between, and flames everybody in them. Blows and charges, also those of players with
  their guns, only hurt whom they are for. A shot at another enemy never hits a player, as before.
- **The kills of all count for a wave**, and the experience is for whoever made them.
- **Everybody leaves alone.** A way out that somebody has taken stays open for the others for as long as it would have.
- **Whoever is dead stays dead**, and the raid is over when all are dead or out.
- **Whoever loses the connection** goes on for a quarter of a second as before, and then stands there, looking the same way. They can be
  hurt meanwhile, or pulling the plug would be a way out of every fight. The game finds back into the same raid by itself, also
  after it was closed and opened again, for as long as the raid lasts. If nobody who is alive is connected for three
  minutes, all of them have given up. No raid lasts longer than two hours.
- **Friends can squeeze past each other**, so that nobody blocks a door.
- **Nothing marks a friend** (decided): no name above them, neither from near nor when they are dead, and no arrow, outline, dot
  or colour. They are told apart by their looks and gear.
- **Friends are seen as they are:** with the looks and the gear of the character page, walking, crouching, lying down, leaning, aiming
  and reloading. Their shots, steps and torches are where they are. Of several torches of others only the nearest one lights anything up.
- **A dead friend can be searched** (decided) for everything that they had with them. What they wore is seen at once, and what was
  packed is found thing by thing, as on any body. Whatever is taken off them is gone from their body.
- **Everything is there once.** Bodies, cars and what lies on the floor are the same for all: whoever takes a thing first has it,
  and the others see it go. Two can go through the same thing at a time, and then both see what either of them finds.
- **Whoever dies while searching** leaves all of it on their body, with what they had just taken. Whoever gives up loses what they
  have with them for everybody, and what they had put down stays there.
- **One has to stay beside what one goes through:** 2 m further on it is closed.

**How a party goes there and comes back** (a proposal, `src/online/live` and `src/menus/together.rs`):

- **Play is the way in**, alone and with others, decided. In a party, the lounge says who comes and who is ready, and its Ready is the one
  of the party, as in the messages. Whoever leads chooses the map by going to its lounge, and that of the others follows.
  To go alone, one leaves the party. One in which nobody else is yet does not count.
- **It begins by itself** for everybody once all are ready, wherever they are in the menus, with what they wear and have packed. From that
  moment only the page of the map is seen, which says what is waited for, and Escape stays here. Who has
  loaded sees for whom they are waiting, and Escape stays at home. All have 30 seconds to come, or nobody goes, and
  then 45 seconds to load. After that the others begin, and whoever is late comes into it when they have loaded.
- **The raid goes on at the server.** The games only say which keys are held and where somebody looks. One's own steps and shots are seen
  at once all the same. Everything else is seen about a tenth of a second late, so that it moves evenly.
  Shots and blows hit enemies where whoever aims sees them, up to 0.3 seconds back, and that is seen at once.
  Whether it was the end of somebody, the server says a moment later. Friends are hit where they are.
- **Nothing stops** while somebody looks at the menu or the inventory.
- **What comes of it** is settled for each as soon as they are out. Whoever leaves through a way out has their things and
  experience at home while the others still fight. The dead, and those who give up, can go back to the lounge at once. They can
  only be ready for the next raid when they are out of this one.
- **Nobody loses anything if the server stops.** The raid is over then, and everything is as it was before it.
- **Things are there once** for all of them, see below. The server has them, and what a game shows is only a copy: whoever is
  the first to take something has it, and it goes back to where it was for the other one.

### Messages

Decided. **Messages** is a button in the bottom right corner of the lounge and of every menu, but not of a raid. A red
circle on it means that there is a new notification, until that has been looked at. A click opens a
dialogue on top of the page, which is darker meanwhile and hears of nothing. Escape, a click beside it or the button closes it, and
the page is as it was. `--messages` starts the game with it open.

- **A name** is chosen the first time, for good: 3 to 16 letters, digits, `_` or `-`. No two differ only in small and
  large letters.
- **Friends** says who is online and whether they are in the lounge, which stands for any menu, or in a raid. **Add** lists
  everybody who is online, to scroll through or to search by typing a part of the name. A right click, or an ordinary
  one, on somebody offers "Add friend" and "Block", and on a friend "Invite to party" and "Remove".
- **Notifications (2)** counts those that wait for an answer: somebody would like to be a friend, or asks one to a party.
  Both have Accept and Deny. That somebody has accepted is told too. An invitation counts for ten minutes. Whoever
  was denied is not told, and asking again does nothing for a day.
- **The party** stands at the top: up to four, and who is ready. The first one leads, and a click on the map goes on to the next one.
  After that everybody has to say anew that they are ready, and is told so on every page. The raid begins when all are, and are connected. Whoever
  loses the connection keeps their place for two minutes, and gets everything back by themselves.
- **Hidden** makes one look offline to everybody but the own party. **Blocked** people and whoever blocked them do not find each other;
  they have a folder of their own, to unblock them.
- Without a server, as in the demo, there is no button.

### Inventory

Decided: a tile grid, like Tarkov's. Everything takes up a rectangle of tiles, and packing well is
part of the game. The sizes and the rest are a proposal.

| Thing | Tiles (wide x high) |
| --- | --- |
| Bandage, pistol magazine, stack of rounds | 1 x 1 |
| SMG9 magazine, Saba magazine, STANAG magazine, splint | 1 x 2 |
| Medkit, helmet | 2 x 2 |
| G9 | 2 x 1 |
| SMG9 | 4 x 2, or 3 x 2 with its stock folded. A long barrel adds 1 |
| Canis | 4 x 2 |
| Saba, HYNA | 5 x 2, or 4 x 2 with the stock folded |
| ADD | 5 x 2, or 6 x 2 with its stock opened over the barrel. It comes folded |
| Bernard, other rifles | 5 x 2 |

- **The same grid everywhere:** stash, backpack, vest, secured container, crates and bodies.
- **Drag to move, R to turn** a thing on its side. Tiles show green where it fits and red where not.
- **Secured containers** of 2, 4 and 6 slots are 1 x 2, 2 x 2 and 3 x 2 tiles, so shape matters too.
- **Worn things have their own places**, not tiles, and they lie as on the sheet of a character: the head on top with the face
  beside it, the vest below the head, the bag on its one side, the secured container and the gloves on the other, and the two
  guns below. To the right of them is what one carries: the pockets of the vest on top, and the bag below them.
- **Rounds stack.** Magazines do not, because each remembers what is in it. On a stack is one round on its
  side, and below it the calibre, and then the kind in at most three letters with how many there are: "762x39"
  and "AP 40". Ordinary ones only have the number. These letters are smaller than all others, so the last step
  to the screen writes them at the resolution of the window (`src/render/shaders/labels.rs`). A magazine only
  has the number of its rounds. No colours stand for kinds: they had to be learnt by heart, and distracted.
  The line at the foot of a magazine says how full it is. What a tile shows is a still picture; the model is
  for looking at closely.
- **Magazines are filled and emptied by hand**, with a right click or by dropping loose rounds on
  one. At home that is done at once. In a raid it goes round by round, about three in a second in
  and five out, one can hear it, and any click ends it.
- **A gun's magazine has a place on the gun**, decided, like any part, with the number of rounds left
  on it. It is dragged in, swapped and taken out, at home and in a raid, and a reload swaps it with
  one from the backpack. **By hand it takes as long as in a reload**, decided, unless one is at
  home, and any click ends it. A raid begins with what is in the gun, and without a magazine or with an
  empty one the lounge says that it is not loaded. On the way out, the round that was ready to fire
  goes back on top of the magazine, or stays in the chamber if that is full.
- **A tube is filled and emptied like a magazine**, by the right click on its gun, and keeps what is in it. A new
  shotgun comes full.
- **The chamber has its own entries in that list**: "Clear the chamber" gives its round back, and "Chamber" puts one
  round in, so a full magazine and one more are possible. A gun that was cleared stays so until its owner works it or
  reloads. In a raid either takes about a second, and any click ends it.
- **"Unload" on a gun** takes its magazine out, with the rounds still in it, and then the round out of its chamber. In a
  raid that takes as long as both by themselves. Without room for all of it, the gun stays as it was.
- **Parts change a gun's size**, and so does folding the stock, decided. Folding is free and can be
  done anywhere, also in a raid: with Control and F for the gun in the hands, and with a right click
  in the stash and the backpack. It only unfolds where there is room for it. A gun stays as it was left.
- **Folded, a gun is quicker to raise and kicks much more.** It can still be fired.
- **Tiles and weight both limit you.** Tiles decide what fits, weight how fast and loud you are.
- **In a raid** the grid opens without pausing, and found things are searched one by one.
- **What you put down lies there**, decided: as its own model with the parts that are on it, as large
  as it is, beside whatever lies there already, and on stairs and slopes too. Look at it from near and
  press the key for searching to get at it. Of very many things the newest 96 are seen, and up to 40 that
  look different; the others are still there.
- **What you leave behind is lost**, decided. Within 15 m of you, or of a friend, it stays for the whole raid. If you
  are further away for three minutes on end it is gone, and it does not come back to the stash. Coming
  near before that starts the time anew. Cars and crates keep what is in them.
- **Bodies do not lie there for ever**, decided. Once everybody is further than 15 m from one and nobody could see it, it is gone after two
  minutes if somebody has gone through its things, and after five if nobody has. A boss and their guards lie there for ten. Coming near starts the
  time anew. If a wave has no place left for somebody new, they take that of a body that was searched, and otherwise of the oldest one that
  has lain there for a minute.
- **Shift and click** moves a thing to the other side at once, in the stash and in a raid. **Right
  click** lists what can be done with it: use it, put it on, put it down, fit it to a gun.
- **A gun you find can be used at once**, with whatever its owner left in it, and so can its
  magazines. What is fitted to a gun can be changed in a raid too.
- **The stash is 10 tiles wide and 13 high, and can be made higher** at the workbench. The screen
  shows 13 rows. The wheel, W and S or the arrows, Page Up and Page Down, and the bar beside it go through
  the rest, and so does holding a dragged thing over the upper or lower edge. Everything keeps its place.
- **Tab** opens what you carry, in a raid too. Medicine is used from there: a bandage gives back a
  little, a medkit much more and mends broken limbs. The gun is down meanwhile.
- **Throw away** is in the list of the right click, at home only. It asks once more, because nothing
  comes back from there.
- Still to come: sort, in the stash only.

The rules (what fits where) are in `backup-sim`.

### Rounds and armour

Decided: several kinds of round, as in Tarkov, with penetration and speed. The kinds and
numbers are a proposal. Armour decides which one wants.

| Round | Damage | Penetration | Speed, m/s | For |
| --- | --- | --- | --- | --- |
| 00 buck | 9 x 16 | 12 | 400 | The all-rounder |
| No. 4 buck | 27 x 6 | 6 | 405 | Bare skin; wide |
| Slug | 95 | 26 | 475 | One hit; kicks more |
| Flechette | 18 x 7 | 28 | 410 | Through soft armour |
| 9 mm ball | 40 | 20 | 360 | The usual one |
| 9 mm hollow point | 55 | 7 | 350 | Bare skin |
| 9 mm armour piercing | 34 | 28 | 440 | Through soft armour |
| 9 mm subsonic | 36 | 14 | 300 | Quiet |
| 9 mm WL | 70 | 5 | 410 | Wild Load (asked for): bare skin, and nothing else |
| 9 mm Solenya | 38 | 33 | 460 | Through a level III plate. BABUSHKA has it |
| 9 mm Solenya light | 34 | 39 | 600 | The same, and nearly through III+. Kicks more |
| 5.56 ball | 50 | 29 | 910 | The usual one. A level III plate stops it |
| 5.56 green tip | 44 | 37 | 900 | Through a level III plate |
| 5.56 armour piercing | 38 | 49 | 955 | Through all but level IV |
| 5.56 open tip | 66 | 27 | 790 | Bare skin, kicks a little more |
| .300 Blackout ball | 60 | 28 | 665 | Hits harder than 5.56, kicks more, and loses little in a short barrel |
| .300 Blackout copper | 55 | 34 | 715 | Through a level III plate |
| .300 Blackout subsonic | 50 | 18 | 308 | Quiet, and still hits |
| 6.8 Spicy ball | 72 | 34 | 838 | Less pressure. Through a level III plate, and heavy |
| 6.8 Spicy hybrid | 78 | 44 | 945 | All of the pressure: flat, far, and through most armour. Kicks |
| 7.62 NATO ball | 74 | 28 | 838 | The usual one for long rifles. A level III plate stops it |
| 7.62 NATO match | 88 | 27 | 770 | The most damage of all rifle rounds, on those without a plate |
| 7.62 NATO armour piercing | 64 | 53 | 912 | The only one that gets through level IV, and only from a long barrel close by |
| 7.62 NATO subsonic | 62 | 17 | 320 | Quiet. Falls 4 m in 300 m |
| 9x39 ball | 70 | 28 | 290 | Quiet from every gun, and through soft armour. Falls fast |
| 9x39 heavy ball | 80 | 21 | 290 | Quiet. Bare skin, kicks a little more |
| 9x39 sniper | 68 | 36 | 290 | Quiet, and through a level III plate |
| 9x39 armour piercing | 60 | 45 | 290 | Quiet, and through all but level IV |
| 9x39 hardened | 66 | 49 | 290 | The same, and hits harder. Only found, not sold |
| 7.62x39 ball | 69 | 29 | 718 | Hits harder than 5.56 and drops sooner. Does not fit the guns of 7.62 NATO, nor the other way round |
| 7.62x39 armour piercing | 62 | 45 | 718 | Through all but level IV |
| 7.62x39 hardened | 67 | 49 | 718 | The same, and hits harder |
| 7.62x39 hollow point | 86 | 18 | 710 | Bare skin |
| 7.62x39 subsonic | 66 | 24 | 300 | Quiet with a silencer, and through soft armour |
| 5.45x39 ball | 53 | 29 | 880 | Hardly kicks. A level III plate stops it |
| 5.45x39 armour piercing | 45 | 44 | 890 | Through all but level IV |
| 5.45x39 hardened | 50 | 49 | 840 | The same, and hits harder |
| 5.45x39 hollow point | 70 | 18 | 875 | Bare skin |
| 5.45x39 subsonic | 50 | 18 | 303 | Quiet with a silencer |
| 8.6 BLK subsonic | 72 | 20 | 320 | Quiet, and hits hardest of all that are |
| 8.6 BLK copper | 80 | 33 | 600 | Through a level III plate, loud, and it kicks |

- **Armour goes by the levels of real plates**, decided. It stops everything up to its level. What
  penetrates more goes through and loses a fifth on the way.
- **Every hit wears it by a tenth of the damage it would have done**, decided: 60 damage takes 6
  points, 40 takes 4. That is so whether the round goes through or not. At nothing it is broken.
- **Plates only cover the side they are on**, front or back, and what is behind them, such as soft
  armour, is hit by what comes through. What is left stays with each plate, also at home, and used armour is
  worth less.
- **Bullets travel and fall**, decided. They take a few steps to cross a room, and fall as real ones
  do. Rifle rounds get slower in the air, as real ones do. Past 50 m they do less damage and get through less. The sights are set for 50 m: nearer than that a shot lands up to
  a few centimetres high, farther away low. At 100 m .300 Blackout ball is 6 cm low, the subsonic
  kind 26 cm. Indoors nobody notices, across the Forest and the Dam one does, and on the Moor
  one sets the scope for it (see Optics). The details of a
  round say how far it drops at 100 m, and for rifles also at 300 and 500 m. What enemies shoot does not fall: whether they hit is a
  matter of chance.
- **The gun matters too.** A long pipe throws a round faster and so through more, a stub pipe
  slower. What is slower than sound is much quieter. A shot is heard 36 m off, a subsonic one 14,
  with a silencer 13, and both together 5. A shotgun with its own silencer is heard 18 m off. A silencer also makes it hard to
  say where a shot came from: hunters and snipers guess the place three times less exactly, whoever fired it. Whoever is
  hit knows of it all the same.
- **Tracers** (5.56 and 7.62 NATO) are the only shots that one sees on their way: a line that everybody sees, lights 5 m from
  the muzzle, falls as the bullet does and burns out after 800 or 900 m. They do a little less than ball.
  Whoever a tracer flies past within 12 m, in sight of it, knows exactly where it came from, however quiet the shot was.
  Hunters have them too, on top of every two of ball, and what they did not fire is in their gun.
- **Rounds can be mixed**, decided, in magazines and in tubes, as long as they are of one calibre. The last one in is the
  first one out, and every shot is what really was in the chamber. "Load a mix" in the list of a right click puts so
  many of each in, over and over: two of ball and a tracer, for example.
- **A reload goes on with the kind that was in last**, and else the fullest magazine, or the shell
  that most is left of. A gun comes from home loaded with the kind that you carry most of for it.

| Level | Stops, among others | Penetration up to |
| --- | --- | --- |
| I | 00 buck | 12 |
| IIA | 9 mm ball | 20 |
| II | 9 mm ball from a longer barrel | 22 |
| IIIA | Slugs, every pistol round but armour piercing | 26 |
| III | 5.56 ball, .300 Blackout ball, 9 mm armour piercing | 30 |
| III+ | 5.56 green tip | 40 |
| IV | 5.56 armour piercing | 50 |

The real standard has no level I and no III+: the first is ours, the second what makers write on their plates.

| Armour | Covers | Level | Points | Pockets | Who wears it |
| --- | --- | --- | --- | --- | --- |
| Hard hat | head | I | 3 | | Bandits |
| Helmet | head | IIA | 5 | | Bandits |
| Bump helmet, which takes goggles | head | I | 3 | | |
| Solenya helmet, which takes goggles | head | II | 8 | | |
| Combat helmet, which takes goggles | head | IIIA | 8 | | Raiders |
| Rifle helmet, which takes goggles | head | III | 9 | | |
| Assault helmet, which takes goggles | head | III+ | 11 | | |
| Heavy helmet, with a face shield | head | III | 14 | | The heavy raider, the elite raider |
| Mesh mask | face | I | 3 | | |
| Jaw guard | face | IIIA | 6 | | |
| Skull mask | face | III | 8 | | |
| Steel mask | face | III+ | 8 | | |
| Familiar face, Drawn face | nothing | | | | |
| Padded jacket | body | I | 3 | | Bandits |
| Soft vest | body | IIA | 8 | | Bandits, raiders |
| Vest | body | II | 12 | | Bandits |
| Heavy suit | body | III | 45 | | The heavy raider |
| Breaker plate | body | III+ | 40 | | The Breaker, and nobody sells it |
| Gunner coat | body, and by its plates | IIIA | 26 | | The Gunner, with plates of level IV and III+ |
| Gunner helmet | head | III+ | 16 | | The Gunner |
| Steel apron | body | IV | 34 | | Rick. It weighs 12 kg |
| Fur hat | nothing | | | | Rick |
| Leather apron | body, and by its plates | II | 22 | | The Engineer, with two of level IV |
| Welding mask | head | III | 10 | | The Engineer |
| Slick carrier | by its plates, none at first | | | 2 x 1 | |
| Plate carrier | by its plates, two of level III at first | | | 2 x 2 | Raiders |
| Assault carrier | body, and by its plates, none at first | IIIA | 16 | 3 x 2 | The elite raider, with two of level IV |
| Solenya vest | body, and by its plates, none at first. Comes with soft sleeves and a soft skirt | IIIA | 22 | 3 x 2 | The best Solenya, and Rick's guards with two of level IV and the heavy parts |
| Soft, heavy sleeves | upper arms | IIA, IIIA | 8, 14 | | |
| Soft, heavy skirt | thighs | IIA, IIIA | 10, 16 | | |
| Small vest | nothing | | | 2 x 1 | Everybody starts with one |
| Chest rig | nothing | | | 3 x 2 | |
| Level II, IIIA inserts | one side | II, IIIA | 12, 16 | | |
| Level III, III+, IV plates | one side | III, III+, IV | 20, 26, 30 | | |

Enemies wear used armour, so what is taken from them has fewer points.

- **Sleeves and skirts go on a vest** as plates do, each by itself: on the plate carrier, the assault carrier and the Solenya vest. They
  end at the elbow and above the knee (decided): **forearms and shins stay bare**, so that shooting at legs is still worth it, but who aims too high
  hits armour. Of the shots of enemies at an arm or a leg, 45 of 100 meet the bare half.
- **The Breaker, the Gunner and Rick** have such parts too, which never wear out: level IIIA on upper arms and thighs, which stops 40 percent, and a
  soft vest of level I on what was a bare torso, which stops 20 percent of hollow points, Wild Load and the like. All of it drops.
- **A mask has a place of its own**, and goes with every helmet and without one. It only stops what comes from the front and hits the head,
  before the helmet does. What gets through it still has the helmet before it, as with a plate and the vest that it is in.
- **Masks are hidden** (decided): nobody sells one, and none can be found. They are what quests give, once there are any (planned for 0.9.0).
- **The better a helmet, the heavier:** from 0.6 kg for the bump helmet to 2.9 kg for the assault helmet. None stops what is made for level IV: a
  head stays worth aiming at.

Every bag is seen on the back of whoever wears it, on friends and on the dead too.

| Bag | Room | Weight |
| --- | --- | --- |
| Sling bag | 3 x 3 | 0.5 kg |
| Day pack | 4 x 4 | 0.8 kg |
| Backpack | 4 x 5 | 1.2 kg |
| Hiking pack | 5 x 5 | 2.1 kg |
| Rucksack | 5 x 6 | 3 kg |
| Expedition pack | 5 x 10 | 3.75 kg |

The expedition pack is for whoever takes several guns along: four rifles of 5 x 2 and five magazines fill it. It takes
4 x 5 tiles itself, costs twice what a rucksack does, and is seen from afar, as it goes up to the ears. The breaker rarely has one. Full of rifles it
weighs some 22 kg, and whoever is not strong goes at four fifths of their speed.

**Bags keep what is in them**, decided. Taken off, put down, thrown on the floor or changed for another, everything stays on
its tiles, and whoever picks the bag up has all of it, a friend too. So do the bags of the dead.

- **Look inside** with a click on a bag that is not worn, or a right click: at home, on the floor and on a body. A
  small window opens beside it that is moved by its title. Things are dragged in and out, and at home a click with
  shift takes them in and out too. In a raid what is in there has to be found first, one by one, and then
  the bag itself counts as searched, which takes as long as one thing more. It can be taken unsearched, and whoever wears it knows it.
- **A number and a line** on its tile say that something is in it, and how many things. In a raid there is a **?** until the bag was searched,
  also on an empty one, and its weight is not told. What somebody put down is known to all, and what one has searched too.
- **All of it weighs something**, and it needs only the tiles of the bag.
- **Only an empty bag goes into another**, so that nobody packs ten into one. At home it lies on the tiles or is worn.
- **Another bag put on** changes places with the worn one, if there is room for that one where the other lay.
- **Nobody buys a bag with things in it.** Throwing one away asks first and says how many things are in it.
- **Vests with pockets** do the same, as pockets are small bags. Plates are parts of the vest as before.
- **An enemy's bag** has in it whatever they carried loosely, if it can be seen on their back.
- **Whoever dies** loses only what they had with them. Bags at home keep everything.

Pockets hold magazines and rounds first when things are picked up, and guns are loaded from there as from the bag.

### Injuries

Tarkov's idea with less bookkeeping: a head (35), a torso (90), and two arms and two legs with 40 each. Every
limb has health of its own, so one arm can be ruined while the other still works. What a limb can no longer take goes to
the torso.

Which one is hit goes by what is hit: enemies have a box for each part of their model. The player has none, so for
them a shot, a blow or a bite finds the head, the torso, an arm or a leg by chance, and the side is the one that it comes from:
somebody to your left hits your left arm, and somebody in front or behind either.

In a raid an outline of your body at the top left shows it, seen from behind, with the left arm on the left: every limb goes from green over yellow to
orange with what it has left, is red with a quarter or less, black with a grey edge when nothing is
left, and lights up when it is hit. The inventory shows the same outline with a small number beside every limb.

**A compass** at the top in the middle tells which way you look: a strip with N, E, S and W, a mark every 15
degrees and a number every 30, and under it the heading from 000 to 359. North is 0 and east is 90, on every map and for
everybody in a raid, so "contact at 240" means the same to all of you. North is also at the top of the map of the
region. It shows nothing else: no friends, enemies, shots, loot or ways out. It is away in the inventory, in menus
and once you are dead, and **Compass**, under Settings and Interface, turns it off.
**Compass panel**, below that, says how solid the dark panel behind it is, from none to all of it. With less than
usual the strip gets shadows instead, so that it can still be read before a bright sky.

| Hurt | Effect | Fixed with |
| --- | --- | --- |
| Head black | Death | A helmet and a mask, before |
| Torso red | Heaving: laboured breath that is heard, and the view and the gun go up and down with it, by 1.2 degrees in all | Bandage or medkit |
| Torso black | Death | A vest, before |
| One arm black | It is red with blood. The sights shake a little, by 0.3 degrees on average and 0.7 at most, and 1.6 times as much at the hip. Aiming, loading and changing guns take 1.3 times as long | Medkit, later a splint |
| Both arms black | The sights shake wildly, by 1.5 degrees on average and 3.5 at most. One still hits a chest at 5 metres and seldom at 25. All of that takes 1.75 times as long | Medkit, later a splint |
| One leg black | A limp: walking at 70% of the usual speed, no sprint and no jump, and a grunt whenever that foot comes down, which enemies hear half as far again as the step | Medkit, later a splint |
| Both legs black | Walking at 45%, a grunt at every step, and each takes 3 from the torso: whoever was whole gets 45 metres, and dies. From 12 metres before that the chest heaves. The game says once why. Standing still costs nothing, and crawling neither, which is as fast as ever and makes no grunts | Medkit, later a splint |
| Bleeding, anywhere (later) | Health drains, leaves a trail | Bandage |

Shots always go where the sights point, so whoever waits for the right moment still hits. Crouching and
above all lying down steadies both. It all ends within a second once medicine has helped. A quarter is one
number in the rules, `Health::WEAK`, and the outline is red by the same one.

**Medicine** goes to the limb that is worst, until that is no longer red, and then to the next that is worst: a
medkit mends one black limb after the other, as far as it reaches. One cannot choose which.

**Enemies suffer the same.** With a red torso they bend over and heave, are heard doing so, and hit a
quarter less often. On one black leg they go at 65% of their speed, drag it and lurch over it with a grunt, which
tells where they are. On two they go at 40%, bent over, and every step takes 2 from the torso: a bandit gets some 34 metres,
which counts as the player's kill. Bosses have so much more that they hardly notice. A black arm trembles: with one,
65 of 100 shots that would have hit still do, and with both 30, and the others go further aside. Of their
blows 15 or 40 in 100 miss, and the rest do three quarters or half of the damage.

## Look

- **240 lines tall, as wide as the screen needs** (about 427x240 on a 16:9 monitor),
  scaled up without smoothing. No black sides; 4:3 is an option.
- **In a raid the world and the hands have 480 lines** (`WORLD_HEIGHT`), behind the text, the
  HUD and the menus with their 240, so that somebody far away is more than two pixels high.
  The same for everybody, on every map. Dithering follows the finer lines; vertices still jump
  on the grid of 240.
- **Opens as a borderless window filling the screen.** Windowed and exclusive fullscreen
  are in settings.
- **15-bit colour with dithering**, wobbling vertices, and textures that swim slightly.
  Wobble and swim each have a slider, since they make some people ill.
- **Voxels for everything.** Levels in coarse blocks, props and creatures finer, the gun
  in your hands finest. Characters are rigid parts on joints, animated at about 12 poses
  a second.
- **Outdoors, slopes and trees are drawn as what they are**, not as blocks: the rules know blocks of
  half a metre, and what one sees stays within about a third of a metre of them, so it stops the shots
  that it seems to stop.
- **Fog close in**, near-black with a sick green or sodium orange. In the Forest it is blue-grey and further
  off, with the moon and stars above it. On the Dam it is the colour of dusk, with mist low over the water, and near-black
  again below. Light comes from a
  few lamps, muzzle flashes and your torch, which enemies also notice.
- **Torches and lasers** are parts of a gun, and C switches them on and off. A torch lights what the gun
  points at. A laser puts a dot there, which meets the shots at 8 metres. In dust and fog one sees the beam of
  a laser and the funnel of a torch, from the gun to whatever they hit: plainly in the hall of the factory and in the
  mist over the stream in the Forest, and hardly at all in clear air. While one is on, enemies
  see you from further off: by half with the torch, and by a fifth with the laser. Those of enemies
  do not shine yet.
- **Palette:** rust, wet concrete, oily black and hospital green. Blood red and hazard
  yellow are kept for things that matter.

## Sound

Half of the horror. Low machine hum that stops when a wave starts; steps that differ by
floor; each enemy recognisable by ear; guns loud enough to be frightening. No music, see below.

**Sounds come from where they are**, in front or behind, above or below: over headphones one can
tell which. What one does oneself is in the middle.

**Steps** differ by floor: concrete, metal, wood, catwalks, tiles and puddles, and outdoors soil, grass,
gravel and water. The road and the stream are loud, the forest floor is not. A car sounds of metal, and sand
like soil. **Wind** blows quietly in the Forest, and more on the Dam.

**Shots echo inside**, for whoever fires: a house, a tunnel, a wide vault such as the range, and a hall each sound like
themselves. Outside there is no echo. After a silencer it is short and quiet, or it sounds like a ball in a gym. In
a burst it does not pile up, and that of others comes from where they are.

**Guns and steps are generated, not recorded**, decided: made in code, with the low sample
rate and 4-bit compression of the PS1.

### Music

Two songs so far:

- **"Faraway"**, in Mongolian. Sung, slow and epic, with war drums.
- **"Tunnel"**, a dark ritual of throat singing over single, slow, deep drum hits.

They take turns, and **play only in the menus**. A raid has no music at all, because there you have
to hear everything.

A shouted Latin chant with stomping boots was tried and dropped: AI voices did not get close enough
to a real crowd. It would need real people, recorded.

For these, and any later song:

- **Everything is our own.** The feeling of the Sardaukar chant in the film Dune was the starting
  point, but no recording, tune, words or names come from it.
- **The words are written for this game, or so old that nobody owns them,** such as what Roman
  soldiers shouted. No prayers. Old words do not make a modern recording, tune or arrangement free
  to use. Somebody who knows the language checks the words before the game is released.
- The voices are made with AI and copy no real person. The licence of every tool and recording
  used is written down, and the store page says that AI was used.

## First version's content

| Kind | List |
| --- | --- |
| Forest | A valley full of trees: see The Forest below |
| Dam | A road full of cars, and what is below it: see The Dam below |
| Moor | A kilometre of hills with snipers and hunters: see The Moor below |
| Carpathia | A mountain with clouds around it: see Carpathia below |
| Quarry | A pit with mines at its bottom: see The Quarry below |
| Arena | The factory, a dead pump hall: see The factory below |
| Weapons | Pistol, three shotguns, submachine gun (see Weapons), wrench |
| Enemies | **Bandit**: three so far, two with a wrench and armour, one with a G9 and a backpack. **Raider**: three, with armour and SMG9s, one of them slow and heavily armoured. **Worker**, **UGV** (saw, ram, mast) and **Welder**: see The enemies below |
| Bosses | **Breaker**: runs people down. **Gunner**: an XRC with a drum and rounds that go through armour. **Raw Tank**: behind the bucket of a digger, with an MkGL, only in the Quarry. **Dean**: a sniper whom one hardly sees, only on the Moor. **The Engineer**: makes floors live, only in the Dam. See The enemies below |
| Attachments | Red dots, holographic sights and a scope, whose dots are on the glass and not on the screen (see Optics) |
| Items | Magazines, four kinds of round for 9 mm and for 12 gauge, bandage, splint, medkit, helmets, vests, backpack, secured containers |
| Loot | Scrap, wiring, nuts and bolts, welding rods, car batteries, antennas, and tools such as the wrench and the cordless drill: to sell, or to use at the workbench. Chemicals later |
| Papers | One drawn map of each map, and a few pages of the Moor, only to be read: see Papers below |

### Papers

Of each map there is a drawn one, which somebody has made for themselves: a printed plan, a sheet for walkers, a
blueprint, a card, a page of a book. Each has its own material and its own hand.

- **The land is the real one**, drawn from the level itself, though people get things a little wrong.
- **They are of no use.** They do not show where one is, ways in or out, who is there or what can be found. Nobody needs
  them for anything.
- **Each is found now and then on its own map only:** on the floor, or in what suits it. It takes one tile, is lost and
  kept like everything else, and sells for next to nothing.
- **The Moor has five pages as well**, written by people who were there. Each is found where it belongs, on that map only.
  Held up in the stash, a page tells how many of them one has. They are of no use either.
- **What lies there from the beginning stays** until somebody has touched it. From then on it is gone when all have been away
  for long enough, like what players put down.

### Night and day

Outdoors it is day, dusk, night and dawn, and it goes on during a raid. A day takes three and a half hours, and goes by the
time of the world, so it is the same for everybody. Whoever does not like the night waits a while, or goes to the factory,
which has no sky.

| Time | What it is like |
| --- | --- |
| 6:00 | The sun rises. It has become light since 5:00, and by 6:30 enemies see as far as ever |
| 20:00 | It sets, and the moon rises. It gets dark from 19:30 until 21:00 |
| Night | The moon throws shadows and shows the way. Nobody needs night vision |

- **In the dark enemies see less than half as far**, 0.4 of it, whoever they are: a sniper on the moor 144 metres instead of 360, a
  hunter 52 instead of 130. They hear as well as ever.
- **A light gives one away**: with a torch or a laser on, or within 5 metres of a lamp with nothing in between, one is seen from as far
  as by day. So lamps are good to find the way by, and bad to stand under.
- The same goes for what enemies see of each other.
- A recording has the time at which the raid began, and in a raid with others the server says it.

### The factory

Raids play here. It is 58 by 44 m with its walls, on two floors, and always laid out the same, so
that one can learn it. `python3 tools/levels/plan.py` draws it from above.

```
 store   | stairs                         | valve room, the control room above it
 lift    | hall, a channel down its length| stairwell
 lockers |                         stairs | generator room
```

- **The hall** is 40 by 32 m and 9.5 m high, with four pumps, three tanks, pillars and a dead crane
  for cover. A channel a metre deep runs down the middle, with one bridge.
- **Catwalks** 4 m up go around the hall and across it. Three ways lead up: a stair in each of two
  corners, and the stairwell in the east. One can jump down anywhere. One sees and shoots through
  gratings and railings, both ways.
- **A corridor** runs along the north and the south side. At each end lie three rooms, and
  the control room is above one of them. Every room has more than one way out.
- **Why this size:** without a pack, from the lift one runs to the middle of the hall in 4 seconds,
  to a far corridor in 7 and to the control room, the furthest place, in 15. The fog hides the far
  end of the hall, so that one never sees all of it.
- **They come from sixteen vents and drains** on both floors: out of sight, at least 13 m away, and
  by a way of at most 48 m.
- **Each raid differs in** which door is shut (one of 17), which lamps are dead or flicker (about a
  third), and where the crates stand. Every place can always be reached.
- **Steps sound different** on concrete, metal, gratings, tiles and wet floor.
- The small test room stays for tests, and for `--screen room` without waves.

### The demo

Asked for on 2026-12-27, to show a whole raid, and made longer the same day: **ten waves**, and
then the flood. You begin with only a G9 and the 15 rounds in it.

Waves 1 to 3 have only bandits and raiders. From the fourth on there is one new kind at a time. Most UGVs are saws; a mast comes from the first of them on, and a ram later.

| Wave | Factory | Ends after | At once, and one more every | Forest | Ends after | At once, and one more every | Dam | Ends after | At once, and one more every |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 5 bandits | 4 | 2, 12 s | 1 raider, 4 bandits | 4 | 3, 10 s | 1 raider, 5 bandits | 5 | 3, 10 s |
| 2 | 2 raiders | 2 | 2, 12 s | 3 raiders | 3 | 2, 10 s | 3 raiders, 2 bandits | 4 | 3, 10 s |
| 3 | 2 raiders, 5 bandits | 6 | 4, 12 s | 3 raiders, 5 bandits | 7 | 5, 10 s | 4 raiders, 5 bandits | 7 | 5, 10 s |
| 4 | 8 workers, 2 bandits | 8 | 4, 9 s | 4 UGVs, 4 bandits | 7 | 3, 10 s | 8 workers, 1 raider | 7 | 4, 9 s |
| 5 | **the Breaker** and 4 guards, 4 UGVs, 5 bandits | 7 | 3, 9 s | **the Gunner** and 4 guards, 9 workers, 1 raider | 8 | 4, 9 s | **the Engineer** and 4 guards, 4 UGVs, 3 raiders, 2 bandits | 7 | 4, 9 s |
| 6 | 1 elite raider, 8 workers, 3 UGVs, 3 raiders | 12 | 6, 8 s | 1 elite raider, 7 UGVs, 3 raiders, 4 bandits | 12 | 6, 8 s | 1 elite raider, 3 UGVs, 3 raiders, 5 bandits | 10 | 6, 8 s |
| 7 | 1 welder, 6 workers, 2 bandits | 7 | 4, 7 s | 1 welder, 4 UGVs, 2 raiders | 6 | 3, 7 s | 1 welder, 7 workers, 3 raiders | 9 | 5, 7 s |
| 8 | 5 UGVs, 3 raiders, 5 bandits | 11 | 6, 6 s | 9 workers, 3 raiders | 10 | 5, 6 s | 1 welder, 6 UGVs, 2 raiders, 4 bandits | 11 | 5, 6 s |
| 9 | 2 welders, 9 workers, 3 UGVs, 3 raiders | 14 | 7, 6 s | 2 welders, 6 UGVs, 4 raiders, 5 bandits | 14 | 7, 6 s | 2 welders, 7 workers, 3 UGVs, 4 raiders | 13 | 7, 6 s |
| 10 | **the Breaker** and 4 guards, 1 elite raider, 2 welders, 9 workers, 4 UGVs, 3 raiders | 16 | 8, 6 s | **the Gunner** and 4 guards, 1 elite raider, 1 welder, 6 workers, 6 UGVs, 5 raiders | 16 | 8, 6 s | **the Engineer** and 4 guards, 2 elite raiders, 1 welder, 5 workers, 5 UGVs, 5 raiders | 15 | 8, 6 s |
| The flood | Bandits and raiders, by chance, without end | | 1, 5 s, and never more than 8 | The same | | 1, 5 s, and never more than 8 | The same | | 1, 5 s, and never more than 8 |

- **A wave ends by kills** (asked for on 2026-12-30, on every map since 0.8.0): after about as many as four in five of those in the table,
  and until then more keep coming. Only what the players kill counts (asked for on 2026-12-31), whichever of them it was, and not whoever
  is killed by another faction. There is no time limit. Whoever is left stays for the next. A boss and their
  guards count as well, but no wave waits for them, and they do not keep coming: they come with the fifth wave, and with the
  tenth if they were killed.

- **Between two waves a way out opens for a minute:** a green portal at a random place, with
  **EXIRE AUDE** above it: dare to leave. Whoever leaves keeps what they found.
- **Bandits** have a wrench and a helmet and vest, or a hard hat and padded jacket, or a G9, a
  backpack and a soft vest. **Raiders** have armour and an SMG9: a long one with a silencer, a very
  short one with the best parts, or, on the slow one, heavy armour and a face shield. Now and
  then the first kind has a Saba or its magazine on them, the second an Mk4 or a Canis, and the slow one an
  Mk16 or a HYNA. The Gunner always has a Mk7. About three in ten snipers on the Moor have a HUNTX. The Giselle is only on elite raiders, and the NovaCain is only sold.
  Some bandits have a K47 or a K74U, and some raiders a K74 or a silenced K9. On Carpathia one bandit in seven has a worn K47.
  Some raiders have a Shaft or a Thunderstorm, and some hunters on the Moor a Threadcutter.
- **Elite raiders** come more often the longer a raid takes: none in the first three waves, seldom in the fourth, and nearly always
  in the tenth. On the Factory they begin with the fifth. On the Moor it is the time that counts, and they begin after ten
  minutes. Late in a raid a second one may come, but not before the first is dead. All look the same but for the scarf and the gun,
  which can always be taken: an Mk4, a Giselle, a Saba, a HYNA, or very seldom an Mk7. Numbers are under `elite` in `packs/core/raids`.
- **Everything they have can be found on them,** each thing by its own chance.
- Who comes and when is data: `packs/core/raids/factory.json` and `forest.json`. In the Forest more of
  them shoot: a raider is in the first wave, and there are three in the second and in the third. On the Dam, in `dam.json`,
  there is one in the first, three in the second and four in the third, with bandits in each. The Moor has larger
  waves of its own: see there.

In the full game the lift is the way out, and the portal may
stay as something rarer.

### The enemies

All of them are people, but for the UGVs, which somebody built in the works. Each is told apart by its outline and by what one hears.

| Who | What they do | How to beat them |
| --- | --- | --- |
| **Bandit** | A wrench, or a G9 | Any gun |
| **Raider** | Armour and an SMG9 | Cover, and rounds that get through armour |
| **Elite raider** | Black, with a scarf that says which gun it is, and white bands with a red stripe around the arms, and a rucksack with a tall antenna. The eyes glow red, and are seen through fog that hides the rest, but only from the front and never through a wall, land or a tree. They go out with death. The best armour there is, and one of five guns with the best parts and rounds for it. **Mk7** (white, with red stripes): silenced, with a scope, from up to 60 m, three hybrid rounds at a time. **Mk4** (blue): silenced, with a smaller scope, from 45 m, four fast ones. **HYNA** (green): silenced, from 36 m, two heavy ones. **Giselle** (yellow): silenced, runs, and shoots from 28 m. **Saba** (orange): loud, runs, two slugs from 18 m. All come from the side, are behind something after a few shots, load, and come from elsewhere | Hit them before they fire: from further than 14 metres they run for cover. Few rounds get through the plates, so aim for the legs and arms, or go round the corner while they load |
| **Worker** | A grey-blue overall, unshaven and worn out, with heavy steps. Comes in numbers, with bare hands or a wrench | Weak alone. Do not be surrounded |
| **UGV Saw** | A machine, knee-high, on two tracks: a bare frame with yellow and black stripes, a lamp, and a disc on an arm. One hears its motor and sees its light first. Quicker than one walks, from side to side, and mostly after the legs | The arm goes up and the disc howls before it strikes. It breaks of little, but it is hard to hit. Let it come near |
| **UGV Ram** | The same as a closed box, with a steel head in front. Slow, but it runs one down from 3.5 to 9 metres away | Plate in front. It stands still and howls for a second before it runs: step aside, and into a wall it stands dazed for 2.4 seconds. The vents behind take three times as much |
| **UGV Mast** | A flat one with its lamp and camera at the height of one's hips, and a fork that shocks a little | When it sees one it stands still, its lamp blinks and a coil in it hums higher and higher. After 2.5 seconds it beeps, and every bandit within 25 metres goes to where one was. Get out of its sight before that, or hit its camera, which is high up and breaks of one hit. 20 seconds later it can do so again |
| **Welder** | A mask and an apron of steel, a gas bottle on the back. Sprays fire up to 5.5 metres, for as long as one stands in it. Walls stop it | Slower than a walk: keep away. The steel stops most of a hit; the bottle takes four times as much |
| **Breaker** | A boss with a sledgehammer on his shoulder. He swings it in one hand, from behind his head down across him. Stamps, bows his head and runs one down, from up to 22 metres away | A second's warning, and he hardly turns while he runs: step aside. Into a wall he stands dazed for 2.4 seconds. His back is bare, his chest a plate |
| **Gunner** | A boss with an XRC, a drum on it and 7.62 rounds that go through armour. He plants his feet and aims for 1.4 seconds, then come 30 shots, fifteen a second, from up to 30 metres | Behind a wall before they come. Then he needs 1.8 seconds, and he turns slowly. Helmet and coat stop a part of a hit, the box on his back nearly all of it |
| **Raw Tank** | A boss, only in the Quarry. The bucket of a digger before him stops nearly all from the front, and from 15 to 60 metres off he lobs 40 mm rounds over it with an MkGL, 16 in all, also behind what one hides behind. Within 6.5 metres he slams the teeth of the bucket into the ground: a shock runs 9 metres along it, 32 degrees to each side, hurts a leg and throws the eye off the sights. Whoever is right before him gets a blow with the bucket, and whoever is beside or behind him within 3.6 metres his foot: a shock all around him, 4.8 metres far | The launcher goes up over the bucket for 1.1 seconds, with a clack, and the round flies for a while: do not stay where one was. The bucket goes up beside his head for as long, and he groans under it: get aside, away, behind something, up on anything, or jump. He lifts his foot for 0.8 seconds before he stamps, so step back or jump then, too. Nothing covers him while the bucket is up, and one sees his chest and his head over it until he has it out of the ground, 2.4 seconds later. His back is bare |
| **Dean** | The boss of the Moor, a man of normal size. Follows one player out of sight, waits until they stand still, load, treat a wound or shoot, fires once, and is gone within a second and a half. Hardly ever misses, and nobody hears his rifle from afar | A low whistle that falls: he has seen you. A glint: get out of the open. The crack goes past from where he was. Do not run there, he is gone: cut him off, follow his prints, hit his legs. Good armour lives through the first shot, and not through many |
| **The Engineer** | The boss of the Dam, in the turbine hall. A Saba with a drum: five slugs in a row, and the bolt is heard before them. When somebody stands on metal or wet floor he takes a copper rod from his belt and rams it into the ground: 1.6 seconds of rising hum and sparks, then all gratings, stairs, machines and puddles are live for 2.4 seconds | Get on dry tiles, or jump. After four times his drum is empty, and he needs 5 seconds for the next one. The coils on his back are his weak spot, and once they are broken there is no more current. Half a mask and the apron stop a part of a hit. He goes no further than 24 metres from his place |
| **Engineer's workers** | Four, with welded plates and visors, and the guns of elites. They stand between him and you, and do not hide when hit | Thin them out from afar. Once he has less than a third left all of them run at you |

- **Bosses are as large as the map allows.** The player is 1.8 metres. In the Forest a boss is 3.45, nearly
  twice that; at 3.6 he gets to little more than half of the places. The factory's doors are 2.5 metres high, so there he
  is 2.45: at 3.45 he would not reach a third of it. On the Dam he is 3.45 as well. He gets everywhere
  outside, but not into the galleries and the stairs: whoever hides in there is safe from him, and not from the others.
- **Raw Tank is 2.45 metres**, as that is what fits below the beams of the mines, so whoever hides in there is not safe from him.
- **Coming again:** `packs/core/raids/<map>.json` says with which waves the boss of a map comes. The first time is for certain, and
  after that only if they were killed. Then the guards who were killed come again as well, and all of them have everything again.
  The bodies stay where they lie. The screen says so both times.
- **All that a boss and their guards wear, hold and carry is on their bodies,** always. Only armour that was shot away is gone.
- **One boss belongs to one map** (asked for, since 0.8.0): the Breaker to the Factory, the Gunner to the Forest, Rick to Carpathia,
  Raw Tank to the Quarry, the Engineer to the Dam, and Dean to the Moor. Each comes with the fifth and the tenth wave, and
  Dean is there from the start. Elite raiders come where a boss of another map had been.
- **Each has a place of their own** (since 0.8.1), and comes and stays there: the Breaker within 10 metres of
  the end of the hall that is furthest from where one arrives, the Gunner within 16 of the fenced meadow, Raw Tank within 28 of the crushing
  plant at the bottom of the pit, Rick within 18 of the camp, and the Engineer within 24 of his machines. Their guards stay
  near them, and those of the first three take no notice of shots far away. No way out opens there. Whoever does not go there does not meet them, and no wave
  waits for them. Whoever shoots at them from outside, from where they can do nothing about it, sees them get behind something. Before that three of them came
  for the player from wherever a wave arrives, and with the fifth wave that was the end of most raids. Dean is the only one who looks for somebody.
- **All but Dean have guards,** four each. The Breaker's fight from close by, with a Saba, a Giselle, a HYNA and a Mk4, the Gunner's from further
  off, with a Mk4, a Mk7, a HYNA and a Giselle, and Rick's have a Shaft, a K47 and a K74. They stay near him, get behind something, go round to the sides, and
  run at whoever loads or treats a wound.
- **A boss who is badly hurt falls back,** once his torso has less than 40 percent left. He runs out of sight, goes down on one
  knee and treats himself for four or five seconds, which one hears, while his guards go for whoever is after him. That gives him
  back a quarter to a half of his torso. As much damage as a few good hits do in that time spoils it, and a grenade drives him out.
  Each does it once, the Breaker twice, and Dean never: he is gone after his shot anyway.
- **They come only where they fit,** and from where there is a way to the player.
- **Twice as strong since 0.8.0** (asked for): Breaker, Gunner and Rick take twice as much on every limb, and give twice the
  experience. What their plates stop is a share of each hit and stays the same, so where those are they take twice as many shots, too.
  Every heavy hit is announced for as long as before. What makes them hard is who comes with them and how far they get: the
  Breaker runs at whoever is 5 to 22 metres away, every 5 seconds, the Gunner fires from 30 metres, and Rick's shells come every 4.2 seconds.
- **No bar shows how much a boss has left.** One sees it, as with everybody: they heave, limp and shake.
- **They have the best to take,** each something of their own: the Breaker his hammer and the largest pack there is, the Gunner his XRC with a drum of 7.62
  that goes through armour, Rick the launcher and its rounds,
  and Raw Tank his MkGL with the rounds that he has left, and his guards' guns, a C11 among them, plates and helmets.

- **What they fight with and what they wear is what one finds on them** (asked for): the gun in a boss's hands is one from the pack, with
  everything that is on it, and so is the vest, the coat, the apron, the helmet, the mask or the hat, cut to the size of a player. Their plates
  are in it and do not lie there loose.

**Friendly fire** (decided): shots and flames hurt whoever is in the way.

- **Nobody begins to shoot with a friend in front of them.** They come closer first. But who walks into a burst
  is hit, and so is who stands where a shot goes that misses you. Get them into each other's way.
- **It is nobody's kill:** no experience, but what they had can be taken.
- **Among players it is the same**, once raids are played together. Blows and charges only hurt whom they are for.

**How well they fight** (asked for on 2026-12-31). There are four levels of it, and what somebody has learnt shows from afar:

| Who | What they do |
| --- | --- |
| Bosses and their guards | They nearly always get behind something once they have shot or are hit, run there fast, and nobody sees them load. They hear within a metre or so where you are |
| Elite raiders and Solenya | The same, a little less often and slower |
| Raiders | They kneel to shoot, and get behind something every other time |
| Bandits, workers and welders | They stand in the open. One of five shots begins with a fumble, they stumble when they run, and some duck where they stand when they are hit |

- **On one knee** they are a fifth smaller, to be seen and to be hit. A shot at where the head was goes over it.
- **Whoever runs from one place to the next cannot shoot**, and is no faster than somebody who sprints. That is the moment for a shot.
- **Nobody is told where you are any more**, except bosses, their guards, machines and the flood. The others see you, hear you, or look around
  where they think that you are. About a third of those who come in a wave know the place where you were when they came.
- **They use their ears.** A noise tells them about where you are, the farther away the less exactly, and a silencer makes that three times
  worse. Whoever hears you load or treat a wound uses that moment to come nearer. Close to a noise raiders and better ones go slowly, so that
  you do not hear them either. And if one of their side begins to shoot, others come to that place, the best of them from the side.
- **Snipers, hunters and Dean** have ways of their own, and none of this: theirs is the long game. The same goes for machines.

**Factions** (decided on 2026-12-28): bandits, raiders, hunters and Solenya fight each other on sight. Snipers belong to the
hunters. To be swarmed gets monotonous, and to come upon somebody who is busy does not.

- **There are not more of them for it.** The same waves are split into sides that come from different directions. On every map
  about half of those who come go for another faction first, if one is there.
- **Whoever fights has no eyes for you**, unless you are within 4 metres: it takes them around 15 seconds to find you beside
  a fight, and hunters less. A shot of yours turns some of them round, and whoever you hit always.
- **They go for whoever is in sight, or shoots at them**, and stay with them for a while. Whoever finds no way to somebody gives up
  after 25 seconds. Hunters stalk a raider as they stalk you, but not while they are on your trail.
- **It is nobody's kill** either: no experience, and it does not count for the wave. But the bodies can be searched.
- **Workers, UGVs, welders and bosses** belong to nobody and are only after you. They hit back at whoever hits them.
- **A UGV Mast calls bandits**, and only them: other machines come for you anyway, and two sides would fight
  each other. Bandits who are busy with somebody stay there. The others learn a place, as from a noise, and look for you from there.
- **The flood** after the last wave is all for you.

**Solenya** (asked for on 2026-12-28) is a side of its own, invented, without a country or a flag. They hold ground instead of
looking for you: grey mottled smocks, and a green scarf whose end hangs down the back, to be known by from afar.

- **They stay where they are,** two to four together, and walk a few steps now and then. A shot far away wakes them, and they spread
  out behind cover around their place. None of them goes further than 30 metres from it, so they can be left alone.
- **They shoot from behind something,** a short burst, and get out of sight again. Whoever is hit does so at once. If nobody shows
  up for a while, one goes and looks, if that is not too far, and the others take another place.
- **Four of them:** a K74 and a small vest, a K47 with plates and a fur hat, a K74U with a backpack, and the best of them in darker
  things with a helmet and a Shaft, whom one hears late.
- What they wear and carry can be taken from them.

**Deer** (decided on 2026-12-28) graze in small groups, two on the Moor and one in the Forest. They are there for what they
tell: if a group bolts on the next hill, somebody is there. It is the same the other way round.

- **They run from whoever comes near**, 20 metres for somebody who walks. Whoever runs is noticed from further off, and whoever
  is slow and low gets closer. Before they run they lift their heads.
- **A shot nearby makes them run**, and one further off makes them listen. The whole group runs to the same place, with a bark.
- **If they ran from you**, hunters and snipers within 110 metres look that way.
- **Hunters are there for the deer.** They go where deer are, creep up and shoot them. But whoever they come across of
  another faction, or you, is worth more. Snipers leave deer alone, as a shot would give them away.
- **Venison** can be taken from each and sold, for about as much as a good find in a car. Three in ten hunters have some with them. There
  is no experience in it, and it counts for no wave.

### The Forest

A valley of 92 by 92 metres with a clear sky, and rocks and trees around it instead of walls. One can
get anywhere in it on foot.

| Landmark | Where | What it is good for |
| --- | --- | --- |
| Road | From the west to the north-east | One begins on it. Gravel: quick, open and loud |
| Stream and bridge | From the north to the south | Low ground with banks to hide behind, and loud |
| Cabin | North-east, by the road | The only lamps. Two rooms, two doors, windows to shoot from |
| Ruin | North-west | Walls to stand behind, and no roof |
| Stones | West | Rocks higher than a person, close together |
| Meadow and old fence | East, below the road | Nearly no cover. Shots go through the fence |
| Watchtower | South-east, on a hill | Sees over the meadow, and is seen |
| Camp | South | Logs around an old fire |

- **Always the same:** the ground, all of these, the rocks and most of the big trees. The seed chooses the other
  trees, small spruces, fallen logs and crates.
- Trunks, rocks, fallen logs and the branches of spruces stop shots and sight. Trees do so exactly
  as they are drawn, so a shot just beside a trunk passes. For bodies trunks and spruces are round as well: one
  slips around them, and so do enemies. The PS1 is how the game looks, not how it works. A small spruce is as good as a
  rock to hide behind.
- **Enemies come from 20 to 45 metres away**, out of sight, and look around near the player. It takes
  them ten to thirty-five seconds to find somebody who waits. The way out opens at most 40 metres of walking away.
- Below the trees it is dark even by day. A torch helps, and gives one away.

### The Dam

A dam, 128 by 52 metres and 32 high. To the north is the reservoir with its water high up, to the south a
cliff, and a river far below. A road goes over it, 76 metres long and full of cars, which were left as if everybody
had run.

| Place | Where | What it is good for |
| --- | --- | --- |
| Road | All along the top | 27 cars, vans and a lorry: cover to all sides, and never a straight line to shoot along |
| Checkpoints | At both ends of it | Booths, barriers and floodlights, and nobody there. The lamps always shine |
| Beaches | Past those, at the water | One begins on one of the two. Rocks, trees, driftwood and a jetty |
| Towers | Over the cliff, near both ends | Stairs down |
| Hatches | In both walks beside the road | Stairs down, open to the sky |
| Intake tower | In the lake, in the middle | The winch, stairs down, and a room with valves below |
| Upper galleries | 5 metres down, two side by side | As long as the dam. Dark, with walls that stand out into them |
| Lower gallery | 10 metres down | The way to the hall, on two sides |
| Turbine hall | At the foot of the cliff | Three turbines, catwalks around it and across it |
| Switches and store, control room and pumps | At both ends of the hall, on two floors | Doors above and below. The control room has a window over the hall |
| Terrace | Before the hall, at the river | Open sky, and the whole cliff above |

- **Five ways lead down** from the road, two on from there to the hall, and nothing is a dead end.
- **Nobody falls off by accident, or on purpose:** there are parapets, and nobody gets over them, not from the
  roof of a car either. One can wade into the lake for a few metres, and no further.
- **Always the same:** the ground, all that was built, and where the cars stand. The seed chooses the beach where one
  begins, the colours of the cars, which lamps are dead or dying, crates and driftwood.
- **Cars are hit where they are seen:** shots pass over a bonnet, below a car and between its wheels. One can climb
  onto them, and enemies go around.
- **Cars can be searched** like bodies: "F  Search" beside one. There is something in less than half of the cars, in two
  of three vans, and mostly in the lorry, always the same in the same raid. In one that was
  opened the light stays on, so that one knows it again, and others see it too.
- **Enemies come from both ends of the road, along the beaches and from below**, at least 17 metres away and out of
  sight. The way out opens near the player, as everywhere.
- **The Engineer** comes with the fifth wave to the turbine hall, with four workers, and once more with the tenth if he was killed. No wave waits for him: whoever
  keeps out of the hall is left alone by him. The catwalks are the best places to shoot from, and the worst to stay on. Water stands on the floor in four places.
- **Below there is no daylight.** It gets a few metres down the stairs, and then there are only the lamps.

### The Moor

Asked for on 2026-12-27, as what the game is to be known for: **a long map where one is hunted.** A kilometre by
half a kilometre of open hills under a grey sky, with 45 metres between the lowest and the highest place. Snipers and hunters roam it from the
first moment on, and every so often there is a small town. It is a battle of the snipers: whoever looks around from a height is
looked at from another.

| Place | Where | What it is good for |
| --- | --- | --- |
| Three ridges | North, middle and south, from one end to the other | Heights that face each other over the valleys, 100 to 350 metres apart. No place sees much more than half of the others |
| Two valleys | Between them, each with a road, the southern one with a stream | The quick way, and seen from both sides. Wrecks, walls and hollows to get from one to the next |
| Saddles and passes | Where a ridge is low | The ways across that are not against the sky |
| Sunken ways | Along below each open slope, and across | One gets everywhere without being seen, if one takes the time |
| The town | In the southern valley | A police station with cells, two floors and a roof, a grocery store with a storeroom, six houses and a ruin. Windows to shoot from, and more than one way out of each |
| The village | In the east, in the northern valley | Low houses, most without a roof |
| Butts, targets and a shelter | West, in the northern valley | A long wall of earth that stops everything from one side, and nothing before it |
| Bunkers | On the slopes | A slit to shoot through, dark inside |
| Cairns and the mast | On the tops | To find one's way by, from all over the moor |

- **Always the same:** the land and all that was built. The seed chooses at which of the four ends of the roads one begins, what grows, and
  which 28 of 42 crates are there. The better ones are where one is seen.
- **It is quiet at first:** for 90 seconds there is nobody but those who hunt. Then the first wave comes, and between
  the waves they are still there. Whoever of them dies is replaced after 200 seconds, somewhere far off.
- **A wave is over after so many kills,** decided on 2026-12-28, as nobody finds all of a wave on so large a map. Every kill
  of the player counts, a hunter's or a sniper's too, but not what enemies do to each other. There is no time limit.
  The screen says how many are left, at the top right.
- **They keep coming until then,** and more often in every wave: from one every 15 seconds in the first to one every
  4 in the last. They come from 45 to 150 metres away, and go to where the player was when they came. Whoever
  has moved on since has to be found.
- **Not more than so many at once,** 6 in the first wave and 14 in the last. If it is full, whoever knows nothing of the player, is
  further than 90 metres away and out of sight makes room for somebody nearer. While the ways out are open, nobody new comes.
- **Three to five ways out open at once**, decided, for a minute as everywhere else, at least 220 metres from each other. To find one
  in that time is part of the challenge. At least one of them is near enough to walk to, if one sets out at once. Each stands under the open sky and has a light above it that is seen over the ridges.
- **Dean** is the boss of the Moor: always there from the first second, at least 280 metres away, all alone and all over the land. If he was killed, another
  one comes with the fifth and with the tenth wave, far off, and nobody is told. Snipers and hunters leave him alone. Bandits and raiders
  fight him, but only players bring him down. Whoever leaves him alone for 45 seconds after a hit gives him time to treat his wounds; what he wears stays broken.
  He wears the colours of the land and no orange. With several players he picks the one who is alone.
- **Snipers** (7 of them) stand on the heights with a HUNTX and its large scope. They need a while to notice somebody: longer from far away, much longer if
  one crouches, lies or keeps still, and less if one runs. Beyond a certain distance they do not see at all who lies. Then their
  glass glints, for as long as they aim. The first shot from a place mostly misses, whoever
  has not been hurt yet is never hit in the head, so that nobody dies of the first hit, and one hears
  where it came from. Shots are not seen on their way, decided: only tracers are. A bullet takes a while: whoever changes direction is not where it goes. After
  about three shots, or as soon as they are hit, they go to another height.
- **Hunters** (6 in pairs and 2 alone) walk the moor in bright orange vests, so that they are seen from afar. They hear shots from much further
  than others do, find footprints and follow them, tell each other, and come from the side. Whoever goes slowly
  leaves hardly any prints, and nobody leaves any in the stream. Where the trail ends they look around for a while and
  then give up.
- **All of them can be searched,** hunters and snipers too, but not the flood after the last wave.
- **Three ways to live:** stay low and slow, and those who hunt do not find you. Shoot and move, as everybody hears it. Or wait on
  a height for the glint of somebody else.

| Wave | Kills | Who comes | At first, and at most | One more every |
| --- | --- | --- | --- | --- |
| 1 | 6 | 6 bandits, 2 raiders | 3, 6 | 15 s |
| 2 | 8 | 5 bandits, 5 raiders | 4, 7 | 13 s |
| 3 | 10 | 7 bandits, 5 raiders | 4, 8 | 12 s |
| 4 | 12 | 10 workers, 4 raiders | 5, 9 | 11 s |
| 5 | 14 | 7 UGVs, 5 raiders, 4 bandits | 5, 9 | 10 s |
| 6 | 16 | 7 bandits, 4 UGVs, 6 raiders | 6, 10 | 9 s |
| 7 | 18 | 1 welder, 10 workers, 7 raiders, 2 hunters | 7, 11 | 8 s |
| 8 | 20 | 9 UGVs, 6 bandits, 1 welder, 6 raiders | 8, 12 | 7 s |
| 9 | 22 | 2 welders, 7 raiders, 9 workers, 4 UGVs, 2 hunters | 9, 13 | 5 s |
| 10 | 25 | 10 raiders, 7 UGVs, 7 workers, 1 welder | 10, 14 | 4 s |

If all of them have come and there are still kills to make, they come once more.

All of this is data, in `packs/core/raids/moor.json`: with other numbers there it is all hunt, or all waves.

Still to come: more towns, each with something else in it, snipers who lie down, and footprints that one can see.

### Carpathia

Asked for on 2026-12-28: **a mountain with thick clouds.** 400 by 400 metres, and 70 metres from its foot to its top. What the
Moor has in width, it has in height. The places are proposals.

- **The clouds lie around it as a layer,** about 14 metres thick. Below them and above them one sees far. Within them one sees
  what is 5 metres away well, and nothing that is further than 12.
- **They rise and sink** by up to 7 metres in a few minutes, and their waves drift along. The foot and the two tops are always
  free. The hut and the station in the middle are in them for more than half of the time, and then all at once they are not.
- **By night they are as dark as the land,** and above them the moon and the stars are clear. Enemies then see less for both
  reasons: the dark, and the clouds.
- **They are the same for everybody in a raid,** as they come from its seed and its step. Everybody can reckon where they are.
- **Enemies see less in them than people do:** nobody who is more than 9 metres of cloud away. They come to where they have heard
  something, and so should you: the wind drops in the clouds, and steps are plain to hear. A scope that glints is not seen
  through them either.

| Place | Where | What it is good for |
| --- | --- | --- |
| The valley station | At the foot in the south, 13 m | A hall with the wheel of the cable car, lockers, and cars in front of it |
| The station in the middle | Straight above it, 30 m | A platform under a roof, open to all sides. Lamps beside its doors, to find it by |
| The hut | West of there | Two rooms of wood. A lamp at the door |
| The gorge and the bridge | East of the station | The short way to the horn, over a drop of 11 metres. Below it one walks unseen |
| The tunnel | Right through, at 17 m | Always below the clouds. Two halves that are not in line, and a hall between them |
| The shoulder, the saddle and the horn | Along the ridge, 50 to 69 m | Heights that see each other, for long guns |
| The top | 81 m | The weather station with a roof to shoot from, and a mast whose lamp is seen over the clouds |
| The camp | On the slope behind the mountain, 42 m | Level ground with a broken wall, a house, a stand and crates. Ways in from the west, the east and the north. It is for Rick and his people of Solenya, and no way out opens within 45 m |
| The yard | Behind the mountain | Two sheds, a lorry and planks |

- **Between the ways there are ledges and rock faces** of up to 7 metres. The ways are of gravel, and lead everywhere without a climb.
- **Falling hurts,** everywhere in the game: up to 2.8 metres nothing happens, 5 metres take half of both legs, 9 metres break
  them, and nobody lives through 12. Enemies stop at an edge, also when they are pushed,
  unless no way at all leads to where they stand and it is no deeper than 3.5 metres.
- **Only two snipers,** both along the ridge: whoever comes out of the clouds at the top looks around first. When the
  clouds reach them they see nothing. Three hunters look for you, a pair and one alone.
- **Solenya** hold the camp, four of them, and two pairs more stand elsewhere on the mountain.
- **Rick** comes to the camp with the fifth wave, with four guards who wear level IV plates, and again with the tenth if he was killed.
- **Waves by kills** as on the Moor, from 5 to 22, after a minute of quiet, and three to five ways out for a minute, at least 90
  metres from each other. Everything else is as there, in `packs/core/raids/carpathia.json`.
- **Always the same:** the land and all that was built. The seed chooses at which of four places one begins, what grows, how the
  clouds drift, and which 16 of 24 chests and 5 of 9 cases are there.

**Rick** (asked for on 2026-12-28) leads Solenya: a person of 3.3 metres in a sheepskin coat, with an apron of steel in front, a
rack of shells on the back, and an MN40GL Mk2 in the hands. Three things to know, and all of them can be found out by looking:

- **One hears Rick first:** a slow tune, hummed, far through the clouds. As long as it goes on, nobody there knows of you.
- **The shells come down behind whatever you hide behind.** The tube goes up with a clank, there is a hollow thump, and 2.6
  seconds of whistling until one lands where you were last seen or heard, 9 to 120 metres away. That is as far as the roof of the
  weather station, from where one could shoot at Rick without an answer until 0.8.1. Whoever keeps moving is
  somewhere else by then, and a roof or a rock above keeps them off. They hurt everybody near, Solenya too, so none is sent where its people are.
- **Within 9 metres there are no shells.** Instead Rick rams (asked for): the shoulder goes down for 0.85 seconds, and then all of that weight
  comes, for 8 metres at most. Whoever is hit sees double for a while, as after a blast. Rick turns slowly on the way, so step aside, and is dazed
  for 2.6 seconds after running into a wall. Whoever is next to Rick also gets the launcher itself, which hits hard and slowly. The apron stops nearly everything from the front. The rack
  behind does not, and what hits it hurts twice as much.
- **So a plan is:** wait for the clouds, come up through them, thin out the guards or get past them, and be behind Rick.
- Rick stays within 18 metres of the camp, and the guards stay with Rick. Nobody comes for those who hold the camp when they are dead.

**A jar of pickles** is always found on Rick. It is only good for selling, for about as much as other rare finds. No
trader has one. Somebody has stuck four toothpicks into one of the pickles, as arms and legs.

### The Quarry

Asked for: **a pit with roads that lead down around it, and mines that sprawl out from its bottom,** dense, for
medium and close range, under a sun like that of a day's work in Texas. 320 by 320 metres, and the pit is 180 metres wide and
32 deep. The places are proposals.

- **By day it is hot and clear:** pale rock, hard shadows, long orange evenings, and no fog to hide in. By night there are stars,
  and lamps at the mouths and the sheds.
- **It is not for snipers,** and there are none. Rock faces, screes, heaps, sheds and machines stand in the way: of any two
  places in the pit about 3 in 100 see each other over more than 60 metres, and from its edge into it about 4.
- **Two roads lead down,** one from the north-west and one from the south-east, each more than once around the pit and always across from
  the other, with ledges between them. Where the rock came down one can climb from one to the next.
- **The mines are cool and dark,** 1020 metres of galleries with six halls. They branch and meet again, so there is nearly always a second
  way. The lamps are few; green ones hang on the two ways up.

| Place | Where | What it is good for |
| --- | --- | --- |
| The bottom | 12 m high, in the middle | The crusher and its shed, diggers, heaps, a pond, and the four mouths of the mines around it |
| The conveyor | From the crusher up to the south edge | A covered way up, narrow, with nowhere to step aside |
| The halls | North, east, south and west of the bottom | Pillars, tubs and crates. Each has at least two ways in |
| The lowest halls | Below the east, at 5 m | Water, pumps, and two cases as far down as it goes |
| The side way | From the north-west of the mines | Comes out on a road in the west wall, 8 m above the bottom |
| The way to the top | From the north hall | Steep, up to the headhouse with its wheel, in the north beyond the edge |
| The yards | On the land around | Office, workshop, huts, a store, roofs for shade, and stone in rows that was cut and never sold |

- **Waves by kills,** from 5 to 18, after half a minute of quiet, and two or three ways out for a minute, at least 90 metres from
  each other. Bandits and raiders on the land and the roads, workers and saws from below, welders from the seventh wave on.
  Wherever a UGV with a mast comes, bandits come too, so that it has somebody to call.
  Everything is in `packs/core/raids/quarry.json`.
- **Raw Tank** comes with the fifth wave, with four guards, and once more with the tenth if he was killed. He is the hardest
  fight there is, and meant to be: whoever runs in is dead within seconds, and whoever fights from cover and takes their time
  can win. Two players split up, and one of them has his back. He turns slowly, and while the bucket is in the ground he looks where he looked.
- **His guards** are as good as elites: a heavy helmet, two level IV plates, rounds that go through armour, and one each of
  Mk4, Saba, Mk7 and C11. The last one fires straight at whoever he sees, every 6 seconds and after a warning of 1.5, and gets
  away from whoever is near. They stay near him, and once he has reached somebody they go round to the sides. When one loads or treats a
  wound, two of them run at one and the others shoot: load behind cover, and before he is near.
- **About as hard as the Dam:** the same kinds, and its elite and flood, but more ways to get around them.
- **Always the same:** the pit, the mines and all that was built. The seed chooses what grows and lies about, and which chests
  are there.

### Weapons

Decided: guns are roughly based on real ones, and there is a variety of shotguns.

| In the game | Roughly based on | Holds | Character |
| --- | --- | --- | --- |
| G9 (pistol) | Glock 19 Gen 5 | 15, 9 mm | Everyone's fallback. Light, weak, takes the red dot |
| Bernard (shotgun) | Benelli M3, short barrel | 5 + 1, 12 gauge | The first shotgun. Stops anything close. Loaded shell by shell, so a reload can be cut short |
| ADD (shotgun) | SPAS-12, barrel cut short | 6 + 1, 12 gauge | The same shells from a heavier gun: slower to raise, kicks less |
| Saba (shotgun) | Saiga-12 | 8 + 1, 12 gauge | The same shells as fast as the trigger is pulled, for the flood at the end. Kicks harder, its magazines are large and slow to change, and it is rarely found |
| SMG9 (submachine gun) | B&T APC9 | 30, 9 mm | Controllable, and eats ammunition. Takes the red dot |
| NovaCain (rifle) | Noveske N4 Gen 4 Infidel, 13.7 in | 30, 5.56 | The shortest and dearest. Quick to load through its wide well. Single shots |
| Giselle (rifle) | Geissele Super Duty, 16 in | 30, 5.56 | The most accurate, for its trigger. Single shots |
| Mk4 (rifle) | Colt M4A1, 14.5 in | 30, 5.56 | The lightest, and the only automatic one. Kicks the most of the four |
| Mk16 (rifle) | Colt M16A4, 20 in | 30, 5.56 | The softest and fastest, in bursts of three. Slow to raise, with a bad trigger |
| HYNA (rifle) | PSA JAKL, 13.7 in | 30, 5.56 or .300 | The cheapest rifle. Kicks harder than the AR-15s, and slow to close. Another barrel makes it a .300. Single shots |
| Canis (rifle) | PSA Olcan, 14.5 in | 30, 5.56 or .300 | A bullpup: a tile shorter, and quick to raise. The slowest rifle to reload, with a poor trigger. Single shots |
| Mk7 (rifle) | SIG MCX Spear, the army's M7, 13.5 in | 20, 6.8 Spicy or 7.62 NATO | Heavy, dear and automatic. Gets through what stops a Mk4, kicks twice as much, and is slower to raise. Its stock folds |
| HUNTX (rifle) | Barrett MRAD, 20 in | 10, 7.62 NATO or 6.8 Spicy | For the far end of a large map. The bolt is worked by hand after each shot, which takes a second. The heaviest and slowest to raise. Its stock folds |
| K47 (rifle) | AK-47, 415 mm | 20, 30, 40 or a drum of 75, 7.62x39 | Hits harder than a Mk4 and climbs more. From safe its lever goes past automatic to semi. The bolt closes on an empty gun, so the handle is always pulled |
| K74 (rifle) | AK-74, 415 mm | 20, 30 or 45, 5.45x39 | The calmest of them, as long as its loud brake is on |
| K74U (rifle) | AKS-74U, 206.5 mm | 20, 30 or 45, those of the K74 | Short and quick to raise. Its rounds are slow, it spreads and it flashes. Its stock folds |
| K9 (rifle) | AK-9, 200 mm | 20, 9x39 | Slower than sound with every round. Silencer is extra. Its stock folds |
| Shaft (rifle) | AS Val, 200 mm | 20, or 10 and 30, 9x39 | Fifteen shots a second that hardly anybody hears. Its silencer does not come off. The rounds fall fast. Its stock folds |
| Threadcutter (rifle) | VSS, 200 mm | 10, or 20 and 30, 9x39 | The same gun in wood, with a scope and a finer barrel, for one shot at a time |
| Thunderstorm (rifle) | OTs-14-4A, 240 mm | 20, 9x39 | A bullpup, a tile shorter than others. Quick to raise, slow to reload, and loud until its silencer takes the place of the front grip |

#### Optics

Dots have their true size, in minutes of angle (MOA): 1 MOA covers 3 cm at 100 metres. A small dot hides
less of what one aims at, a large one is found faster. The size is in the details of each optic, in the
stash and at the trader's, and so is whether it zooms and how far. X sets the optic, also while aiming, with
the left hand; a shot breaks it off. The wheel does the same while aiming, up for closer or brighter, and
stops at both ends, while X goes round. The first three times that one aims with such an optic, a line in the
corner says so.

| Optic | Dot | X or the wheel |
| --- | --- | --- |
| Maelstrom sparq | 2 MOA | bright, dim |
| Red dot | 3.25 MOA | bright, dim |
| Maelstrom venim | 6 MOA | bright, dim |
| Eyeotek holo | 1 MOA in a ring of 68 | ring and dot, dot only |
| Maelstrom hughie | 1 MOA in a ring of 65, with a triangle below | ring and dot, dot only |
| Maelstrom hit eagle, a scope | 1 MOA in a ring of 18, on a cross | 1x, 3x, 6x |
| Maelstrom rasor, a scope | 0.5 MOA in a ring of 9, with lines | 1x, 2x, 4x, 6x |
| Nightfarce attacker, a scope | 0.4 MOA in a ring of 5, on a cross | 4x, 8x, 12x |
| Tripecon reaper, a thermal scope | 1 MOA in a ring, on a cross | 2x, 4x, 8x |

- **The Tripecon reaper** goes right on the rail of a rifle and shows warmth: see [In the dark](#in-the-dark).
- **A scope needs a mount,** a part of its own. There is a quick one, a steady one, a high one, and a heavy one for far shots.
- **A scope is slow to look through and hides what is beside it.** At 1x one still sees a little around
  it, zoomed in nothing. The mouse turns more slowly the closer the zoom is.
- **A second sight sits at an angle** beside the first one, a small dot or small irons. G while aiming rolls the gun over to it in a quarter of a second,
  and back again. It does not zoom, cannot be set, is always for 50 metres and less exact, but the eye is at it much sooner than at a scope. The gun stays with
  it until another one is out or it is taken off. A shot waits until the gun has been rolled over, and that waits for the bolt. Friends see it rolled over.
  It needs a first sight, or a scope, and comes off with that. A new one in its place keeps it.
- **A magnifier stands behind a holo** and brings the target and the ring nearer, about three times. H swings it aside in 0.3 seconds, and back, also
  from the hip. Aside, it only weighs. It needs one of the two holos or the Maelstrom sparq, and comes off with it. It makes aiming slower and shots more exact. A shot
  waits for the swing, and that waits for reloading and the bolt.
- **A scope can be set for a distance,** decided: Page Up for 50 metres more, Page Down for 50 less, while
  one looks through it. The distance stands in the glass, and a shot goes where the cross is there. It begins
  at 50 m in every raid and goes to 600 m on the attacker, 400 m on the rasor, to 300 m on the hit eagle. Nearer than that distance
  a shot lands high: set for 300 m, 5.56 is 13 cm high at 150 m. Without it a shot at 300 m falls 0.4 to 1 m,
  which is only 2 to 4 dots of the picture at 6x, too few to aim over by. Dots, rings and iron sights stay at
  50 m.
- Its dot and cross stay the same size on the glass at every zoom, so their MOA count at 6x.

These are the only names, so nobody has to translate between two.
Folders and ids use them too, in small letters: `g9`, `bernard`, `add`, `saba`, `smg9`,
`novacain`, `giselle`, `mk4`, `mk16`, `hyna`, `canis`, `mk7`, `huntx`, `jukebox`, `xrc`, `shaft`, `threadcutter`, `thunderstorm`. The real makers' names never appear in the game: where one
has to be named, Colt is Gate and PSA is DNA.

- **Take from the real gun:** outline, proportions, how it is loaded and cycled, how many
  rounds it holds, and roughly how fast it fires.
- **Start the numbers from real accounts.** Decided: once the list of guns is settled, an agent
  gathers what owners and reviewers say about each one (recoil, handling, weight, reliability,
  reloading) along with published figures, and notes the sources. Several accounts, not one.
- **Then change them for the game:** damage, recoil and range. Balance and tension come first.
- **The same agent finds reference photos** of each gun from several sides. They are for modelling
  from, kept as links with their source, and never shipped with the game.
- **Own names, no real brands or logos**, in the game or on the models. Makers protect
  those, and some also protect a gun's look, so change details and do not copy exactly.
- **The pistol and submachine gun share 9 mm**, but not magazines. What feeds one is
  missing from the other.
- **Shotguns differ in character, not in power.** Decided: they all do about the same. Damage
  belongs to the shell, and every shotgun takes the same ones, so no shotgun is simply the best one. What sets them apart is look,
  sound, how they cycle, how many shells they hold, and small differences in weight. That
  makes another one cheap to add: a model, sounds, clips and a short file built on a shared base.
- **The four rifles are receivers.** Every part of one goes on the other three, as on the real ones, so they
  are what a rifle is built on. What sets them apart is mostly in the parts that they come with, and a
  receiver itself only decides how it fires, how fast it is loaded, and how it looks. See
  [GUN_PARTS.md](GUN_PARTS.md).
- **Later, as ideas:** a sawn-off double barrel, a worn wooden pump gun.
- **Scale:** 1 voxel is 2.5 mm for guns, so a 17 cm slide is about 70 voxels long. At 5 mm
  the first pistol was too coarse to look like a Glock. All guns
  use it, so they look right next to each other.
- **Worn, not shiny:** bare edges, tape, rust, a mismatched part or two.

#### In the dark

What it is made after is in [research/2026-12-28-night-vision.md](research/2026-12-28-night-vision.md).

- **Goggles** go on the front of a bump, Solenya, combat, rifle or assault helmet, in the stash as parts go on guns. N flips
  them down and up. There are six, and a picture for each tube, so that two look like two:

  | | Tubes | Picture | Weight | From |
  | --- | --- | --- | --- | --- |
  | Hoot 14 | 1 | green, smaller, more noise | 350 g | Magpie, raiders |
  | Hoot 15 | 2 | green | 726 g | Magpie |
  | Hoot 31 | 2 | white | 450 g | Magpie, raiders |
  | Hoot 18 | 4 | white, nearly as wide as the screen | 765 g | Magpie, very rarely a raider |
  | Hoot 20 | 2 | how warm things are | 900 g | Magpie |
  | Hoot 42 | 2 | copper lines around things, and white ones around whoever is warm | 1100 g | Magpie |
- **The Hoot 20 needs no light:** day, night, fog and smoke are the same to it, and a torch does not dazzle it. But it shows no colours,
  no signs, nothing behind glass, and the dead only until they are cold. A red dot is still seen through it.
- **A can that glows** is filled with light in the Hoot 42 as well: copper at first, then nearly white, as the Hoot 20 shows it by its warmth.
- **The Hoot 42** draws the edges of things and leaves out what is between them, so one finds doors, steps and trunks where others only show
  noise, and who is alive at once. Light dazzles it like the rest.
- **One tube leaves an eye free:** beside its picture one sees as without it, a light in the eyes blinds only the picture, and a scope is for
  the free eye, which sees as little as ever.
- **They make much of little light:** a round picture of one colour, with noise where there is hardly any light. Folded
  up they do nothing.
- **Light dazzles them:** a torch that shines into them, a lamp nearby, and the flash of one's own gun. One's own torch
  makes whoever stands in its light harder to see, not easier.
- **Daylight blinds them,** the brighter it is, the more: at dusk the picture is pale, in the sun there is none. In the shade, in dark rooms and
  at night they are of use. It does no lasting harm.
- **A red dot works with them, a scope does not:** through one that zooms everything is blurred.
- **The Tripecon reaper** shows how warm things are, in coarse grey: people bright, heads and hands the brightest, what they wear less so. It
  shows them in the dark and through most of the fog, but not behind walls or glass. Goggles do not help and do not hurt. The dead cool down: half
  of their warmth is gone after 90 seconds. It is heavy, and only for rifles.
- **The Peck 15** is a laser that only goggles show. Without them one sees nothing of it, and neither do enemies.
- **Some raiders in the Forest wear goggles** from the third wave on. Their lenses glow a little. The laser on their
  gun can be taken, but is not drawn while it is theirs, like all lights of enemies. The dark does not hide anybody from them.
- **Friends** are seen with the goggles and the mask that they wear, and the goggles down or up.

#### Explosives

What they are made after is in [research/2026-12-30-explosives.md](research/2026-12-30-explosives.md). They are for what a gun cannot do: whoever sits
behind something, many at once, and doors that nobody wants to be the first through.

- **A blast is strongest in the middle** and less further out. Walls, cars, trunks and crates are cover against it and against splinters. Splinters are like
  small shots, so armour stops them, but not the blast.
  In small rooms a blast is stronger.
- **One that lies near is heard,** and nothing on the screen tells of it: its lever pings off, it clinks where it lands and rattles as it rolls,
  faster and louder the faster it is. Concrete rings, metal is bright, wood is dull, and on soil and grass it is soft and soon lies still. The heavy ones
  sound deeper.
- **It is seen as** a flash, a wave in the air that runs outwards and bends what is behind it, glowing flakes, and dust in the colour of the
  ground that hangs low and is gone after two or three seconds.
- **It hurts everybody,** also whoever threw it and friends. The ears ring for a moment.
- **Whoever is near is dazed:** the view shakes hard, then sways, and the world is seen twice until the two pictures come together again. More explosive means
  more of it, for longer and from further away: two seconds beside the Mk11, half a second for a round that is all splinters. Within the reach of the blast one
  has all of it, further out less, and behind a wall little. It changes nothing about where shots go. "Blast effects" in the settings turns it down or off,
  and the wave with it.
- **Holding the key throws far,** a tap tosses it gently round a corner. It bounces and rolls. With the pin out, one can let the lever go first and wait, or put the pin
  back.

| Grenade | Goes off | Blast | Splinters | Good for |
| --- | --- | --- | --- | --- |
| G5 | after 3.7 s | 3.5 m | few, to 11 m | far: it is light, and one can throw it in the open |
| Mk67 | after 4.5 s | 3.5 m | many and even, to 18 m | anything |
| Mk2 | after 4.8 s | 3 m | few and heavy, to 24 m | armour, from behind a wall. It is heavy, too |
| Mk11 | after 4.5 s | 5 m | none | rooms and tunnels |
| GN | where it hits something, after 1 s in the air | 3.5 m | light, to 10 m | whoever would run away |
| GO | the same | 3.5 m | heavy, to 21 m | the same, but the thrower needs cover |

| Launcher | Holds | Weight | |
| --- | --- | --- | --- |
| MkGL | 6 in a drum | 5.9 kg | One round after the other goes in by hand |
| MN40GL Mk2 | 1 | 2.7 kg | Small. As a part it hangs under a Mk4 or a Mk7 |
| C11 | 3 in a magazine | 12 kg | Twice as fast and much flatter, and a load for whoever carries it |

- **Rounds need some metres:** 14 for 40 mm and 16 for 35 mm. Nearer they only hit, and do not go off.
- **They fall.** Sights of launchers are set for the distance with the wheel, and the wheel's marks say how far.
- **The C11 has two sights to choose from:** a scope that is set by hand, and a ranging scope at three times the price and twice the weight. That one measures
  how far off it points four times a second, also at somebody, sets itself, and shows the distance below the glass. Beyond 600 metres and at
  the sky it shows `---` and stays as it was.
- **40 mm** comes as HE, as dual purpose with a jet for armour, and as buckshot. **35 mm** as HE, armour piercing and with more splinters.
- **No short cut past a boss:** he takes two to four rounds that hit his head, or up to ten that do not. At most a few splinters of each burst
  count for the same limb, and his weak places are only weak to shots.
- **Dear and heavy on purpose:** a round costs more than a magazine for a rifle, and four fill a tile. A launcher takes the place of a rifle on the back.
- **Enemies run from a grenade** that they see near them, and get behind something. There they crouch, look out for the player and shoot
  at whoever they see. They come out after two seconds, or once it has gone off. Some raiders and hunters throw one at whoever stays
  behind something for long. They shout first and lift their arm, and there is time to get away.
- **Enemies with a launcher** raise it for a while before each shot, and are heard. The shot goes where one was then.
- **What was thrown or fired is gone,** at once. On the range there are all kinds without end, launchers too, and nobody is hurt there.

### Changing guns

The first list of parts is in [GUN_PARTS.md](GUN_PARTS.md).

Decided: guns can be changed in the workshop, both how they look and how they work. The rest is a
proposal, to settle when the workshop is planned.

- **A gun is a body with named places for parts, and a part can have places of its own.** A
  handguard holds rails, a rail holds a light. A part says which places it fits, so not everything
  fits everything. What is on a handguard has to
  come off before it, but another handguard can take its place with everything on it.
- **As deep as Tarkov's**, decided: down to the trigger, bolt and charging handle, with at least two
  parts for every place. Inner parts are felt and heard rather than seen. The submachine gun is the example:

```mermaid
flowchart LR
  body["Body"] --> barrel["Barrel<br/>short, standard, long"] --> muzzle["Muzzle<br/>brake, suppressor"]
  body --> guard["Handguard<br/>short, long"] --> side["Side rails"] --> light["Light, laser"]
  guard --> under["Lower rail"] --> fore["Foregrip"]
  body --> top["Top rail"] --> sight["Red dot, iron sights"]
  body --> grip["Pistol grip"]
  body --> stock["Stock<br/>folding, fixed, none"]
  body --> handle["Charging handle"]
  body --> inner["Inside<br/>trigger, bolt, recoil spring"]
  body --> mag["Magazine<br/>short, standard, long"]
```

- **Guns come with stock parts**, which can be taken off, sold and replaced, and others only add something,
  such as a sight or a grip under the handguard. Decided: without a part that it needs, a gun lies on
  red, says what is missing and cannot be fired.
- **Parts fit where the real ones do.** What is made for one gun goes on that one only, and says so in its name, such as
  the Hoagie grip Saba. What goes on a rail goes wherever there is one. What was found on each is in
  [research/2026-12-28-what-fits-what.md](research/2026-12-28-what-fits-what.md).
- **Some parts need another one first, and some cannot be together.** A silencer locks onto its own muzzle device, a sight on
  the Bernard needs a rail, a DTT does not work with a light bolt. The details of a part name what it needs, in the order in
  which to buy and fit it, and what has to come off. Whoever tries it anyway is told the same.
- **What others need takes those along.** Before a part comes off, the game says what comes off with it, and all of it
  is laid down beside each other. Without room for everything, nothing comes off, so that nothing is ever lost.
- **Small parts do small things.** A bigger charging handle clears an empty gun a little faster. A
  part that would change nothing you can feel counts as looks, and says so.
- **Everybody can see what fits what.** The details of a part, a magazine or a round name all guns that
  it fits and those of them that you have. Hold or point at a part, and the guns and places that it fits
  light up: green where it goes on at once, yellow where something else has to come off or go on first. A click on an empty place on a gun tells what you have for it and what a trader sells; "What else fits
  here" in the menu of a part does the same for its place. In a trader's list, what fits none of your
  guns is dim. What is refused names the gun and says why, such as another calibre, or
  all that has to come off and go on first, in that order.
- **The window of a gun names its places.** A part that is pointed at lights up, and its name is below the gun. Only
  empty places have a +. Small parts have a dot while the pointer is on the gun, and what waits for another part
  has a faint + once the place of that one is pointed at. A click chooses a place, and "Take it off" below its list does
  that. What only traders have is behind one line, and says who sells it.
- **The Mk7, the Jukebox and the XRC share their magazines**, decided, and each comes with its own: 20 rounds; 18 that are quicker to
  change and to aim with; and 22 that weigh more.
- **Magazines that come with other rounds** are in a trader's list for a gun too, if it takes them with its own: "Unload it,
  load 8.6 BLK". They do not count as fitting before that.
- **Rails are one standard**, decided: everything for a Picatinny rail fits every one of them, on top, below and at both sides.
- **A rail is a row of slots**, one every 10 mm. A part takes as many as it is long, and as many parts go on as there is room for. What
  each does to the gun only counts once of its kind, but everything weighs.
- **Handguards with holes** (Em-lock, Keymood) have no rail until a section of it is bolted on.
- **The gun stays at the shoulder**, so a sight further ahead is further from the eye. Real scopes are made for an
  eye 84 to 102 mm behind them, so the gunbench puts none closer than 82 mm, and says so of one that is. Without goggles the eye gets close to a
  scope wherever it is. With goggles down the head stays back, at most 3 cm further than usual, and looks through the
  scope from behind them: its glass is smaller, and shows what the goggles show. They need 13 cm. A short scope has those in its
  usual slot on every gun, a long one a few slots further ahead. If a sight is too close, goggles go up by themselves while one
  aims, and the game says why. Who has only one tube takes the other eye then. The details of a gun and the
  ghost at the gunbench tell whether they fit, and how many slots are missing.
- **The other hand holds the grip wherever it is**, and only as far ahead as an arm gets.
- **Whoever had parts from before this** has all of them still. A part on a gun became the version for that gun, and got what
  it needs. What goes nowhere on that gun any more lies in the stash, and if that is full and so are the bag and the vest,
  its price was paid back.
- **How it works:** a longer barrel reaches further and is slower to raise, a stock tames recoil, a
  shell holder makes reloading quicker. Every part gives something and costs something.
- **How it looks:** paint, tape, wear and engraving change nothing else, so they are safe to be generous with.
- **The radar diagram shows the change before you make it:** the gun now, filled, and the gun with
  the part, as an outline.
- **Parts are loot**, found in raids and lost with the gun when you die, unless insured.
- **Simple swaps, such as the red dot, need no workshop.** They are done in the stash.
- **Spare shells on a shotgun are an attachment**, decided. A shotgun starts without
  them. The holder goes on the `side` point, fits the Bernard and the ADD, and gives quicker reloads for
  a little more weight.
- **Shotguns stay about equal in power.** Parts change their character, not the damage of a shell.

So from now on guns are modelled in separate parts, which animation needs anyway.

### Showing stats

Decided: a gun's stats are shown as a **radar diagram**. In the stash, in a raid and on bodies,
F shows them beside the stash, or a right click on a thing and "Details"; a gun has its window for that. Decided: nothing opens by itself
while the pointer lies somewhere, as that is in the way while thinking.

- **The details are a panel in a fixed place,** and the stash can be used beside it. It is about whatever was pointed at or
  chosen last, until F hides it. First come at most six numbers, green if they are better than with what is worn or
  fitted now and red if they are worse, then what the thing goes on and what has to be done first, and then the
  rest. A click on it shows the thing large. It has small letters of its own, six pixels high.

- **Everything says what it is.** Guns, rounds and armour have a diagram and numbers, parts say what
  they change and whether that is good, and the rest has a description.
- **Armour** has four axes: its level, how long it lasts, how light it is, and its pockets. A carrier counts
  with the plates in it, and says for front and back what is there. Points left are on its tile.
- **Inspect.** Right-click a thing and choose "Inspect" to see its model large, with everything that is
  fitted to it: drag to turn it, drag with the right button to move it, and use the wheel to get closer.
- **A gun has one window for all of it**, "Inspect", also by clicking twice or with F, which closes it again: a window that can be moved, with
  the gun and its places in the middle, and its numbers and diagram on the right, which stay as they are. On the left is what
  is pointed at or chosen: what it changes, and what has to be done first. That column is only there while there is
  something to tell of, and the window grows to the left for it. In a narrow picture it takes the place of the numbers. While
  something is dragged, whatever is not needed for that goes out of the way. "Look closely" shows the gun large.
  The places of the gun are marked. Parts are dragged into it and out of it, or a place is clicked and a part chosen, which
  shows what gets better or worse before it is fitted. A part that has to come off first is lit up in yellow, and a gun
  that refuses a part for that opens its own window.
- **Papers are held up to be read** instead, pixel for pixel. In a raid it goes on meanwhile.
- **Not for what has not been found yet**, on a body that is still being searched.

How the diagram of a gun works:

- Six axes, always in the same places so that a shape can be learnt: damage, range, fire
  rate, handling, control (of recoil) and capacity. Further out is always better.
- **Two can be laid over each other:** the one that is looked at filled, the one that is worn as an
  outline. That goes for armour too.
- **Worked out from the gun's own data**, with what is fitted and loaded, never typed in by
  hand. So the diagram cannot disagree with the gun, and guns from other packs get one too.
- The scale is fixed, not stretched to the best gun you own. Exact numbers are shown beside it.
- Drawn in whole pixels at the game's resolution, like everything else.

### Animation

Rigid voxel parts turning on joints, never bending, held at about 12 poses a second like
the rest of the look. The camera, and a gun being aimed, reloaded or looked over, always move
smoothly: only firing and characters step.

| What | Moves | Made as |
| --- | --- | --- |
| Guns | Slide or pump, trigger, magazine, ejected casing | Clips: fire, fire the last round, reload, reload from empty, check magazine, draw, put away |
| Your hands | Holding, reloading, turning the selector; later bandaging, searching, opening the secured container | Code: a pose for each thing held, that follows the gun's own clips |
| Gun sway, recoil, walking bob, leaning | The whole gun | Code, so it answers to injuries, weight and tiredness |
| Enemies | Idle, walk, run, notice, wind-up, attack, hurt by limb, die | Clips, with the head turned by code towards what it hears |
| Other players | Walk, crouch, lean, aim, reload, heal, die | Clips, upper and lower body apart |
| World | Lift, shutters, vents, fans, lamps | Clips |

- **Your arms look like everybody's:** as blocky as the bandits, in the shirt that you chose. Hands are bare
  until one puts gloves on, which are bought or taken from others, and then one sees those. The
  hands of bandits and raiders are the same ones, and bare once somebody has taken their gloves.
- **Animation shows information.** A slide locked back means empty. A boss who stamps, or
  barrels that turn, are the warning. A limp shows which leg to finish, and whoever is bent over and heaves is nearly dead.
- **The rules own the timing, not the clips.** A reload takes as long as its data says, and
  its clip is stretched to fit, so the rules need no animation and nothing can be
  skipped by a broken clip.
- **A reload has stages:** magazine out, magazine in, slide forward. Interrupted, it stays
  at the last finished one, and the gun shows it.
```mermaid
stateDiagram-v2
  direction LR
  Ready --> NoMagazine: magazine out
  NoMagazine --> Loaded: magazine in
  Loaded --> Ready: slide forward
  note right of NoMagazine
    Interrupted, the gun stays
    at the last finished stage
  end note
```

- **Clips carry markers**, such as `magazine_out`, for sounds and effects.
- **Bob and shake have sliders**, beside those for wobble and swim.

## The workbench

Decided: the workshop can make the stash larger. It is hard, but not too hard, and each upgrade
needs a level of crafting. The numbers are a proposal, to be balanced by playing.

| Upgrade | Crafting | Takes | Tiles |
| --- | --- | --- | --- |
| At the start | | | 130 |
| Extra shelf | 4 | 5 scrap, 3 nuts and bolts, 1 wrench | 160 |
| Second locker | 5 | 8 scrap, 6 nuts and bolts, 2 welding rods | 200 |
| Wall racks | 6 | 12 scrap, 8 nuts and bolts, 4 welding rods, 1 cordless drill | 250 |
| Locked cage | 8 | 15 scrap, 10 nuts and bolts, 4 wiring, 6 welding rods, 2 cordless drills | 310 |
| Range | 3 | 4 scrap, 3 nuts and bolts, 1 wiring | the range opens |
| Gunbench | 4 | 6 scrap, 4 nuts and bolts, 1 wrench | the gunbench opens |
| Radio | 6 | 4 scrap, 3 wiring, 1 car battery, 1 antenna | the market opens |

- **One after another.** Each part of the stash needs the one before. The range, the gunbench and the radio need none, and nothing needs them.
- **The level of crafting is Intelligence.** Whoever puts every point there has 4 after 100
  experience, 5 after 300, 6 after 600 and 8 after 1500. One that wants to be strong or quick too
  waits longer.
- **Materials come from bodies.** Bandits have scrap, wiring, wrenches, and nuts and bolts. Only raiders
  have welding rods and drills, so the later upgrades need the later waves. No trader sells them.
- **The radio takes two things of its own.** A car battery is in about one of thirty cars, one of nine vans and one of five
  lorries, and one in five machines has one. An antenna is rare: one in five of the machines with a mast has it, one of thirteen
  lorries and one of twenty vans.
- **How many raids that is,** if every body is searched: in the factory about 4, 5, 7 and 9 for the four when one
  leaves after the second wave, and about 2, 3, 4 and 4 when one stays for the third. Dying on every
  third raid makes it half as many again. The range takes about as many as the first shelf, and both together
  take 6 and about 3.
- **What counts** is what lies in the stash, the backpack and the pockets, and it is taken in that
  order. What is worn or fitted to something is never used up.
- **The page says why not:** the level needed and one's own, how many of each there are, and what
  has to be made before. Making uses things up, so it is chosen twice.
- **It is saved at once**, what was used up and what was made together, so that a crash cannot
  take one without the other.

## The gunbench

Decided: a place in the Workshop where a gun is put together at leisure, closed until it is built at the workbench.

- **The gun is seen as in its window** in the stash, with the same places, names and rules. A click on a part or
  a + lists what can be there now, and a click on one of those tries it.
- **Trying is free.** The numbers and the price change, and nothing else does until **Build** is chosen. Then all of it is
  done or nothing: no money goes for half a gun.
- **Only what can be had is listed**: what is on the gun, what one has loose, and what is sold now. What is on
  other guns is never taken.
- **What a part needs first is added**, what is in its way comes off, and the list says so beforehand. The numbers before and
  after are told with all of that.
- **What is loose is used first**, and only the rest is bought, from whoever asks the least. What comes off goes to the stash. If there
  is no room for it, that is said and nothing is changed.
- **Before it is built** there is a list of what is bought and for how much, what one had, and what goes to the stash. Every name
  is there as a whole, on two lines if it has to be, and the wheel moves a list that is longer than its room.
- **Presets** are guns that are kept under a name, up to 24, and can be renamed and deleted. One click puts one on the bench: on the
  gun that is there if it is of that kind, or else on another of them, or on a new one. If something of it is not sold, too dear or not
  in the game any more, the bench says what, and builds nothing. They are kept with the stash on this computer.
- **It works without a mouse too.** Up and down go along the guns, the presets and what can be done with them, down to Build, and Enter
  does it. Left and right go along the places of the gun, and then up and down along what can be there. Escape goes one step back.
- **Smart placement.** A click on a rail shows it closely, with a button (F). Parts are then dragged along it, and a ghost snaps from slot
  to slot. It is red where the part cannot be, and says why: what is in the way, the end of the rail, or a grip that no arm gets to. Good
  spots are marked, "Place all for me" takes them, and a line says if goggles go up for a sight there. Left and right go a slot, up and down to
  the next part. Designs and presets keep the slots.
- **Rounds are no business of the bench.** A preset only knows which magazine it is. One that is on the gun already stays with whatever is in
  it, of loose ones the fullest is taken, and one that is bought is sold with rounds in it, which are paid for and stay in it. One that comes off keeps its rounds.

## The range

Decided: a place to try out the guns one owns, in the bunker that the menus show, reached from the Workshop and closed until it is built at the workbench. What is
not owned cannot be tried, and nothing is for sale there.

- **It works on a copy** of the stash. Nothing done there is saved: no rounds, wear, parts, experience or
  statistics. It is no raid, so closing the game there costs nothing. That it was built is all that is kept.
- **Rounds are free**, and every kind that fits the gun can be chosen.
- **It is a tunnel** more than 300 metres long and 13 wide, with the walls, pipes and lamps of the control booth. One shoots
  from behind a bench of boards, or lying beside it, and a bank of sand at the far end is brightly lit. Every round of every gun
  passes below the ceiling as far as that.
- **The lane** has boards at 10, 25, 50, 100, 200 and 300 metres. At 15 metres stand six targets shaped like people: one
  without armour, and one for each level. More stand up to 300 metres away, and three ride from side to side on rails.
- **They are hit by the rules of a raid**, with the health of a player, armour that wears, and weak parts. They never shoot back.
- **What a hit did** is told in the corner, for the last four: the target, the distance, the part of the body, the
  damage, what the armour stopped and what it has left. Once one is down it says after how many shots and how long.
- **Compare guns** has a line for each of the last eight pairs of gun and round.
- **One is alone there**, also with a party. The others see one in the lounge, and when their raid is called the range closes and one goes along.

## Menus

The menu is a place, not a list over a picture: a cramped control booth above the pump
hall, seen through the same low-resolution camera, which moves between things in the room.

Decided: the main menu has these items, in this order. Terminal was added later; its place in the
list is a proposal.

1. **Play**
2. **Workshop**
3. **Terminal**
4. **Settings**
5. **Exit**

Anything that does not exist yet can still be chosen. It opens a screen with its name, "WIP" (work
in progress), and a **Back** button. Nothing is hidden, greyed out or silently does nothing.
The one exception is **Range**, decided later: it is grey until it is built, and says so.

| Screen | In the booth | What it does |
| --- | --- | --- |
| Splash | Not there yet | The crying bun of Qinbeans, for three seconds or until any key or click. Only when the game starts |
| Title | A flickering monitor | Press any key |
| Main | The desk | Play, Workshop, Terminal, Settings, Exit |
| Play | The desk, closer | The Tunnels, The Arena, Back |
| Maps | The map on the wall, beside the lockers | Where to go: see below |
| Lounge | The locker room by the lift | Where you get ready for the mode you chose. See below |
| Workshop | The workbench | Stash, Workbench, Gunbench, Range, Back. The gunbench and the range are grey until they are built, and say where that is done |
| Gunbench | The workbench | A gun with its parts, what it would cost, and guns that were kept under a name (see The gunbench) |
| Range | A tunnel behind the booth | Escape: Back to the lane, Rounds, Set up the targets, Compare guns, Settings, Leave (see The range) |
| Workbench | The workbench | The upgrades of the stash, and what the chosen one takes and gives (see The workbench) |
| Terminal | The computer's screen, up close | Three tabs: Traders, Market and Character. See below |
| Stash | A locker, opened from the lounge and the workshop | Tile grid of what you own beside what you are wearing (see Inventory). Fit a sight |
| Org | A noticeboard in the lounge | Create, join, leave; who is online |
| Settings | A fuse box | Video, interface (window, FPS limit, FPS counter, compass), sound (sliders for Master, Music and SFX), keys (all that a raid needs, in three groups; a key that is taken changes places), comfort |
| In a raid | Your own hands | Tab opens the backpack **without pausing** |
| Escape in a raid | Text over the picture | Resume, settings, give up (counts as dying) |
| Report | A clipboard | Waves, kills, kept, lost |

Decided: **nobody leaves by accident.** Many did, by clicking twice or by pressing Escape once too often.

- **Exit asks once more** in its own row, and so does putting all keys back to the usual ones. Choosing another row forgets it.
- **Back and Exit are only as wide as their word,** so that a click beside them does nothing.
- **What has just come up does not take a second click** in the same place, or a second Enter, for 0.4 seconds. A click anywhere else counts at once.
- **Escape goes one step at a time:** first it lets go of what is held, then it closes a list, then a window, then the details, and only then the page.
- **Ready stays where it is.** What one may regret stands below the rows in red, so that a new warning moves nothing. Whoever has no gun finds
  Stash marked there, and not Ready.
- **A click on a setting changes it,** wherever on its line, as Enter does. Only a click left of the middle of its value turns it down.
- **A name that is suggested** is gone with the first letter that one types.

Decided: choosing either mode asks **where to go**, on a picture of the region from above at dusk,
and then opens the lounge.

- A dot and a name for each map, dotted lines between them, and a dashed frame around the chosen one.
  A line below the title says what it is like there.
- **A lock marks what cannot be played yet.** Choosing it opens the WIP screen, like everything that does
  not exist.
- Up and down go through all of them, left and right to the nearest on that side, and the mouse works.
- **The last one is chosen already** the next time.
- **A clock** at the top right says what time it is out there, and in how many minutes it gets dark or light. A raid begins at that
  time: see Night and day.
- The picture is made by `art/maps/make.py`; the maps on it are data.

| Map | What it is |
| --- | --- |
| Factory | Indoors, tight and dark |
| Forest | Outdoors, among trees |
| Dam | Outdoors, dark and narrow below |
| Moor | Outdoors, a kilometre long. One is hunted |
| Carpathia | A mountain, with thick clouds that rise and sink |
| Quarry | A pit under a hot sun with two roads down into it, and mines at its bottom |

The **lounge** is like Tarkov's screens before a raid. What is
in it is a proposal:

- The mode's name, the map, and your character wearing what you will take in.
- **Stash**, to change it.
- **Insurance**, and warnings such as "no magazines for this gun".
- **Who is coming:** you, and later the Org members you invite, each marked ready or not.
- **Ready**, which starts the raid, and **Back**, which returns to the maps.

Decided: **a loading screen follows Ready**: the name of the map, a tip, and a bar that keeps moving,
with the lockers behind it.

Both modes use the same maps and the same lounge. Ready in The Tunnels goes to the chosen map, and in
The Arena it opens the WIP screen. Org is WIP until phase 6.

Decided: **the stash opens from the workshop too**, and it is the same stash. Back returns to where
you came from.

### The terminal

Decided: buying and selling happen on the booth's old computer. The camera moves in until its screen
fills most of the picture, and it feels like getting into a system you should not be in. Three tabs
are at the top: **Traders**, **Market** and **Character**. The rest is a proposal.

- **It stays a computer.** The edge of the monitor is always in view, the glass is curved and has
  scanlines, and the booth's lamp glints on it. Text is green; amber marks a warning.
- **It has a rhythm:** a short start-up of scrolling lines the first time, skipped by any key; text
  that types itself in quickly; a blinking cursor; clicks and a hum. It never makes you wait, but until
  the camera is there and something can be read, only Escape does anything.
- **A desk** (decided): what a trader sells is one page. Their types are on the left, twelve
  things at once are in the middle, and the chosen one is beside them: large, turning slowly, with its
  size in tiles, what matters most about it, what it fits, how many of it you have, and a button with its
  price. No page comes before that. How much money you have is always at the top right.
- **Pictures, not only text**, decided: you always see what you are buying. Everything on the list has a
  small picture; magazines and rounds are their still pictures.
- **Details stand side by side** (decided): right-click a row or press F, and the thing is shown
  beside what is in its place now: a sight beside the one on your gun, a magazine beside the one in it, a
  helmet beside the one that you wear. Every number is there for both. Guns, rounds and armour have their
  diagram in place of the second picture, with the outline of the other one. Below is every gun that a part
  fits, and yours are lit. A part that needs another one first says which. One goes along the list and
  buys or sells there too, and Escape, F or a click closes it.
- **What fits your own gun**: G lists only what goes on the gun that you wear, then on the second one, then
  everything again. It stays so with every trader who has something for it. In every list a full mark is
  beside what goes on something that you wear, and an empty one if you only own that. What fits nothing of
  yours is dim. A part that needs another one first is there too, and says so. The page of the traders
  says how many of their things go on your guns.
- **A click only chooses**, decided. A second click on the same row, its button, or Enter buys or sells.
- **Pictures come from the real models**, drawn by the game, so a gun shows the parts it has and things
  from other packs get a picture too. They belong to the screen: few colours, dithered, and drawn in
  line by line, quickly. Things keep enough of their own colour to be told apart.
- **Traders have a picture too:** a bad, frozen camera image that never quite shows a face.
- **Tabs are part of the text**, such as `[ TRADERS ]  MARKET`, and change with a click, Q and E.
- **Types on a list**, decided: beside it are ALL and the types of things that are on it, such as GUNS,
  AMMO, MAGS, SIGHTS, MUZZLES, BARRELS and GRIPS, for buying and for selling. A and D, the arrow keys or
  a click choose one. If there are more than have room, the last line leads to them. A type that has been
  sold out stays open and empty (decided), so that nothing else comes under the hand of whoever goes on.
- **A list is found as it was left:** what each trader sells and takes keeps its type, its place and what
  was chosen for as long as the game runs, whatever was opened in between.
- **Tab goes from buying to selling and back**, and Escape leads to the traders.
- **Keys go along a long list:** up and down, on and on while they are held; Page Up and Page Down, at last
  to the first and the last row; Home and End. The pointer alone chooses nothing.
- **Mouse and keyboard both work**, as in the other menus. What the keys do is at the foot, and can be
  clicked. There are no commands to type.
- **Traders** are strangers: a call sign, what they deal in, and a line or two of talk. Each
  buys and sells its own kind of thing. They sell the basics, buy your loot, and one sells insurance.
- **Buying and selling** (decided) is for money, called CR, which is kept with the stash. A
  new player has 500. What is bought goes into the stash at once:
  magazines full of ball, guns with a full magazine and the parts they come with, and loose rounds onto tiles that have
  room first. The list stays open, to buy again. Sell lists only what lies on the tiles of the stash
  and what that trader takes, with things that are the same on one row. Guns, and things with
  something on them, are chosen twice. So is whatever comes to the chosen row when the last of a thing is
  sold: who goes on pressing sells nothing else. Shift with Enter, or a button of its own, sells all that
  is the same at once. The numbers below are a proposal.
- **A thing is worth** what it costs new, and its rounds in proportion, and everything fitted to it.

  | Trader | Sells | Buys | Asks | Pays |
  | --- | --- | --- | --- | --- |
  | NIGHT NURSE | medicine | medicine | 100% | 50% |
  | FOREMAN | guns, magazines, rounds, parts | the same | 100% | 40% |
  | BABUSHKA | Solenya guns, their magazines, rounds, parts | the same | 100% | 50% |
  | MAGPIE | helmets, vests, backpacks | everything | 110% | 30% |
  | ACTUARY | insurance, which is WIP | nothing | | |

- **BABUSHKA** (decided) sells what is Solenya, and FOREMAN does not: he only takes it. She deals with nobody who has less
  than 5 charisma, neither selling nor buying, and pays more for such things than he does. What is hers is tagged `solenya`.
- **Charisma opens traders and what they sell** (decided). The number is in the trader's own file, as `sells` by the
  charisma that each thing takes. What is closed is on the list all the same, dim, with a lock and what it takes where the
  price would be, so that there is something to look forward to. The gunbench only shows what can be bought or used. Whoever
  has a gun can always buy its usual magazine and rounds, wherever the gun is from. Things that are found are not limited,
  and the market does not ask: it takes a radio instead. The table is a first try, to be balanced by playing:

  | Charisma | FOREMAN | MAGPIE | BABUSHKA |
  | --- | --- | --- | --- |
  | 0, from the start | G9, SMG9, Bernard, Saba, their parts and usual magazines, ball, hollow points, buckshot, slugs | Hard hat, helmet, soft armour, slick carrier, inserts up to IIIA, small bags, Tin | closed |
  | 5 | Mk4, Mk16, NovaCain, their parts, 5.56, dot sights, silencers, lasers, somewhat larger magazines, grenades | Plate carrier with level III, bump helmet, hiking pack, rucksack, Lockbox | K47, K74, K74U, K9, their parts and covers, 7.62x39, 5.45x39 and 9x39 ball, tracers, Kobold dot, silencers, the Solenya helmet, the grenades G5, GN and GO |
  | 7 | Giselle, HYNA, ADD, Jukebox, XRC, .300, 8.6 BLK, 7.62 NATO, green tip, scopes, magnifiers | Combat and heavy helmets, assault carrier, level III+, night vision with one or two tubes | Shaft, Threadcutter, Thunderstorm, their parts, 9x39 heavy and sniper, scopes, the largest magazines but drums |
  | 9 | Mk7, Canis, HUNTX, 6.8 Spicy, all that is armour piercing, the thermal scope, drums, launchers with their rounds | Heavy suit, level IV, rifle and assault helmets, goggles with four tubes, for warmth or for outlines, expedition pack | The K47 drum, all that is armour piercing |

- **Market** is players selling to each other. Without a connection the tab says NO CARRIER.
- **It takes a radio** (decided), which is made at the workbench with 6 points in Intelligence. Until then the tab says NO RADIO YET and
  what one takes, and nothing can be bought or offered. Whoever has something on sale already still sees it under MY OFFERS, is paid
  for it, and can have it back. Once it is made it stands on the desk beside the monitor, with its battery and antenna.
- **Whether it fits into your stash** is not seen beside the list yet. Still to come.

On screen in a raid: almost nothing. Stamina and injury icons fade in when they change;
a hold-to-check for the magazine; the lift's countdown on the lift itself.

### Character

Decided: a tab in the terminal, "think RPG", with a radar diagram of six stats.

| Stat | Each point |
| --- | --- |
| **Strength** | 5 kg more without being slowed. The first three give 15 kg, and all ten 50 kg (asked for). A kit with the heaviest armour and a rucksack is some 36 kg |
| **Dexterity** | Guns come up, aim and reload 4% faster, and kick and spread less |
| **Agility** | Walks and runs 3% faster |
| **Stamina** | Sprints a second longer. The first three give 9 seconds. All breath comes back in about 10, however much it is |
| **Intelligence** | Allows a higher level of crafting: see The workbench |
| **Charisma** | Opens traders, and more of what each of them sells: see below |

- **Every stat starts at 3 and ends at 10,** but for charisma: nobody knows you yet, so that starts at 0 (asked for). Each level gives one point to spend, and nothing takes
  it back, so Enter, or the button below the figure, asks once more. A click on a stat only chooses it.
  Beside each is a box for every point that it can have, and below what it does now and with one more. The first level needs 100 experience, and each one after it
  100 more than the last.
- **Experience comes from kills.** How much is in the enemy's own file.
- **Every kilogram too many costs 3% of one's speed,** down to half. The lounge and the stash show
  what one carries. The numbers are a first try, to be balanced by playing.
- **Records** are a page of their own: raids and escapes, deaths, kills, distance, things looted, time.
- Dying takes neither experience nor points.
- **One page, with your own figure always at the right** (decided). On the left are its parts:
  STATS and RECORDS, a line, then FACE, HAIR, SHIRT and PANTS. A and D, the arrow keys or a click choose
  one; Q and E still go to the other tabs.
- **The figure works like inspecting a thing**, decided: it has on what you wear, with your real gun and
  its parts. Drag turns it, right drag moves it, the wheel gets closer. F shows it large, over the
  computer, with a list of what is on it; Escape, F or a click beside closes that. G takes the gear off
  it, only there, to see the clothes. It breathes, but does not turn by itself.
- **Shirt and pants are chosen apart** (decided), and any shirt goes with any pants: the
  belt belongs to the pants. For FACE and HAIR the figure is seen from close by and without its helmet.
- **A look is tried on first:** the chosen one is seen on the figure. A second click, Enter or WEAR puts it
  on, and whoever leaves before that has changed nothing.
- **Looks change no numbers and are never lost**, decided. They are kept with the character, on this
  computer only: they are in no message and no recording. Your shirt is on your own arms in a raid, and
  the skin of your face on your bare hands.
- **To come** (decided): looks that are earned, such as by getting out ten times, boots, and single pieces
  of what bandits and raiders wear, but never a whole outfit of theirs. So far all there are are free.
  The slick and the assault carrier, the chest rig and the other bags are not seen on the figure yet, nor is the second gun.

## How it is built

A Rust game on beam, as a Cargo workspace. The rules are a crate of their own that cannot
even reach the engine, because multiplayer depends on that split:

```
crates/backup-sim/src/   the rules; no window, no sound, no beam
  level/       voxel levels, collision, spawn points, finding the way
    rooms/     the levels: the factory, the forest, the dam, the test room
  party/       the players of a raid, and one's own ahead of the answer of a server
  player/      movement, injuries, inventory
  weapons/     guns, magazines, recoil, hits
  enemies/     senses, behaviour, kinds
  raid/        waves, lulls, loot, extraction
  stash/       what is owned, insurance
  orgs/        members, and who is a rival
  content/     loading and checking packs
  protocol/    player commands in, snapshots and events out
  wire/        all of that as few bytes, to be sent and read again
src/                     the game: shows the rules and feeds them input
  main.rs      cli/       arguments, including --frames and --shot for tests
  config/      settings, key bindings, constants
  trade/       what may be bought, sold and moved at home, for the game and for a server
  loot/        every thing in a raid, once: who has it, what was asked for and what is told
  raid/        playing one here: input, the fixed step, what is shown
  net/         playing online
  render/      the PS1 shaders, view, lighting
  menus/       one directory per screen
  audio/       mixing, distance, footsteps
  logging/     the logger thread (LOGGING.md)
  storage/     settings, and a raid result not yet sent
  utils/
launcher/                the launcher (LAUNCHER.md)
packs/core/              all content: weapons, creatures, items, waves (CONTENT.md)
schemas/                 a JSON schema for each kind of content
tools/                   scripts for development, such as drawing textures and plans of levels
```

- **A raid alone runs the same rules inside the game**, with one player. They take `Commands` (move, look,
  fire) from each player and give back a world state and events. The game never changes
  the world directly. Build it so from the first step: adding it later is a rewrite.
- **The rules are repeatable:** the same seed and commands give the same raid, bit for bit.
  No clock, no unseeded randomness, no order that depends on a hash map. Test for it.
- **The game is open source and the backend is closed** (decided). The backend's code and plans
  are not in this repository.

- Rules run at a fixed 60 steps a second, apart from drawing, so they can be tested
  without a window and do not change with the frame rate.
- Weapons, creatures, items and waves are JSON in packs that anyone can add to
  ([CONTENT.md](CONTENT.md)). No weapon or creature is named in the code.
- Logging goes through a channel to its own thread, from the first test room on.
- `--friends N` brings up to three made-up friends into a raid on one computer, to look at them and to try things. They stay with one
  and fight, or stand in a row and do what `--friends-act` says.
  With `drop` in it they put down their helmet, and are drawn anew: `--friends-act 95:drop --act 80:light` shows whether torches
  leave them whole.
- As in Dungeon and Friends: `--frames N` closes after N frames and `--shot PATH` saves a
  picture, so an agent can check its own work. This game's shots must include the HUD.

## Not in the first version

Traders with quests, insurance, attachments other than the red dot, and changing guns in the workshop.

## Decided

- Death takes everything outside the secured container; insurance may return some of it.
- No crosshair, and no setting for one. A dot comes only from a fitted optic.
- The picture fits the screen, in a borderless fullscreen window by default.
- Guns are roughly based on real ones, and they, creatures and players are animated.
- The title is **Backup**; the crate and folder stay `backup`.
- It plays like a small-scale Tarkov, in voxels, with PS1 shaders and textures.
- Multiplayer is in by v1: The Tunnels (PvE) and The Arena (PvP with AI), with Orgs.
