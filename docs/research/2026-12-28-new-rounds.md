# 9x39, 7.62x39, 5.45x39 and 8.6 Blackout

Research notes by an agent on 2026-12-28, on four calibres for 0.7.0, and how they compare with the rounds that are there. The guns
are in [2026-12-28-new-guns.md](2026-12-28-new-guns.md). Only about what finished rounds do.

**How to read it:** codes such as [r1] are links, listed at the end. Read through a page summariser, so a figure is as good as that
summary. **[one]** is a single source, **[seller]** somebody who sells it, *(s)* was only seen in search results. "Estimate" is mine.

## What the sources say

| Round | Bullet | Speed | Energy | Whole round | Gets through |
| --- | --- | --- | --- | --- | --- |
| 9x39 SP-5, ball | 16.1 to 16.8 g [r1] | 280 to 320 m/s, measured 276 [r1][r2] | 658 to 860 J [r1] | 23 g [r3] *(s)* | 5 mm of steel at 100 m, nine times in ten [r4] [one] |
| 9x39 SP-6, armour piercing | about 16 g [r1] | 280 to 305 m/s, measured 282 [r1][r2] | 754 J at 305 m/s [r1] | 23 g [r3] *(s)* | 7 mm [r4] or up to 8 mm [r1] of steel at 100 m, 30 layers of Kevlar at 200 m [r1]. A level IV plate stops it, with a dent [r2] [one] |
| 7.62x39 57-N-231, ball with a steel core | 7.9 g | 718 m/s | 2,036 J | 16.3 g | 6 mm of mild steel at 300 m [r5] |
| 7.62x39 7N23, armour piercing | 7.9 g, a core of 3.6 g | **not found** | **not found** | **not found** | "Over three times" the ball round. A 6B5 vest up to 250 m [r5] [one] |
| 5.45x39 7N6M, ball with a steel core | 3.43 g | 880 m/s | 1,328 J | 10.5 g | 6 mm of mild steel at 300 m [r6] |
| 5.45x39 7N22, armour piercing | 3.69 g | 890 m/s | 1,461 J | 10.75 g [r6] | 5 mm of armour steel at 250 m [r7] *(s)* |
| 5.45x39 7N24, dearer still | 4.15 g | 840 m/s | 1,464 J | 11.2 g [r6] | the same at 350 m [r7] *(s)* |
| 8.6 Blackout, slower than sound | 18.5 to 22.7 g, usual 18.7 | 320 m/s | 956 J [r8] | **not found** | **not found** |
| 8.6 Blackout, fast, solid copper | 13.6 g | 600 m/s [r8], 587 to 600 from 12 in [r9] *(s)* | 2,454 J [r8] | **not found** | Only tales of hunters |

**How well they fly:** 7.62x39 G1 0.304 [r5], 5.45x39 G7 0.168 for the ball and 0.180 for the 7N22 [r6], the 8.6's copper G1 0.404
[r9] *(s)*. For 9x39 and the heavy 8.6 nothing was found.

**What goes where:** 9x39 has the case of the 7.62x39 with a wider neck [r1], and still does not go into its guns. 8.6 Blackout has that
of the 6.5 Creedmoor, and goes into any magazine for .308, as many as of that [r8].

**8.6 out of a barrel for .30 devices:** the bullet is 8.58 mm wide [r8], so none of the hiders, brakes and cans that are there for .30
goes with it.

## In the game

Called 8.6 BLK, as 300 BLK is. Set against the rounds that are there. `damage` goes by energy and width, `penetration` by what steel and plates were gone through:
a level III plate stops 30, III+ stops 40 and IV stops 50. `slows` is how many percent are lost on the first 100 m.

| Round | Damage | Penetration | Speed | Slows | Beside |
| --- | --- | --- | --- | --- | --- |
| 9x39 ball | 70 | 28 | 290 | 1.7 (estimate) | 58 and 23 until 0.8.0, which players found too weak. As much as 7.62x39, for whoever puts up with how it falls |
| 9x39 heavy ball | 80 | 21 | 290 | 1.5 (estimate) | Below 8.6 BLK subsonic, 72 and 20, which has a quarter more energy |
| 9x39 sniper | 68 | 36 | 290 | 1.7 (estimate) | Between the ball and the armour piercing one |
| 9x39 armour piercing | 60 | 45 | 290 | 1.7 (estimate) | 50 and 38 until 0.8.0. Goes through III+, and is stopped by IV as the real one is |
| 9x39 hardened | 66 | 49 | 290 | 1.7 (estimate) | The best there is, so it is only found |
| 7.62x39 ball | 69 | 29 | 718 | 11.8 | 300 BLK ball, 60 and 28: 14% more energy |
| 7.62x39 armour piercing | 62 | 45 | 718 (that of the ball) | 11.8 | 5.56 armour piercing, 38 and 49: steel and not tungsten |
| 5.45x39 ball | 53 | 29 | 880 | 10.0 | 5.56 ball, 50 and 29: 10% less energy, flies better and kicks less |
| 5.45x39 armour piercing | 45 | 44 | 890 | 9.3 | After the 7N22 |
| 8.6 BLK subsonic | 72 | 20 | 320 | 1.2 (estimate) | 300 BLK subsonic with 40% more energy |
| 8.6 BLK copper | 80 | 33 | 600 | 8.9 | 300 BLK copper, 55 and 34: as much energy for its width, and a third more in all |

- **Three more of 9x39, added for 0.8.0**, seen in search results only *(s)*: the SPP, a round for snipers that gets through more and was to
  take the place of the SP-5, and the 7N12 (BP), which was to do so for the SP-6 [r1]; and a commercial ball with 278 grains (18 g) at
  about 290 m/s, sold by Wolf [seller]. How much more the first two get through was not found, so their numbers are estimates. The
  PAB-9 was left out: it is a cheaper SP-6, and a gun takes five kinds at most.
- The weight of a whole 8.6 is an estimate from its bullet and a case of 6.5 Creedmoor: 30 and 26 g.
- 7N23 flies like the ball round in the game, as nobody says how fast it is.

## Links

- r1 https://en.wikipedia.org/wiki/9×39mm
- r2 https://sadefensejournal.com/the-elusive-vintorez-9x39-sniper-rifle/2 (measured)
- r3 tables on roe.ru and others, seen in search results *(s)*
- r4 https://www.firearmsnews.com/editorial/soviet-subsonic-cartridges-9x39mm/461042
- r5 https://en.wikipedia.org/wiki/7.62×39mm
- r6 https://en.wikipedia.org/wiki/5.45×39mm
- r7 https://old.weaponsystems.net, 5.45x39mm Soviet *(s)*
- r8 https://en.wikipedia.org/wiki/8.6mm_Blackout
- r9 https://www.shootingillustrated.com/content/ammo-8-6-blackout-review and https://gundigest.com *(s)*

## Added on 2026-12-31

All of the above got more damage, as players found them too weak: they are the only rounds of guns that are harder to come by.
Eight more, with what search results say of the real ones:

| Round | After | Weight | Speed |
| --- | --- | --- | --- |
| 5.45x39 hollow point | what shops sell | 60 grains (3.9 g) | 2,936 fps (895 m/s), from a longer barrel (https://www.luckygunner.com/5-45x39-60-grain-hp-tula-1000-rounds) |
| 5.45x39 subsonic | 7U1 | 5.1 to 5.2 g | 303 m/s (https://en.wikipedia.com/wiki/5.45mm) |
| 7.62x39 hollow point | 8M3 | 124 grains (8 g) | 2,330 fps (710 m/s) (https://www.luckygunner.com/7-62x39-124-grain-hp-8m3-wolf-performance-1000-rounds) |
| 7.62x39 subsonic | 57-N-231U | 12.6 g, a hardened steel core | **not found**, so 300 m/s is an estimate |
| 5.45x39 hardened | 7N24 | 4.15 g | 840 m/s, as above |
| 7.62x39 hardened | nothing real | | made up |
| 9 mm Solenya | 7N21 | 5.3 g | 460 m/s (https://modernfirearms.net/en/cartridge/9x19-luger-parabellum/) |
| 9 mm Solenya light | 7N31 | 4.2 g | 600 m/s (the same) |

A gun takes eight kinds at most now, and not five.

Their damage and penetration are estimates, as is all of the 9 mm Wild Load.
