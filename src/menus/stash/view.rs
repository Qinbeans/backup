use std::rc::Rc;

use anyhow::Result;
use backup_sim::stash::{Grid, Id, Place, Refusal, Size, Slot};
use beam::{Color, Manager, Scene};

use super::bag::{self, Bag};
use super::digits;
use super::drag::{Drag, Subject, Target};
use super::inspect::{self, Closeup};
use super::layer::{EMPTY, GRID, LIGHT, Layer, REFUSED, WORDS, behind, grown, label, thing};
use super::layout::{self, Area, Seen, TILE, tiles};
use super::letters;
use super::lines::{covers, lines};
use super::panel::Panel;
use super::paper::Paper;
use super::parts::{self, Parts};
use super::pictures::{MORE_HELD, Pictures, is_fitted};
use crate::content::placeholders::{self, looks};
use crate::menus::boxes::Boxes;
use crate::menus::fits::{self, goes_now};
use crate::menus::needs::{self, Needs};
use crate::stage::Stage;
use crate::storage::stash::Locker;

const FITS: Color = Color::rgb(64, 156, 72);
/// The same for what would take it once something else has come off or gone on.
pub const WAITS: Color = Color::rgb(240, 214, 72);
/// Lighter, for words.
pub const REFUSAL: Color = Color::rgb(232, 96, 72);
const SELECTED: Color = Color::rgb(168, 184, 152);
/// The selected gun, if the player does not wear it.
const NOT_WORN: Color = Color::rgb(232, 168, 72);
/// Under the tiles, where it says what is wrong or what can be done.
pub const SAID: (f32, f32) = (14.0, 229.0);
/// So much higher the first of two lines is, right below the stash.
const UP: f32 = 10.0;
/// The worn guns in the lounge: how much larger than on their tiles, and where, from the
/// right edge and the top.
const LARGE: f32 = 2.0;
const IN_LOUNGE: [(f32, f32); 2] = [(148.0, 100.0), (148.0, 160.0)];

/// Letters of raylib's font are at most this wide, in pixels.
pub const LETTER: f32 = 6.5;

/// Pictures of what comes to lie in bags later. What there are none for is shown by its name.
const MORE_INSIDE: usize = 160;

/// Whether something is in a bag that nobody wears.
fn is_inside(place: Place) -> bool {
    matches!(
        place,
        Place::Tiles {
            grid: Grid::Inside(_),
            ..
        }
    )
}

/// Whether it has a picture of its own on the tiles, or where things are worn.
fn is_on_tiles(place: Place) -> bool {
    !is_inside(place) && !is_fitted(place)
}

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
    tiles: Layer,
    /// The window of a bag, with what is in it.
    inside: Layer,
    /// The window of a gun, below the model that it shows.
    parts: parts::Drawn,
    closeup: Closeup,
    /// The details of one thing, under what is held.
    panel: Panel,
    held: Boxes,
    held_picture: Pictures,
    paper: Paper,
}

impl View {
    /// Enough for a stash with something on every tile that is on the screen. Each grid is lines
    /// over one box, and each thing, place on a gun and place for something worn is a box with an
    /// edge. And the bar beside the stash.
    const MOST: usize = {
        let (stash, pack) = (placeholders::STASH_SIZE, layout::LARGEST_PACK);
        let places = Slot::ALL.len();
        let carried = Self::boxes(pack)
            + Self::boxes(layout::LARGEST_POCKETS)
            + Self::boxes(layout::LARGEST_BOX);
        Self::boxes(stash) + carried + 2 * places * 2 + 3
    };
    /// Two digits on every tile that there is with what is around them, and two for how much of it is gone.
    const MOST_NUMBERS: usize = {
        let carried = tiles(layout::LARGEST_PACK)
            + tiles(layout::LARGEST_POCKETS)
            + tiles(layout::LARGEST_BOX);
        let places = Slot::ALL.len();
        let names = ("pockets".len() + "box".len()) * letters::MOST;
        (4 * digits::MOST + 2) * (tiles(placeholders::STASH_SIZE) + carried + places) + names
    };
    /// The same for the window of a bag.
    const NUMBERS_INSIDE: usize = {
        let size = layout::LARGEST_PACK;
        (2 * digits::MOST + 2) * size.wide as usize * size.high as usize
    };
    /// A line is four of them, around everything that something fits and around every place that it
    /// has there. Things of one tile fill the tiles, and nothing is larger than the stash.
    const MOST_HELD: usize = {
        let size = placeholders::STASH_SIZE;
        let things = size.wide as usize * size.high as usize + 50;
        4 * (things) + 40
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
        let bag = format!("{name}, in a bag");
        let boxes = Boxes::new(scene, Self::MOST);
        let pictures = Pictures::new(name, scene, stage, locker, more, is_on_tiles)?;
        pictures.keep_in(layout::window());
        let tiles = Layer {
            boxes,
            pictures,
            numbers: Boxes::new(scene, Self::MOST_NUMBERS),
            screen: Rc::clone(&stage.screen),
        };
        let more_inside = more.min(MORE_INSIDE);
        let inside = Layer {
            boxes: Boxes::new(scene, 3 + Self::boxes(layout::LARGEST_PACK)),
            pictures: Pictures::new(&bag, scene, stage, locker, more_inside, is_inside)?,
            numbers: Boxes::new(scene, Self::NUMBERS_INSIDE),
            screen: Rc::clone(&stage.screen),
        };
        Ok(Self {
            tiles,
            inside,
            parts: parts::Drawn::new(scene),
            closeup: Closeup::new(&close, scene, stage)?,
            panel: Panel::new(&format!("{name}, details"), scene, stage)?,
            held: Boxes::new(scene, Self::MOST_HELD),
            held_picture: Pictures::new(&held, scene, stage, locker, more + MORE_HELD, |_| true)?,
            paper: Paper::new(scene, stage)?,
        })
    }

    /// Take in that something was fitted or taken off, or has come or gone.
    pub fn refresh(&mut self, locker: &Locker, manager: &Manager) -> Result<()> {
        self.tiles.pictures.refresh(locker, manager)?;
        self.inside.pictures.refresh(locker, manager)?;
        self.held_picture.refresh(locker, manager)
    }

    pub fn clear(&mut self) {
        self.tiles.screen.clear_labels();
        self.tiles.clear();
        self.inside.clear();
        self.held.clear();
        self.held_picture.clear();
        self.panel.clear();
        self.closeup.clear();
        self.parts.clear();
        self.paper.clear();
    }

    fn draw(&mut self, area: Area, color: Color, words: &str, ink: Color) {
        self.tiles.boxes.draw(area, color, words, ink);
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
            self.tiles.pictures.show(id, area, false, LARGE, width);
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
            // In a raid there is only what they have with them, and what lies there.
            let all = (!drag.in_raid).then_some(&locker.stash);
            let paper = looked_at.and_then(|one| self.paper.show(&one.item.kind, all, width));
            if let Some(words) = paper {
                return words;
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
            let closeup = &mut self.closeup;
            let off = in_the_way(locker, drag, parts.gun, pointer);
            if parts.is_aside {
                self.parts.clear();
                closeup.clear();
                self.panel.clear();
            } else {
                let drawn = &mut self.parts;
                let (sketch, is_seen) =
                    drawn.show(locker, parts, held, &off, pointer, closeup, words);
                let in_raid = drag.in_raid || drag.to_try;
                self.panel
                    .show_beside(locker, (parts, None), in_raid, width, sketch);
                // It is still being made: until then it is seen as on its tiles.
                if !is_seen {
                    self.held_picture
                        .show(parts.gun, parts.room(), false, LARGE, width);
                }
            }
        }
        if let Some(area) = drag.panel() {
            let subject = drag.details();
            let is_known = |subject: &Subject| !matches!(subject, Subject::Thing(id) if locker.unknown.contains(id));
            let about = (subject.filter(is_known), drag.against());
            let in_raid = drag.in_raid || drag.to_try;
            self.panel
                .show(locker, about, in_raid, (area, width), words);
        }
        if let Some(context) = &drag.context {
            words.retain(|words| !context.covers(words.at));
        }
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
            self.tiles.grid(locker, grid, drag.seen());
        }
        for slot in Slot::ALL {
            let (area, name) = layout::slot(slot);
            self.draw(grown(area, 1.0), GRID, "", GRID);
            self.draw(area, EMPTY, name, WORDS);
        }
        let mut words = Vec::new();
        for (grid, name) in [
            (Grid::Vest, "Pockets"),
            (Grid::Backpack, "Bag"),
            (Grid::Container, "Box"),
        ] {
            if locker.stash.room(grid, &locker.catalogue).high == 0 {
                continue;
            }
            let (x, y) = layout::grid(grid);
            let area = Area {
                x,
                y,
                wide: 0.0,
                high: 0.0,
            };
            let at = layout::name_over(area);
            letters::write(&mut self.tiles.numbers, at, name, SELECTED);
        }
        if let Some((said, color)) = said(locker, drag, pointer) {
            words.extend(below(&said, color, drag.panel(), width));
        }
        if let Some(bag) = &drag.bag {
            self.window(locker, drag, bag, pointer, &mut words);
        }
        let held = drag.held;
        for (id, packed) in locker.stash.things() {
            let (stash, seen) = (&locker.stash, drag.seen());
            let area = layout::area(id, packed.place, seen, stash, &locker.catalogue);
            let whole = layout::whole(id, packed.place, seen, stash, &locker.catalogue);
            let Some((area, whole)) = area.zip(whole) else {
                continue;
            };
            let layer = match packed.place {
                Place::Tiles {
                    grid: Grid::Inside(_),
                    ..
                } => &mut self.inside,
                _ => &mut self.tiles,
            };
            let away = held.is_some_and(|held| held.id == id);
            layer.thing(locker, (id, packed), (area, whole), away, width);
        }

        let selected = drag.selected.and_then(|gun| {
            let (_, color) = title("", locker.stash.get(gun)?.place);
            Some((covered(locker, gun, drag)?, color))
        });
        let is_behind = |area: &Area| {
            let window = drag.parts.as_ref().map(Parts::areas);
            let mut over = window.into_iter().flatten().chain(drag.panel());
            over.any(|window| window.meets(*area))
        };
        let selected = selected.filter(|(area, _)| !is_behind(area));
        if let Some((area, color)) = selected {
            frame(&mut self.held, area, color);
        }
        for (area, color) in lit(locker, drag, pointer)
            .into_iter()
            .filter(|(area, _)| !is_behind(area))
        {
            frame(&mut self.held, area, color);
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
                        self.held
                            .fill(within(area, place, drag.seen(), locker), color);
                    }
                }
                Target::Across => {}
                Target::Thing(gun) => {
                    let area = covered(locker, gun, drag);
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

    /// The window of a bag. The words behind it go.
    fn window(
        &mut self,
        locker: &Locker,
        drag: &Drag,
        bag: &Bag,
        pointer: (f32, f32),
        words: &mut Vec<Words>,
    ) {
        let Some(packed) = locker.stash.get(bag.id) else {
            return;
        };
        let area = bag.area();
        words.retain(|words| !covers(area, words));
        inspect::frame(&mut self.inside.boxes, area);
        let title = Area {
            high: bag::TITLE,
            ..area
        };
        self.inside.boxes.fill(title, EMPTY);
        self.inside.grid(locker, Grid::Inside(bag.id), drag.seen());
        let cross = bag.cross();
        let is_on_it = cross.holds(pointer) && drag.held.is_none();
        let mut write = |text: &str, at, color| {
            words.push(Words {
                words: text.into(),
                at,
                color,
            });
        };
        write(
            looks(&packed.item.kind).name,
            (area.x + 4.0, area.y + 1.0),
            LIGHT,
        );
        let ink = if is_on_it { NOT_WORN } else { SELECTED };
        write("x", (cross.x + 3.0, cross.y), ink);
    }
}

/// The parts of the gun in the window that have to come off for what is held or pointed at, or for what
/// it has just refused.
fn in_the_way(locker: &Locker, drag: &Drag, gun: Id, pointer: (f32, f32)) -> Vec<Id> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let refused = drag.refused().filter(|(to, _)| to.on() == Some(gun));
    let refused = refused.and_then(|_| drag.refused_what());
    let held = drag.held.map(|held| held.id);
    let part = refused.or(held).or_else(|| drag.meant(pointer, stash, all));
    let part = part.filter(|id| !locker.unknown.contains(id));
    let needs = part.and_then(|part| {
        let item = &stash.get(part)?.item;
        stash.takes(gun, item, Some(part), all).err()?;
        Needs::of(locker, gun, item, Some(part))
    });
    let off = needs.map(|needs| needs.off).unwrap_or_default();
    let on = stash.fitted(gun);
    let on = on.filter(|(.., on)| off.contains(&looks(&on.item.kind).name));
    on.map(|(_, id, _)| id).collect()
}

/// What is said below everything else: in one line, or beside the window of a gun in two. The first
/// of those ends before what is in the box.
fn below(said: &str, color: Color, window: Option<Area>, width: f32) -> Vec<Words> {
    let (x, y) = SAID;
    let line = |words: &str, up| Words {
        words: words.into(),
        at: (x, y - up),
        color,
    };
    let is_beside = |area: &Area| area.y + area.high > y - UP;
    let Some(window) = window.filter(is_beside) else {
        let all = lines(said, width - x);
        let first = all.first().map(|words| line(words, 0.0));
        return first.into_iter().collect();
    };
    let letters = |right: f32| ((right - x) / LETTER) as usize;
    if said.len() <= letters(window.x) {
        return vec![line(said, 0.0)];
    }
    let (inside, _) = layout::grid(Grid::Container);
    let two = |said: &str| {
        let first = letters(inside - 1.0);
        let (end, _) = said
            .char_indices()
            .rfind(|(at, c)| *c == ' ' && *at <= first)?;
        let (above, rest) = said.split_at(end);
        let rest = rest.trim_start();
        (rest.len() <= letters(window.x)).then(|| vec![line(above, UP), line(rest, 0.0)])
    };
    // What it is about is less needed than what to do with it.
    let short = said.split_once(": ").map(|(_, words)| words);
    let both = two(said).or_else(|| two(short?));
    both.unwrap_or_else(|| vec![line(short.unwrap_or(said), 0.0)])
}

/// What a gun covers, wherever it is, if the window of a bag is not over it.
fn covered(locker: &Locker, id: Id, drag: &Drag) -> Option<Area> {
    let packed = locker.stash.get(id)?;
    let seen = Seen {
        selected: None,
        ..drag.seen()
    };
    let area = layout::area(id, packed.place, seen, &locker.stash, &locker.catalogue)?;
    (!seen.hides(packed.place, area)).then_some(area)
}

/// What goes with what is held or pointed at, each with the colour around it: for a part the
/// things that it fits, and for a place the things that fit there.
fn lit(locker: &Locker, drag: &Drag, pointer: (f32, f32)) -> Vec<(Area, Color)> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    if drag.context.is_some() {
        return Vec::new();
    }
    let color = |answer| Some(if goes_now(answer)? { FITS } else { WAITS });
    let around = |id, color| Some((covered(locker, id, drag)?, color));
    if let Some((gun, at)) = drag.looks_for(pointer, stash, all) {
        let (fits, _) = fits::owned(locker, gun, at);
        let areas = fits.into_iter().filter_map(|id| {
            let answer = stash.takes_at(gun, at, &stash.get(id)?.item, Some(id), all);
            around(id, color(answer.map(|()| at))?)
        });
        return areas.collect();
    }
    let mut areas = missing(locker, drag);
    let areas_of =
        |id| areas_for(locker, id).filter_map(|(gun, answer)| around(gun, color(answer)?));
    let pointed_at = || drag.meant(pointer, stash, all);
    let id = drag.held.map(|held| held.id).or_else(pointed_at);
    areas.extend(id.into_iter().flat_map(areas_of));
    areas
}

/// Every known thing, and whether it takes this part.
fn areas_for(locker: &Locker, part: Id) -> impl Iterator<Item = (Id, Result<u8, Refusal>)> + '_ {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let item = stash.get(part).map(|packed| &packed.item);
    let item = item.filter(|item| !locker.unknown.contains(&part) && all.is_fitted(item));
    item.into_iter().flat_map(move |item| {
        let hosts = stash.things().map(|(id, _)| id);
        let hosts = hosts.filter(|id| !locker.unknown.contains(id));
        hosts.map(move |id| (id, stash.takes(id, item, Some(part), all)))
    })
}

/// What the player has of what a gun needs first, after it refused something.
fn missing(locker: &Locker, drag: &Drag) -> Vec<(Area, Color)> {
    let needs = || {
        let (target, _) = drag.refused()?;
        let part = drag.refused_what()?;
        Needs::of(
            locker,
            target.on()?,
            &locker.stash.get(part)?.item,
            Some(part),
        )
    };
    let first = needs().map(|needs| needs.first).unwrap_or_default();
    let things = locker.stash.things().filter(|(id, packed)| {
        let is_loose = !matches!(packed.place, Place::Fitted { .. });
        let is_it = first.iter().any(|first| first.kind == packed.item.kind);
        is_loose && is_it && !locker.unknown.contains(id)
    });
    things
        .filter_map(|(id, _)| Some((covered(locker, id, drag)?, WAITS)))
        .collect()
}

/// What is wrong with where something is held, or else what it is and what can be done with
/// it.
fn said(locker: &Locker, drag: &Drag, pointer: (f32, f32)) -> Option<(String, Color)> {
    let name = |id| Some(looks(&locker.stash.get(id)?.item.kind).name);
    let named_in_full = |id| Some(locker.named(&locker.stash.get(id)?.item));
    if let Some((target, why)) = drag.refused() {
        let on = target.on().and_then(name);
        let better = match target.on() {
            Some(gun) => {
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
            Refusal::NotEmpty => "Only an empty bag goes into another".into(),
            Refusal::NotSecured => "Only small things go into a box".into(),
            Refusal::Closed => "It has not been searched yet".into(),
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
            Refusal::NoSlot => "There is no room left on that rail".into(),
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
    let pointed_at = || drag.meant(pointer, &locker.stash, &locker.catalogue);
    if let Some((gun, at)) = drag.looks_for(pointer, &locker.stash, &locker.catalogue) {
        let (fits, others) = fits::owned(locker, gun, at);
        let is_loose = |id| {
            let packed = locker.stash.get(id);
            packed.is_some_and(|packed| !matches!(packed.place, Place::Fitted { .. }))
        };
        if let Some(first) = needs::waits_for(locker, gun, at) {
            return Some((format!("This place needs {first} first"), WAITS));
        }
        let is_taken = locker.stash.fitted(gun).any(|(place, ..)| place == at);
        let words = match fits.into_iter().any(is_loose) {
            true => "What you have for this place is lit up",
            false if others.into_iter().any(is_loose) => {
                "What you have for this place has another calibre"
            }
            false if is_taken => "You have nothing else for this place",
            false => "You have nothing for this place",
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
        _ if fitted => how_to_fit(locker, id, drag.held.is_some()),
        _ if drag.parts.as_ref().is_some_and(|parts| parts.gun == id) => {
            return Some((named?, SELECTED));
        }
        _ if drag.held.is_none()
            && !super::drag::has_places(id, &locker.stash, &locker.catalogue)
            && bag::can_open(id, &locker.stash, &locker.catalogue) =>
        {
            "Click to look inside"
        }
        _ if drag.held.is_none()
            && super::drag::has_places(id, &locker.stash, &locker.catalogue) =>
        {
            if locker.stash.can_flip(id, &locker.catalogue) {
                "Click twice for its parts, right click to fold it"
            } else if placeholders::is_gun(&packed.item.kind) {
                "Click twice for its parts, right click for more"
            } else if bag::can_open(id, &locker.stash, &locker.catalogue) {
                "Click for its places, twice to look inside"
            } else {
                "Click to see what is on it"
            }
        }
        _ => return Some((named?, SELECTED)),
    };
    let words = named.map_or_else(|| words.into(), |name| format!("{name}: {words}"));
    Some((words, SELECTED))
}

/// What to do with a loose part, by what everything that is there says to it.
fn how_to_fit(locker: &Locker, id: Id, is_held: bool) -> &'static str {
    let answers = areas_for(locker, id).filter_map(|(_, answer)| goes_now(answer));
    match answers.max() {
        Some(true) if is_held => "Let go of it on what is green",
        Some(true) => "Drag it onto what is green, or right click it",
        Some(false) => "What is yellow needs something else first",
        None => "Nothing you have takes it. F: details",
    }
}

/// What is over the places of a gun, and the colour of that and of the line around the gun.
/// Whoever has several of a kind must see that this is not the one they wear.
fn title(name: &str, place: Place) -> (String, Color) {
    match place {
        Place::Worn(_) => (format!("{name}, worn"), SELECTED),
        _ => (format!("{name}, not worn"), NOT_WORN),
    }
}

/// Four thin lines around an area.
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

/// The part of an area that is on its grid.
fn within(area: Area, place: Place, seen: Seen, locker: &Locker) -> Area {
    let Place::Tiles { grid, .. } = place else {
        return area;
    };
    let room = locker.stash.room(grid, &locker.catalogue);
    let (left, first) = seen.corner(grid).unwrap_or_else(|| layout::grid(grid));
    let above = if grid == Grid::Stash { seen.top } else { 0 };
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
        // 130 tiles and a pack of 50 with a magazine on each, 6 things worn and 2 plates
        // with their edges and what is under them, and the lines of two grids.
        const { assert!(View::MOST >= 2 * (130 + 50) + 4 * (6 + 2) + 26 + 17) };
        let catalogue = placeholders::catalogue().unwrap();
        for kind in placeholders::weapons().chain(["placeholder:expedition_pack"]) {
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
        assert_eq!(
            named("red_dot"),
            "Red dot: Drag it onto what is green, or right click it"
        );
    }

    /// An SMG9 and a Mk4 as they are sold with loose parts, and the numbers of all of them.
    fn with(parts: &[&str]) -> (Locker, Vec<Id>) {
        let mut locker = Locker::with_a_pistol().unwrap();
        let all = locker.catalogue.clone();
        locker.stash = backup_sim::stash::Stash::new(placeholders::STASH_SIZE);
        let mut ids = Vec::new();
        for kind in ["smg9", "mk4"].iter().chain(parts) {
            let item = all.new_item(&format!("placeholder:{kind}"));
            let id = locker.stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
            if placeholders::is_gun(&item.kind) {
                placeholders::fit_usual(&mut locker.stash, id, &all).unwrap();
            }
            ids.push(id);
        }
        (locker, ids)
    }

    /// With a part held over a gun.
    fn holds(locker: &Locker, id: Id, gun: Id) -> Drag {
        let item = &locker.stash.get(id).unwrap().item;
        let answer = locker.stash.takes(gun, item, Some(id), &locker.catalogue);
        let mut drag = Drag::default();
        drag.refuse(id, Target::Thing(gun), answer.unwrap_err());
        drag
    }

    #[test]
    fn a_gun_is_lit_green_only_if_the_part_goes_on_at_once() {
        let (locker, ids) = with(&["rear_rail", "red_dot"]);
        let [smg, mk4, rail, dot] = ids[..] else {
            panic!("{ids:?}")
        };
        let around = |id| {
            let area = covered(&locker, id, &Drag::default()).unwrap();
            lit(&locker, &Drag::default(), (area.x + 2.0, area.y + 2.0))
        };
        let of = |id, color| (covered(&locker, id, &Drag::default()).unwrap(), color);
        assert_eq!(around(rail), [of(smg, WAITS)]);
        assert!(around(dot).contains(&of(mk4, FITS)));
    }

    #[test]
    fn a_part_and_a_gun_say_what_to_do_with_them() {
        let (locker, ids) = with(&["rear_rail", "red_dot"]);
        let says = |id| {
            let area = covered(&locker, id, &Drag::default()).unwrap();
            let at = (area.x + 2.0, area.y + 2.0);
            said(&locker, &Drag::default(), at).unwrap().0
        };
        assert!(says(ids[2]).ends_with("What is yellow needs something else first"));
        assert!(says(ids[3]).ends_with("Drag it onto what is green, or right click it"));
        for gun in &ids[..2] {
            let folds = locker.stash.can_flip(*gun, &locker.catalogue);
            assert_eq!(says(*gun).ends_with("right click to fold it"), folds);
        }
        assert!(locker.stash.can_flip(ids[0], &locker.catalogue));
    }

    #[test]
    fn what_a_gun_needs_first_is_said_in_order_and_lit_where_it_lies() {
        let (locker, ids) = with(&["rear_rail", "cheeky_stock"]);
        let (smg, rail) = (ids[0], ids[2]);
        let drag = holds(&locker, ids[3], smg);
        let (words, _) = said(&locker, &drag, (0.0, 0.0)).unwrap();
        assert_eq!(
            words,
            "SMG9: first take off SMG9 stock, then put on Rear rail"
        );
        let rail = covered(&locker, rail, &drag).unwrap();
        assert!(lit(&locker, &drag, (0.0, 0.0)).contains(&(rail, WAITS)));
        // What has to come off the gun first is lit up on it.
        let off = in_the_way(&locker, &drag, smg, (0.0, 0.0));
        let names: Vec<_> = off
            .iter()
            .map(|id| looks(&locker.stash.get(*id).unwrap().item.kind).name)
            .collect();
        assert_eq!(names, ["SMG9 stock"]);
    }

    #[test]
    fn long_words_below_the_stash_are_in_two_lines_beside_a_window() {
        let long = "SMG9: first take off SMG9 stock, then put on Rear rail";
        let window = Area {
            x: 252.0,
            y: 122.0,
            wide: 172.0,
            high: 100.0,
        };
        let (x, y) = layout::grid(Grid::Container);
        let inside = Area {
            x,
            y,
            wide: f32::from(layout::LARGEST_BOX.wide) * TILE,
            high: f32::from(layout::LARGEST_BOX.high) * TILE,
        };
        let inside = grown(inside, 1.0);
        let one = below(long, REFUSAL, None, 427.0);
        assert_eq!(one.len(), 1);
        assert!(!covers(inside, &one[0]));
        let part = "Mk7 backward handle: Drag it onto what is green, or right click it";
        for said in [long, part, "What you have for this place is lit up"] {
            let two = below(said, REFUSAL, Some(window), 427.0);
            assert_eq!(two.len(), 2, "{said}");
            for line in two {
                assert!(!covers(window, &line), "{}", line.words);
                assert!(!covers(inside, &line), "{}", line.words);
            }
        }
    }
}
