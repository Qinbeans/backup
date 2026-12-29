# The page for the parts of a gun

A review by an agent on 2026-12-28 for #119, of the stash and the inventory in a raid, where the parts of a gun are changed.
It was looked at as somebody would who has never done it. The steps are counted from what the code asks for, the words from
pictures of the page.

## The three worst things

1. **A place that is taken loses its name.** An empty one says "Muzzle", a taken one is a picture of 13 rows. On a Mk4 nearly all
   are taken, so one has to know what a bolt looks like to find it.
2. **Nothing compares a part with the one that is on.** A part says "To aim +15%", but not of what, nor what the gun is like
   afterwards. One fits it, opens the details of the gun, and has to remember the numbers from before.
3. **What fits is told in one corner and done in another.** "What else fits here" lists names in a card. The card has to be closed,
   the thing with that name found among up to 130 tiles, and dragged back to a place that the card covered.

## Also in the way

- The gun itself is 65 by 26 pixels while it is changed. The large view of it can only be turned, and nothing done there.
- That a part needs another first is said in the card, and again in red below the tiles once one has tried.
- "Fits Canis, Giselle, HYNA, Mk16, Mk4, NovaCain (silencer)" and "You have: HYNA" stand on every part, also when one has
  come from the HYNA.
- Nothing of it can be done with the keys.

What is good: things light up where they go, the refusals name the part that is missing, and what comes off is said before.

## Layouts

- **A, built, as a window:** the gun with its places marked, and a list below it once a place is chosen. The stash stays in sight.
- **B:** the gun on top, a strip of places and a strip of parts below, over the whole screen. 13 places do not fit in a strip.
- **C:** a list that opens at the place, over the tiles. The shortest way, but the gun stays small and is covered again.

A was first built as a page over everything. The owner expected a window that one can drag parts into, and that change and inspect
are the same thing. So now there is one window, "Inspect", and the tiles for parts at the lower right are gone.

## The window

- It opens beside the stash, is moved by its title, stays whole on the screen, and is where it was left the next time.
- Parts are dragged onto the gun or one of its places, and pulled out of it. While one is held, the places that take it are green and
  the others dim. If none does, one line says so.
- Or a place is clicked, and then a part in the list: once to see what changes, again to do it.
- Keys: F opens it (in a raid too, where F elsewhere still ends the search), left and right go along the gun, up and down through the list, Enter does it, F tells the details, Esc goes back.
- Only the place that is chosen or pointed at has its name written.

## Steps

| Task | Before | Now, mouse | Now, keys |
| --- | --- | --- | --- |
| Fit a sight that one owns, not knowing which fit | 5: right click, What else fits here, close, find it, drag | 4 with the window open: place, part, part again; or drag what is lit up | F, Right, Enter, Enter |
| Take the silencer off | 2: right click, Take off | 1 with the window open: drag it out, or Shift and click | to the place, Up, Enter |
| Why does it not fit | 2, or a drag that fails | seen while it is held; the reason once it is over the gun | to the place, along the list |
| Compare with what is on | 6 and a good memory | 2: place, part, before it is fitted | the same |
| Open and leave | nothing to open, 1 to close a card | double click or F; cross or Esc | F, Esc |

## Words on the screen

Counted from pictures, only what is about the gun and its parts.

| State | Before | Now |
| --- | --- | --- |
| A gun is chosen or its window open | 8 | 7 |
| The right click list | 23 with the tiles beside it | 5 |
| What a part would change | 50, one part and its card, without a comparison | 48, four parts and the comparison |
| A part that needs another one first | 50, with its card | 6, while it is held |

## What went and what moved

| Was | Is now |
| --- | --- |
| Up to 18 tiles for the parts of a gun | Marks on the gun in its window |
| Details, Inspect and "See what is on it" for guns | One entry, Inspect. The details with the diagram are on F |
| Card of a place on a gun, "What else fits here" | The list of that place |
| Rounds on the tile of the magazine in a gun | On the tile of the gun itself, wherever it lies |
| Take off, Unload, Load of what is on a gun | Right click on its place. Unload and Load are also in the list of the magazine |

Dragging a part or magazine onto the tile of a gun works as before, and so do the places of plates, and Details and Inspect of all else.

## Later

- The traders: the same window with what is sold first, and buying from it. Now it only says who sells a part, and for how much.
- What is done with the chamber belongs in the list of the magazine, beside Unload: `Choice::is_about_rounds` decides that.
- Pictures of the parts in the list.
