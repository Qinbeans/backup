use anyhow::Result;
use backup_sim::stash::{Grid, Id, Item, Place, Refusal, Size, Slot};
use beam::{Color, Manager, Scene};

use super::card::Card;
use super::digits;
use super::drag::{Drag, Subject, Target};
use super::inspect::Closeup;
use super::layout::{self, Area, Seen, TILE};
use super::letters;
use super::paper::Paper;
use super::parts::{self, Parts};
use super::pictures::Pictures;
use super::work;
use crate::content::pack::{POINT, SIDES};
use crate::content::placeholders::{self, Looks, looks};
use crate::menus::boxes::Boxes;
use crate::menus::{fits, needs};
use crate::stage::Stage;
use crate::storage::stash::Locker;

const EMPTY: Color = Color::rgb(24, 32, 27);
const GRID: Color = Color::rgb(52, 64, 54);
const WORDS: Color = Color::rgb(104, 118, 98);
const LIGHT: Color = Color::rgb(232, 232, 212);
const FITS: Color = Color::rgb(64, 156, 72);
const REFUSED: Color = Color::rgb(178, 40, 28);
/// Lighter, for words.
const REFUSAL: Color = Color::rgb(232, 96, 72);
const SELECTED: Color = Color::rgb(168, 184, 152);
/// The selected gun, if the player does not wear it.
const NOT_WORN: Color = Color::rgb(232, 168, 72);
/// Under the tiles, where it says what is wrong or what can be done.
pub const SAID: (f32, f32) = (14.0, 222.0);
/// The worn guns in the lounge: how much larger than on their tiles, and where, from the
/// right edge and the top.
const LARGE: f32 = 2.0;
const IN_LOUNGE: [(f32, f32); 2] = [(148.0, 100.0), (148.0, 160.0)];

/// No more kinds of rounds than this are shown on a tile, one under the other.
const STRIPES: usize = 5;

/// Around the number on a magazine.
const SHADE: Color = Color::new(0, 0, 0, 90);
/// What a thing with a picture lies on.
const METAL: [u8; 3] = [34, 44, 38];
/// The same for a gun that misses a part, and a place on it that needs one.
const BROKEN: [u8; 3] = [150, 34, 26];

/// What has not been looked at yet.
const UNKNOWN: [u8; 3] = [38, 42, 40];

/// Letters of raylib's font are at most this wide, in pixels.
pub const LETTER: f32 = 6.5;

/// Words beside the tiles, and where they go.
pub struct Words {
    pub words: String,
    pub at: (f32, f32),
    pub color: Color,
}

impl Words {
    pub fn plain(words: &str, at: (f32, f32)) -> Self {
        let words = words.into();
        let color = SELECTED;
        Self { words, at, color }
    }
}

/// The tiles, and what lies on them. What is held lies over everything else.
pub struct View {
    boxes: Boxes,
    /// How many rounds there are.
    numbers: Boxes,
    pictures: Pictures,
    /// The window of a gun, below the model that it shows.
    parts: parts::Drawn,
    closeup: Closeup,
    held: Boxes,
    held_picture: Pictures,
    card: Card,
    paper: Paper,
}

impl View {
    /// Enough for a stash with something on every tile that is on the screen. Each grid is lines
    /// over one box, and each thing, place on a gun and place for something worn is a box with an
    /// edge. And the bar beside the stash.
    const MOST: usize = {
        let (stash, pack) = (placeholders::STASH_SIZE, layout::LARGEST_PACK);
        let places = Slot::ALL.len() + layout::MOST_PLATES;
        let carried = Self::boxes(pack) + Self::boxes(layout::LARGEST_POCKETS);
        Self::boxes(stash) + carried + 2 * places * 2 + 3
    };
    /// Two digits on every tile that there is with what is around them, and two for how much of it is gone.
    const MOST_NUMBERS: usize = {
        const fn tiles(size: Size) -> usize {
            size.wide as usize * size.high as usize
        }
        let carried = tiles(layout::LARGEST_PACK) + tiles(layout::LARGEST_POCKETS);
        let places = Slot::ALL.len() + layout::MOST_PLATES;
        let names = "pocketsfrontback".len() * letters::MOST;
        (4 * digits::MOST + 2) * (tiles(placeholders::STASH_SIZE) + carried + places) + names
    };
    /// A line is four of them, around everything that something fits and around every place that it
    /// has there. Things of one tile fill the tiles, and nothing is larger than the stash.
    const MOST_HELD: usize = {
        let size = placeholders::STASH_SIZE;
        let things = size.wide as usize * size.high as usize + 50;
        4 * (things + layout::MOST_PLATES) + 40
    };

    /// For a grid with something on every tile.
    const fn boxes(size: Size) -> usize {
        let (wide, high) = (size.wide as usize, size.high as usize);
        let lines = wide + 1 + high + 1;
        1 + lines + 2 * wide * high
    }

    /// `name` tells its pictures from those of others. There can be `more` things later than there
    /// are now.
    pub fn new(
        name: &str,
        scene: &Scene,
        stage: &Stage,
        locker: &Locker,
        more: usize,
    ) -> Result<Self> {
        let held = format!("{name}, held");
        let close = format!("{name}, closely");
        let boxes = Boxes::new(scene, Self::MOST);
        let pictures = Pictures::new(name, scene, stage, locker, more)?;
        pictures.keep_in(layout::window());
        Ok(Self {
            boxes,
            pictures,
            numbers: Boxes::new(scene, Self::MOST_NUMBERS),
            parts: parts::Drawn::new(scene),
            closeup: Closeup::new(&close, scene, stage)?,
            held: Boxes::new(scene, Self::MOST_HELD),
            held_picture: Pictures::new(&held, scene, stage, locker, more)?,
            card: Card::new(scene),
            paper: Paper::new(scene, stage)?,
        })
    }

    /// Take in that something was fitted or taken off, or has come or gone.
    pub fn refresh(&mut self, locker: &Locker, manager: &Manager) -> Result<()> {
        self.pictures.refresh(locker, manager)?;
        self.held_picture.refresh(locker, manager)
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
        self.numbers.clear();
        self.pictures.clear();
        self.held.clear();
        self.held_picture.clear();
        self.card.clear();
        self.closeup.clear();
        self.parts.clear();
        self.paper.clear();
    }

    fn draw(&mut self, area: Area, color: Color, words: &str, ink: Color) {
        self.boxes.draw(area, color, words, ink);
    }

    /// The guns that are worn, large, with what is on them.
    pub fn show_worn(&mut self, locker: &Locker, width: f32) {
        self.clear();
        let slots = [Slot::FirstWeapon, Slot::SecondWeapon].into_iter();
        let worn = slots.filter_map(|slot| locker.worn(slot));
        for (id, (right, y)) in worn.zip(IN_LOUNGE) {
            let area = Area {
                x: width - right,
                y,
                wide: 5.0 * TILE * LARGE,
                high: 2.0 * TILE * LARGE,
            };
            self.pictures.show(id, area, false, LARGE, width);
        }
    }

    /// Returns the words that go with it.
    pub fn show(
        &mut self,
        locker: &Locker,
        drag: &Drag,
        pointer: (f32, f32),
        width: f32,
    ) -> Vec<Words> {
        if let Some(inspect) = &drag.inspected {
            self.clear();
            let looked_at = locker.stash.get(inspect.id);
            if looked_at.is_some_and(|packed| self.paper.show(&packed.item.kind, width)) {
                return Vec::new();
            }
            return self.closeup.show(locker, inspect, width);
        }
        let mut words = self.show_things(locker, drag, pointer, width);
        if let Some(context) = &drag.context {
            // Words are over all boxes.
            words.retain(|words| !context.covers(words.at));
            self.held.fill(grown(context.area(), 1.0), SELECTED);
            for (i, (_, words)) in context.choices.iter().enumerate() {
                let row = context.row(i);
                let color = if row.holds(pointer) { GRID } else { EMPTY };
                self.held.draw(row, color, words, LIGHT);
            }
        }
        words
    }

    /// The window of a gun, and the details of what is asked about, over all else. `words` are all that there are,
    /// and those behind it go.
    pub fn show_details(
        &mut self,
        locker: &Locker,
        drag: &Drag,
        pointer: (f32, f32),
        width: f32,
        words: &mut Vec<Words>,
    ) {
        if let Some(parts) = &drag.parts {
            let held = drag.held.as_ref();
            // Why it does not go there, said once: in the window if there is room.
            let why = drag.refused().and_then(|_| said(locker, drag, pointer));
            let why = why.map(|(words, _)| words);
            let closeup = &mut self.closeup;
            self.parts
                .show(locker, parts, held, why.as_deref(), pointer, closeup, words);
        }
        if let Some(context) = &drag.context {
            words.retain(|words| !context.covers(words.at));
        }
        let Some(subject) = drag.details() else {
            return;
        };
        let area = match subject {
            _ if drag.parts.is_some() => drag.parts.as_ref().map(Parts::area),
            Subject::New(_) => None,
            Subject::Thing(id) if locker.unknown.contains(&id) => None,
            Subject::Thing(id) => locker.stash.get(id).and_then(|packed| {
                let (stash, all) = (&locker.stash, &locker.catalogue);
                layout::area(id, packed.place, drag.seen(), stash, all)
            }),
            Subject::Place(gun, at) => mount_on(locker, gun, at),
        };
        let Some(area) = area else { return };
        self.card.show(
            locker,
            subject,
            drag.in_raid || drag.to_try,
            area,
            width,
            words,
        );
    }

    fn show_things(
        &mut self,
        locker: &Locker,
        drag: &Drag,
        pointer: (f32, f32),
        width: f32,
    ) -> Vec<Words> {
        self.clear();
        for grid in layout::GRIDS {
            self.grid(locker, grid, drag.top);
        }
        for slot in Slot::ALL {
            let (area, name) = layout::slot(slot);
            self.draw(grown(area, 1.0), GRID, "", GRID);
            self.draw(area, EMPTY, name, WORDS);
        }
        let mut words = Vec::new();
        if let Some(gun) = drag.selected {
            self.plates(locker, gun, &mut words);
        }
        let pockets = locker.stash.room(Grid::Vest, &locker.catalogue);
        if pockets.high > 0 {
            let (x, y) = layout::grid(Grid::Vest);
            let area = Area {
                x,
                y,
                wide: 0.0,
                high: 0.0,
            };
            let at = layout::name_over(area);
            letters::write(&mut self.numbers, at, "Pockets", SELECTED);
        }
        let said = said(locker, drag, pointer);
        words.extend(said.map(|(words, color)| Words {
            words,
            at: SAID,
            color,
        }));
        let held = drag.held;
        for (id, packed) in locker.stash.things() {
            let (stash, seen) = (&locker.stash, drag.seen());
            let area = layout::area(id, packed.place, seen, stash, &locker.catalogue);
            let whole = layout::whole(id, packed.place, seen, stash, &locker.catalogue);
            let Some((area, whole)) = area.zip(whole) else {
                continue;
            };
            let looks = looks(&packed.item.kind);
            let turned = matches!(packed.place, Place::Tiles { turned: true, .. });
            let away = held.is_some_and(|held| held.id == id);
            if locker.unknown.contains(&id) {
                thing(&mut self.boxes, area, "?", UNKNOWN);
            } else if let Some(most) = locker.catalogue.most(&packed.item) {
                let count = packed.item.count;
                // The colour tells the kind of round.
                let color = looks.color.map(|c| c / 3);
                thing(
                    &mut self.boxes,
                    area,
                    "",
                    if count > 0 { color } else { METAL },
                );
                let is_magazine = work::can_be_filled(id, &locker.stash, &locker.catalogue);
                if !away {
                    // A magazine on one tile takes no other tile when it is turned, and is easier to
                    // tell upright.
                    let is_one = area.wide.max(area.high) <= TILE;
                    let turned = turned && !(is_one && is_magazine);
                    self.pictures.show(id, whole, turned, 1.0, width);
                }
                if is_magazine {
                    self.write_magazine(area, (count, most), away);
                } else {
                    self.write_count(area, count, (count, most), away);
                }
                self.write_mix(area, locker, &packed.item);
            } else if !away && self.pictures.show(id, whole, turned, 1.0, width) {
                thing(&mut self.boxes, area, "", behind(locker, id));
            } else {
                let part = if away { 3 } else { 1 };
                let color = looks.color.map(|c| c / part);
                thing(&mut self.boxes, area, label(looks, area), color);
            }
            if locker.catalogue.has_tube(&packed.item) && !locker.unknown.contains(&id) {
                self.write_mix(area, locker, &packed.item);
            }
            let magazine = locker.stash.magazine_in(id, &locker.catalogue);
            if let Some((_, item)) = magazine.filter(|_| !away && !locker.unknown.contains(&id)) {
                // How many rounds are in a gun.
                let end = Area {
                    x: area.x + area.wide - TILE,
                    wide: TILE,
                    ..area
                };
                digits::write(&mut self.numbers, foot(end), item.count, LIGHT);
            }
            let left = locker.left(id).filter(|_| !locker.unknown.contains(&id));
            if let Some((left, new)) = left {
                let points = left.div_ceil(POINT);
                self.write_count(area, points, (left, new), away);
            }
        }

        let selected = drag.selected.and_then(|gun| {
            let (_, color) = title("", locker.stash.get(gun)?.place);
            Some((covered(locker, gun, drag.top)?, color))
        });
        let is_behind = |area: &Area| {
            let window = drag.parts.as_ref().map(Parts::area);
            window.is_some_and(|window| meets(window, *area))
        };
        let selected = selected.filter(|(area, _)| !is_behind(area));
        if let Some((area, color)) = selected {
            frame(&mut self.held, area, color);
        }
        for area in lit(locker, drag, pointer)
            .into_iter()
            .filter(|area| !is_behind(area))
        {
            frame(&mut self.held, area, FITS);
        }
        let Some(held) = held else { return words };
        let Some(packed) = locker.stash.get(held.id) else {
            return words;
        };
        if let Some((target, may)) = held.over {
            let color = if may.is_ok() { FITS } else { REFUSED };
            // Over the pictures, or one would hide that something is in the way.
            match target {
                Target::Place(place) => {
                    let (stash, catalogue) = (&locker.stash, &locker.catalogue);
                    if let Some(area) = layout::area(held.id, place, drag.seen(), stash, catalogue)
                    {
                        self.held.fill(within(area, place, drag.top, locker), color);
                    }
                }
                Target::Across => {}
                Target::Thing(gun) => {
                    let area = covered(locker, gun, drag.top);
                    if let Some(area) = area.filter(|area| !is_behind(area)) {
                        frame(&mut self.held, area, color);
                        frame(&mut self.held, grown(area, -1.0), color);
                    }
                }
            }
        }
        let Some(size) = locker.stash.size(held.id, &locker.catalogue) else {
            return words;
        };
        let size = size.turned(held.turned);
        let looks = looks(&packed.item.kind);
        let area = Area {
            x: pointer.0 - (f32::from(held.by.0) + 0.5) * TILE,
            y: pointer.1 - (f32::from(held.by.1) + 0.5) * TILE,
            wide: f32::from(size.wide) * TILE,
            high: f32::from(size.high) * TILE,
        };
        let area = grown(area, -1.0);
        if self
            .held_picture
            .show(held.id, area, held.turned, 1.0, width)
        {
            thing(&mut self.held, area, "", behind(locker, held.id));
        } else {
            thing(&mut self.held, area, label(looks, area), looks.color);
        }
        words
    }

    /// How many rounds are in a magazine, small, so that its picture is still seen: that tells which
    /// guns it is for. Under it is how full it is.
    fn write_magazine(&mut self, area: Area, (count, most): (u16, u16), away: bool) {
        // Without the line between tiles, and with one pixel around it.
        let corner = Area {
            wide: area.wide - 2.0,
            high: area.high - 2.0,
            ..area
        };
        digits::write_corner(&mut self.numbers, corner, count, [LIGHT, SHADE]);
        if away || count >= most {
            return;
        }
        let gone = Area {
            y: area.y + area.high - 2.0,
            high: 1.0,
            wide: area.wide - 1.0,
            ..area
        };
        let wide = gone.wide * f32::from(count) / f32::from(most);
        self.numbers.fill(gone, REFUSED);
        self.numbers.fill(Area { wide, ..gone }, LIGHT);
    }

    /// How many there are, at the foot of a thing, and under it how much of all that is gone.
    fn write_count(&mut self, area: Area, count: u16, (left, most): (u16, u16), away: bool) {
        digits::write(&mut self.numbers, foot(area), count, LIGHT);
        if away || left >= most {
            return;
        }
        let inside = grown(area, -1.0);
        let wide = inside.wide * f32::from(left) / f32::from(most);
        let y = inside.y + inside.high - 2.0;
        let gone = Area {
            y,
            high: 1.0,
            ..inside
        };
        self.numbers.fill(gone, REFUSED);
        self.numbers.fill(Area { wide, ..gone }, LIGHT);
    }

    /// The colours of the rounds in something, the next one on top, if they are not all the same.
    fn write_mix(&mut self, area: Area, locker: &Locker, item: &Item) {
        let layers = locker.catalogue.layers(item);
        let first = layers.first().map(|(kind, _)| kind);
        if layers.iter().all(|(kind, _)| Some(kind) == first) {
            return;
        }
        let inside = grown(area, -1.0);
        for (row, (kind, _)) in layers.iter().rev().take(STRIPES).enumerate() {
            let stripe = Area {
                y: inside.y + row as f32 * 2.0,
                wide: 3.0,
                high: 2.0,
                ..inside
            };
            let [r, g, b] = looks(kind).color;
            self.numbers.fill(stripe, Color::rgb(r, g, b));
        }
    }

    /// The places of the plates in what carries them. Those are drawn like any other thing.
    fn plates(&mut self, locker: &Locker, carrier: Id, words: &mut Vec<Words>) {
        let Some(packed) = locker.stash.get(carrier) else {
            return;
        };
        let mounts = locker.catalogue.kind(&packed.item).map(|kind| &kind.mounts);
        let mounts = (0..).zip(mounts.into_iter().flatten());
        let mut plates = mounts.filter(|(_, mount)| SIDES.contains(&mount.name.as_str()));
        let mut is_first = true;
        for (at, mount) in &mut plates {
            if std::mem::take(&mut is_first) {
                let (title, color) = title(looks(&packed.item.kind).name, packed.place);
                words.push(Words {
                    words: title,
                    at: layout::SELECTED,
                    color,
                });
            }
            let area = layout::plate(at);
            self.draw(grown(area, 1.0), GRID, "", GRID);
            self.draw(area, EMPTY, "", WORDS);
            // Like the tiles, with its name over it.
            let middle = TILE - 1.0;
            let across = Area {
                x: area.x + middle,
                wide: 1.0,
                ..area
            };
            let down = Area {
                y: area.y + middle,
                high: 1.0,
                ..area
            };
            self.boxes.fill(across, GRID);
            self.boxes.fill(down, GRID);
            let over = layout::name_over(area);
            letters::write(&mut self.numbers, over, &mount.name, SELECTED);
        }
    }

    /// `top` is the first row of the stash that is seen.
    fn grid(&mut self, locker: &Locker, grid: Grid, top: u8) {
        let mut room = locker.stash.room(grid, &locker.catalogue);
        if room.wide == 0 {
            return;
        }
        if grid == Grid::Stash {
            for (part, color) in
                (layout::bar(room.high, top).into_iter().flatten()).zip([GRID, WORDS])
            {
                self.boxes.fill(part, color);
            }
            room.high = room.high.min(layout::ROWS);
        }
        let (x, y) = layout::grid(grid);
        let (wide, high) = (f32::from(room.wide) * TILE, f32::from(room.high) * TILE);
        self.draw(Area { x, y, wide, high }, EMPTY, "", EMPTY);
        for i in 0..=room.wide {
            let x = x + f32::from(i) * TILE - 1.0;
            let wide = 1.0;
            self.draw(Area { x, y, wide, high }, GRID, "", GRID);
        }
        for i in 0..=room.high {
            let y = y + f32::from(i) * TILE - 1.0;
            let high = 1.0;
            self.draw(Area { x, y, wide, high }, GRID, "", GRID);
        }
    }
}

/// The colour behind a picture: red for a gun that cannot be fired as it is.
fn behind(locker: &Locker, id: Id) -> [u8; 3] {
    let is_whole = locker.stash.lacks(id, &locker.catalogue).next().is_none();
    if is_whole { METAL } else { BROKEN }
}

/// What a gun covers, wherever it is. `top` is the first row of the stash that is seen.
fn covered(locker: &Locker, id: Id, top: u8) -> Option<Area> {
    let packed = locker.stash.get(id)?;
    let seen = Seen {
        selected: None,
        top,
    };
    layout::area(id, packed.place, seen, &locker.stash, &locker.catalogue)
}

/// Whether two areas have anything in common.
fn meets(a: Area, b: Area) -> bool {
    let across = a.x < b.x + b.wide && b.x < a.x + a.wide;
    across && a.y < b.y + b.high && b.y < a.y + a.high
}

/// Where the place of a plate is.
fn mount_on(locker: &Locker, gun: Id, at: u8) -> Option<Area> {
    let kind = locker.catalogue.kind(&locker.stash.get(gun)?.item)?;
    let mount = kind.mounts.get(usize::from(at))?;
    SIDES
        .contains(&mount.name.as_str())
        .then(|| layout::plate(at))
}

/// What goes with what is held or pointed at: for a part the things that it fits, and for a place
/// the things that fit there.
fn lit(locker: &Locker, drag: &Drag, pointer: (f32, f32)) -> Vec<Area> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    if drag.context.is_some() {
        return Vec::new();
    }
    if let Some((gun, at)) = drag.looks_for(pointer, stash, all) {
        let (fits, _) = fits::owned(locker, gun, at);
        let areas = fits
            .into_iter()
            .filter_map(|id| covered(locker, id, drag.top));
        return areas.chain(mount_on(locker, gun, at)).collect();
    }
    let pointed_at = || drag.under(pointer, stash, all);
    let id = drag.held.map(|held| held.id).or_else(pointed_at);
    let id = id.filter(|id| !locker.unknown.contains(id));
    let Some((id, packed)) = id.and_then(|id| Some((id, stash.get(id)?))) else {
        return Vec::new();
    };
    if !all.is_fitted(&packed.item) {
        return Vec::new();
    }
    let mut areas = Vec::new();
    for (gun, host) in stash.things() {
        if locker.unknown.contains(&gun) {
            continue;
        }
        if fits::has_place(stash.takes(gun, &packed.item, Some(id), all)) {
            areas.extend(covered(locker, gun, drag.top));
        }
        if drag.selected == Some(gun) {
            let places = 0..all.kind(&host.item).map_or(0, |kind| kind.mounts.len()) as u8;
            let takes = |at| {
                stash
                    .takes_at(gun, at, &packed.item, Some(id), all)
                    .map(|()| at)
            };
            let places = places.filter(|&at| fits::has_place(takes(at)));
            areas.extend(places.filter_map(|at| mount_on(locker, gun, at)));
        }
    }
    areas
}

/// What is wrong with where something is held, or else what it is and what can be done with
/// it.
fn said(locker: &Locker, drag: &Drag, pointer: (f32, f32)) -> Option<(String, Color)> {
    let name = |id| Some(looks(&locker.stash.get(id)?.item.kind).name);
    let named_in_full = |id| Some(locker.named(&locker.stash.get(id)?.item));
    if let Some((target, why)) = drag.refused() {
        let on = match target {
            Target::Thing(gun) | Target::Place(Place::Fitted { to: gun, .. }) => name(gun),
            Target::Place(_) | Target::Across => None,
        };
        let better = match target {
            Target::Thing(gun) | Target::Place(Place::Fitted { to: gun, .. }) => {
                let is_told = matches!(
                    why,
                    Refusal::DoesNotFit
                        | Refusal::OtherCalibre
                        | Refusal::NothingToBeOn
                        | Refusal::NotTogether
                        | Refusal::HoldsOther
                );
                let what = drag.refused_what().filter(|_| is_told);
                what.and_then(|id| Some((id, locker.stash.get(id)?)))
                    .and_then(|(id, what)| fits::refusal(locker, &what.item, Some(id), gun, why))
            }
            _ => None,
        };
        if let Some(words) = better {
            return Some((words, REFUSAL));
        }
        let words = match why {
            Refusal::DoesNotFit => format!("It does not go on the {}", on.unwrap_or("gun")),
            Refusal::Taken => "Something else is there".into(),
            Refusal::Outside => "It would stick out".into(),
            Refusal::WrongSlot => "It is not worn there".into(),
            Refusal::NotEmpty => "There are still things in it".into(),
            Refusal::NoRoom if target == Target::Across => "There is no room for it".into(),
            Refusal::NoRoom => "No room for what comes off".into(),
            Refusal::Full => "It is full".into(),
            Refusal::OtherRounds => "Other calibre: unload it first".into(),
            Refusal::Empty => "There is nothing in it".into(),
            Refusal::Chambered => "There is one in the chamber already".into(),
            Refusal::NothingToBeOn => "What it goes on is missing".into(),
            Refusal::NotTogether => "Something on it cannot be with that".into(),
            Refusal::HoldsOther => "Something on it is for another calibre".into(),
            Refusal::OtherCalibre => "It is for another calibre".into(),
            Refusal::DoesNotFold => "Its stock does not fold".into(),
            Refusal::TooLong => "No room for a gun that long there".into(),
            Refusal::LoadedWithOther => "Other calibre: take the magazine out first".into(),
            Refusal::Unknown => return None,
        };
        return Some((words, REFUSAL));
    }
    let off = drag.takes_off(pointer, &locker.stash, &locker.catalogue);
    if let Some(words) = needs::comes_off(locker, &off) {
        return Some((words, NOT_WORN));
    }
    let pointed_at = || drag.under(pointer, &locker.stash, &locker.catalogue);
    if let Some((gun, at)) = drag.looks_for(pointer, &locker.stash, &locker.catalogue) {
        let (fits, _) = fits::owned(locker, gun, at);
        let is_loose = |id| {
            let packed = locker.stash.get(id);
            packed.is_some_and(|packed| !matches!(packed.place, Place::Fitted { .. }))
        };
        let words = if fits.into_iter().any(is_loose) {
            "What you have for this place is lit up"
        } else {
            "You have nothing in store for this place"
        };
        return Some((words.into(), SELECTED));
    }
    let id = drag.held.map(|held| held.id).or_else(pointed_at)?;
    if locker.unknown.contains(&id) {
        return None;
    }
    if let Some(lacks) = locker.lacks(id) {
        return Some((format!("{} {lacks}", name(id)?), REFUSAL));
    }
    let packed = locker.stash.get(id)?;
    // In a raid the name is written over the tiles already.
    let named = named_in_full(id).filter(|_| !drag.in_raid);
    let fitted = locker.catalogue.is_fitted(&packed.item);
    let words = match packed.place {
        // How many there are matters more, and there is no room for both.
        _ if locker.catalogue.most(&packed.item).is_some() => return Some((named?, SELECTED)),
        Place::Fitted { .. } => "Drag it onto the tiles to take it off",
        _ if fitted => "Drag it onto a gun to fit it",
        _ if drag.parts.as_ref().is_some_and(|parts| parts.gun == id) => {
            return Some((named?, SELECTED));
        }
        _ if drag.held.is_none()
            && super::drag::has_places(id, &locker.stash, &locker.catalogue) =>
        {
            if placeholders::is_gun(&packed.item.kind) {
                "Click twice to change its parts"
            } else {
                "Click to see what is on it"
            }
        }
        _ => return Some((named?, SELECTED)),
    };
    let words = named.map_or_else(|| words.into(), |name| format!("{name}: {words}"));
    Some((words, SELECTED))
}

/// Four thin lines around an area.
/// What is over the places of a gun, and the colour of that and of the line around the gun.
/// Whoever has several of a kind must see that this is not the one they wear.
fn title(name: &str, place: Place) -> (String, Color) {
    match place {
        Place::Worn(_) => (format!("{name}, worn"), SELECTED),
        _ => (format!("{name}, not worn"), NOT_WORN),
    }
}

fn frame(boxes: &mut Boxes, area: Area, color: Color) {
    let Area {
        x, y, wide, high, ..
    } = area;
    for (x, y, wide, high) in [
        (x - 1.0, y - 1.0, wide + 1.0, 1.0),
        (x - 1.0, y + high - 1.0, wide + 1.0, 1.0),
        (x - 1.0, y - 1.0, 1.0, high + 1.0),
        (x + wide - 1.0, y - 1.0, 1.0, high + 1.0),
    ] {
        let line = Area { x, y, wide, high };
        boxes.fill(line, color);
    }
}

fn thing(boxes: &mut Boxes, area: Area, words: &str, [r, g, b]: [u8; 3]) {
    let inside = Area {
        wide: area.wide - 1.0,
        high: area.high - 1.0,
        ..area
    };
    boxes.fill(inside, Color::rgb(r / 2, g / 2, b / 2));
    boxes.draw(grown(inside, -1.0), Color::rgb(r, g, b), words, LIGHT);
}

/// Where the number is on other things: at their foot, over the line that tells how full it is.
fn foot(area: Area) -> Area {
    let high = 6.0;
    let y = area.y + area.high - high - 3.0;
    Area { y, high, ..area }
}

/// What fits on a thing that has no picture. Better nothing than half a word: the name is
/// shown when it is pointed at.
fn label(looks: Looks, area: Area) -> &'static str {
    let letters = ((area.wide - 2.0) / LETTER) as usize;
    let fits = |words: &&str| words.len() <= letters;
    let words = [looks.name, looks.short].into_iter().find(fits);
    words.unwrap_or("")
}

fn grown(area: Area, by: f32) -> Area {
    Area {
        x: area.x - by,
        y: area.y - by,
        wide: area.wide + by * 2.0,
        high: area.high + by * 2.0,
    }
}

/// The part of an area that is on its grid. `top` is the first row of the stash that is seen.
fn within(area: Area, place: Place, top: u8, locker: &Locker) -> Area {
    let Place::Tiles { grid, .. } = place else {
        return area;
    };
    let room = locker.stash.room(grid, &locker.catalogue);
    let (left, first) = layout::grid(grid);
    let above = if grid == Grid::Stash { top } else { 0 };
    let rows = f32::from(room.high.saturating_sub(above));
    Area {
        wide: area.wide.min(left + f32::from(room.wide) * TILE - area.x),
        high: area.high.min(first + rows * TILE - area.y),
        ..area
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn the_title_tells_the_worn_gun_from_others() {
        let worn = title("SMG9", Place::Worn(Slot::FirstWeapon));
        let grid = Grid::Stash;
        let other = title(
            "SMG9",
            Place::Tiles {
                grid,
                x: 0,
                y: 0,
                turned: false,
            },
        );
        assert_eq!(
            (worn.0.as_str(), other.0.as_str()),
            ("SMG9, worn", "SMG9, not worn")
        );
        assert_ne!(worn.1, other.1);
    }

    #[test]
    fn there_are_boxes_for_a_full_stash() {
        // 130 tiles and a pack of 25 with a magazine on each, 6 things worn and 2 plates
        // with their edges and what is under them, and the lines of two grids.
        const { assert!(View::MOST >= 2 * (130 + 25) + 4 * (6 + 2) + 26 + 13) };
        let catalogue = placeholders::catalogue().unwrap();
        for kind in placeholders::weapons().chain(["placeholder:backpack"]) {
            let kind = catalogue.kind(&catalogue.new_item(kind)).unwrap();
            let holds = kind.holds.unwrap_or(layout::LARGEST_PACK);
            assert!(holds.wide <= layout::LARGEST_PACK.wide);
            assert!(holds.high <= layout::LARGEST_PACK.high);
        }
    }

    #[test]
    fn what_is_pointed_at_is_named_with_the_round_in_it() {
        let locker = Locker::with_everything().unwrap();
        let drag = Drag::default();
        let named = |kind: &str| {
            let kind = format!("placeholder:{kind}");
            let mut things = locker.stash.things();
            let (id, packed) = things.find(|(_, p)| p.item.kind == kind).unwrap();
            let area = layout::area(
                id,
                packed.place,
                Seen::default(),
                &locker.stash,
                &locker.catalogue,
            )
            .unwrap();
            let at = (area.x + 2.0, area.y + 2.0);
            said(&locker, &drag, at).unwrap().0
        };
        assert_eq!(named("g9_magazine"), "G9 magazine, ball: 15 of 15");
        let piercing = named("smg9_magazine_armour_piercing");
        assert_eq!(piercing, "SMG9 magazine, armour piercing: 30 of 30");
        assert_eq!(named("no_4_buck"), "No. 4 buck: 20");
        assert_eq!(named("red_dot"), "Red dot: Drag it onto a gun to fit it");
    }
}
