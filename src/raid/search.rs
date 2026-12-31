//! Going through bodies, cars and one's own things, as it is seen. The raid goes on meanwhile.
//!
//! What there is belongs to the [store](crate::loot::Store). Here is a copy of what is in front of the
//! player, to which everything that they do is done at once and then asked for.

use std::collections::{BTreeSet, VecDeque};

use anyhow::{Context, Result};
use backup_sim::character::Stats;
use backup_sim::level::Level;
use backup_sim::stash::{Id, Place, Slot, lies_there};
use backup_sim::utils::vec3::Vec3;
use beam::{Manager, Scene};

use super::floor::{Floors, Giver};
use crate::content::pack::Medicine;
use crate::content::placeholders;
use crate::logging::events;
use crate::loot::{Ask, Deed, Floor, Laid, Where};
use crate::menus::input::Input;
use crate::menus::stash::{Drag, SAID, SPARE, Shown, View, Words};
use crate::render::floor::{Lies, Look};
use crate::stage::Stage;
use crate::storage::keeping::WEAPONS;
use crate::storage::stash::Locker;

pub use crate::storage::keeping::ROOM;

/// Seconds for which it says why something was not used.
const SAID_FOR: f32 = 2.5;

/// What the player sees of the things in a raid.
pub struct Search {
    /// What they have with them, and what is open in front of them.
    pack: Locker,
    /// What is open, and what is written over that.
    open: Option<(Where, String)>,
    /// What was asked for and is not known to be done, by its number, and how many of those were said.
    asked: VecDeque<(u32, Ask)>,
    said_of: usize,
    /// The numbers of the last thing asked for, and of the last time that something was opened or
    /// closed. What comes about something before that is of no use.
    last: u32,
    turned: u32,
    /// What was used, and whether that helped.
    used: Vec<(Medicine, bool)>,
    /// The containers that somebody has looked into.
    opened: BTreeSet<u16>,
    /// Where things were put down.
    floors: Floors,
    /// To see with what those things look like.
    model: Locker,
    /// Why something was not used, and the seconds for which that is still said.
    said: Option<(&'static str, f32)>,
    /// A round has just gone into a magazine or come out of one.
    clicked: bool,
    has_used_key: bool,
    /// The pictures are of something else.
    has_changed: bool,
    drag: Drag,
    /// The player's, on which it depends how quickly a magazine is changed.
    stats: Stats,
    view: Option<View>,
}

impl Search {
    /// Where exactly things lie that are put down goes by `chance`.
    pub fn new(pack: Locker, stats: Stats, chance: u64) -> Self {
        Self {
            model: pack.clone(),
            pack,
            open: None,
            asked: VecDeque::new(),
            said_of: 0,
            last: 0,
            turned: 0,
            used: Vec::new(),
            opened: BTreeSet::new(),
            floors: Floors::by_chance(chance),
            said: None,
            clicked: false,
            has_used_key: false,
            has_changed: false,
            drag: Drag::default(),
            stats,
            view: None,
        }
    }

    /// Before the words are, which go over it.
    pub fn init(&mut self, scene: &Scene, stage: &Stage) -> Result<()> {
        self.view = Some(View::new("found", scene, stage, &self.pack, SPARE)?);
        Ok(())
    }

    /// What whoever does not come back brings home.
    pub fn lost(&self) -> Locker {
        self.pack.lost()
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn ask(&mut self, ask: Ask) {
        self.last += 1;
        self.asked.push_back((self.last, ask));
    }

    /// What is asked for and was not said yet. If it is said `anew`, over another connection, that is
    /// everything that is not known to be done.
    pub fn asks(&mut self, anew: bool) -> Vec<(u32, Ask)> {
        let known = if anew { 0 } else { self.said_of };
        let asks = self.asked.iter().skip(known).cloned().collect();
        self.said_of = self.asked.len();
        asks
    }

    /// Ask to go through something, or with none, just to look at what one has. There things can be
    /// put down too.
    pub fn begin(&mut self, at: Option<Where>) {
        self.ask(Ask::Open(at));
        self.turned = self.last;
    }

    /// Leave the rest there.
    pub fn end(&mut self) {
        self.shut();
        self.ask(Ask::Close);
        self.turned = self.last;
    }

    fn shut(&mut self) {
        // What is held goes back to where it was.
        self.drag = Drag::default();
        if let Some(view) = &mut self.view {
            view.clear();
        }
        self.open = None;
    }

    /// The next of what was asked for up to this number, which is not waited for any more.
    fn next_done(&mut self, number: u32) -> Option<Ask> {
        self.asked.front().filter(|(one, _)| *one <= number)?;
        self.said_of = self.said_of.saturating_sub(1);
        self.asked.pop_front().map(|(_, ask)| ask)
    }

    /// Everything up to this number is done.
    fn done(&mut self, number: u32) {
        // Whoever has just come back goes on after what was asked for before.
        self.last = self.last.max(number);
        while let Some(ask) = self.next_done(number) {
            let Ask::Use(id) = ask else { continue };
            let kind = self.pack.stash.get(id).map(|packed| &packed.item.kind);
            let medicine = kind.and_then(|kind| placeholders::medicine(kind));
            // It is in a list of what is there to use, so it can go.
            let gone = self.pack.stash.use_up(id, &self.pack.catalogue).is_ok();
            self.has_changed |= gone;
            self.used.extend(medicine.map(|medicine| (medicine, gone)));
        }
    }

    /// It went as the player sees it.
    pub fn is_done(&mut self, number: u32) {
        self.done(number);
    }

    /// This is open now. What was done since is done to it again.
    pub fn lay_out(&mut self, laid: &Laid) {
        if laid.done < self.turned {
            return self.done(laid.done);
        }
        let stash = laid.stash();
        while let Some(ask) = self.next_done(laid.done) {
            let Ask::Use(id) = ask else { continue };
            let packed = self.pack.stash.get(id);
            let medicine = packed.and_then(|packed| placeholders::medicine(&packed.item.kind));
            let used = medicine.map(|medicine| (medicine, stash.get(id).is_none()));
            self.used.extend(used);
        }
        self.last = self.last.max(laid.done);
        self.pack.stash = stash;
        self.pack.unknown = laid.unknown.iter().copied().collect();
        self.drag.in_raid = true;
        self.know();
        let Locker {
            stash,
            catalogue,
            unknown,
            ..
        } = &mut self.pack;
        for (_, ask) in &self.asked {
            if let Ask::Do(deed) = ask {
                // If it cannot be done any more, that will be said.
                let _ = deed.carry_out(&self.drag.unknown, stash, catalogue);
                stash.keep_unknown(&mut self.drag.unknown);
            }
        }
        self.drag.forget(stash);
        stash.keep_unknown(unknown);
        self.know();
        self.open = Some((laid.at, laid.title.clone()));
        self.has_changed = true;
    }

    fn know(&mut self) {
        self.drag.fixed.clone_from(&self.pack.unknown);
        self.drag.unknown.clone_from(&self.pack.unknown);
    }

    /// Nothing is open any more after everything up to this number. Returns whether something was.
    pub fn shut_after(&mut self, number: u32) -> bool {
        self.done(number);
        let was_open = self.open.is_some() && number >= self.turned;
        if was_open {
            self.shut();
        }
        was_open
    }

    /// This is found now. Returns what it is.
    pub fn find(&mut self, id: Id) -> Option<&'static str> {
        if !self.pack.unknown.remove(&id) {
            return None;
        }
        self.know();
        let kind = &self.pack.stash.get(id)?.item.kind;
        Some(placeholders::looks(kind).name)
    }

    /// Whether somebody has already looked into this container.
    pub fn has_opened(&self, number: u16) -> bool {
        self.opened.contains(&number)
    }

    pub fn is_opened(&mut self, number: u16) {
        self.opened.insert(number);
    }

    /// The place with things that somebody could get at, how far away it is, and whether they look
    /// at something there. `ahead` is where they look from `eye`.
    pub fn floor_near(&self, feet: Vec3, eye: Vec3, ahead: Vec3) -> Option<(u16, f32, bool)> {
        self.floors.near(feet, eye, ahead)
    }

    /// Everything that lies on the floor and is to be seen, if that has changed since this was
    /// last asked.
    pub fn on_the_floor(&mut self) -> Option<Vec<Lies>> {
        self.floors.changed()
    }

    /// Lay out what is at a place on the floor.
    pub fn lay(&mut self, level: &Level, floor: &Floor) -> Result<()> {
        if floor.things.is_empty() {
            self.floors.clear(floor.number);
            return Ok(());
        }
        self.model.stash = floor.stash();
        let there = self.model.stash.things();
        let there = there.filter(|(_, packed)| lies_there(packed.place));
        let there = there.filter_map(|(id, packed)| {
            let shown = Shown::of(id, &self.model)?;
            Some((id, Look::new(shown, packed.item.count)))
        });
        let giver = Giver {
            feet: floor.feet(),
            facing: floor.facing(),
        };
        let place = (floor.number, floor.at());
        self.floors.lay(place, level, giver, there.collect())
    }

    /// Put down one of the things that the player has with them, for a script: what is worn
    /// first, but for what still has something in it.
    pub fn drop_one(&mut self) {
        let is_worn = |place| matches!(place, Place::Worn(_));
        let carried = self.pack.stash.carried();
        let carried = carried.filter(|(_, p)| !matches!(p.place, Place::Fitted { .. }));
        let mut carried: Vec<_> = carried.map(|(id, p)| (!is_worn(p.place), id)).collect();
        carried.sort_unstable();
        for (_, id) in carried {
            if self.act(Deed::Across(id)) {
                break;
            }
        }
    }

    /// Take everything that was found, as far as there is room.
    pub fn take_all(&mut self) {
        let things = self.pack.stash.things();
        let there =
            things.filter(|(id, thing)| lies_there(thing.place) && !self.drag.fixed.contains(id));
        let there: Vec<Id> = there.map(|(id, _)| id).collect();
        for id in there {
            self.act(Deed::Across(id));
        }
    }

    fn act(&mut self, deed: Deed) -> bool {
        let Locker {
            stash,
            catalogue,
            unknown,
            ..
        } = &mut self.pack;
        let is_done = self.drag.act(deed, stash, catalogue).is_ok();
        stash.keep_unknown(unknown);
        self.has_changed |= is_done;
        self.ask_for_deeds();
        is_done
    }

    fn ask_for_deeds(&mut self) {
        for deed in std::mem::take(&mut self.drag.deeds) {
            self.ask(Ask::Do(deed));
        }
    }

    /// Make pictures of what is new, if anything was changed since.
    pub fn keep_up(&mut self, manager: &Manager) -> Result<()> {
        if !std::mem::take(&mut self.has_changed) || self.open.is_none() {
            return Ok(());
        }
        let view = self.view.as_mut();
        view.map_or(Ok(()), |view| view.refresh(&self.pack, manager))
    }

    /// Whether the next click throws something away.
    pub fn is_sure(&self) -> bool {
        self.drag.is_sure()
    }

    /// Close the list at the pointer. Returns whether there was one.
    pub fn close_list(&mut self) -> bool {
        self.drag.close()
    }

    /// Whether the key for details was meant for the window of a gun, and so not for this.
    pub fn has_used_key(&self) -> bool {
        self.has_used_key
    }

    /// What was used since this was last asked, and whether it helped. It is gone if it did.
    pub fn used(&mut self) -> Vec<(Medicine, bool)> {
        std::mem::take(&mut self.used)
    }

    pub fn say(&mut self, words: &'static str) {
        self.said = Some((words, SAID_FOR));
    }

    /// Whether a round has just gone into a magazine or come out of one.
    pub fn has_clicked(&mut self) -> bool {
        std::mem::take(&mut self.clicked)
    }

    /// `held` is the number of the grenade that is in the hand.
    pub fn update(&mut self, input: &Input, held: Option<u8>, delta: f32) {
        let was_at_work = self.drag.work.is_some();
        let before = held.map(|_| (self.pack.stash.clone(), self.pack.unknown.clone()));
        let mut moved = self.drag.go_on(input, &mut self.pack, delta);
        if let Some(before) = before.filter(|_| !self.pack.has_in_hand(held)) {
            (self.pack.stash, self.pack.unknown) = before;
            self.drag.deeds.clear();
            self.say("You have it in your hand");
            moved = false;
        }
        self.pack.stash.keep_unknown(&mut self.pack.unknown);
        // One key may both tell more of a thing and end the search.
        self.has_used_key = self.drag.has_used_key();
        self.has_changed |= moved;
        self.clicked |= moved && was_at_work;
        let said = self.said.map(|(words, left)| (words, left - delta));
        self.said = said.filter(|(_, left)| *left > 0.0);
        self.ask_for_deeds();
        if let Some(id) = self.drag.used() {
            self.ask(Ask::Use(id));
        }
    }

    /// See to a magazine that is being changed by hand. Returns what is heard of it: the place
    /// of the gun, if it is worn, and the sound.
    pub fn swap(&mut self) -> Result<Option<(Option<usize>, &'static str)>> {
        let Some(swap) = &mut self.drag.swap else {
            return Ok(None);
        };
        if swap.is_new() {
            let guns = swap.changes.iter().map(|change| {
                let gun = self.pack.gun(change.gun).context("this is not a gun")?;
                Ok(self.stats.handle(gun.rules()?))
            });
            let guns = guns.collect::<Result<Vec<_>>>()?;
            swap.takes(&guns);
            tracing::debug!(event = events::SWAP_BEGAN, seconds = swap.seconds());
        }
        Ok(swap.heard().map(|heard| {
            let is_it = |slot: &Slot| self.pack.worn(*slot) == Some(heard.gun);
            (WEAPONS.iter().position(is_it), heard.sound)
        }))
    }

    /// Whether something is seen so large that it covers everything else.
    pub fn is_inspecting(&self) -> bool {
        self.drag.covers_all()
    }

    /// Returns the words that go with it. `treating` is how far the player is with that, from 0
    /// to 1.
    pub fn show(&mut self, pointer: (f32, f32), width: f32, treating: Option<f32>) -> Vec<Words> {
        let Some(view) = &mut self.view else {
            return Vec::new();
        };
        let mut words = view.show(&self.pack, &self.drag, pointer, width);
        let swapping = self.drag.swap.as_ref();
        let swapping = swapping.map(|s| format!("Changing magazine... {:.0}%", s.part() * 100.0));
        if self.drag.covers_all() {
            words.extend(swapping.map(|said| Words::plain(&said, SAID)));
            return words;
        }
        let (stash, catalogue) = (&self.pack.stash, &self.pack.catalogue);
        let held = self.drag.held.map(|held| held.id);
        let named = held.or_else(|| self.drag.under(pointer, stash, catalogue));
        let named = named.filter(|id| !self.pack.unknown.contains(id));
        let name = named.and_then(|id| Some(self.pack.named(&stash.get(id)?.item)));
        let searching = !self.pack.unknown.is_empty() || stash.closed().next().is_some();
        let title = match &self.open {
            _ if searching => "Searching...",
            Some((_, title)) => title,
            None => "",
        };
        words.push(Words::plain(title, (14.0, 34.0)));
        words.push(Words::plain(
            name.as_deref().unwrap_or("[Inventory]  Done"),
            (153.0, 34.0),
        ));
        let treating = treating.map(|part| format!("Patching up... {:.0}%", part * 100.0));
        let on = self
            .drag
            .work
            .as_ref()
            .and_then(|work| stash.get(work.on()?));
        let working = on.map(|packed| self.pack.named(&packed.item));
        let kind = named.and_then(|id| Some(&stash.get(id)?.item.kind));
        let is_gun = kind
            .is_some_and(|kind| placeholders::is_gun(kind) || placeholders::swing(kind).is_some());
        let place = named.and_then(|id| Some(stash.get(id)?.place));
        let is_worn = matches!(place, Some(Place::Worn(_)));
        let note = (is_gun && !is_worn).then(|| "Put it on to use it".into());
        let said = self.said.map(|(words, _)| words.to_owned());
        let busy = treating.or(swapping).or(working);
        if let Some(note) = said.or(busy).or(note) {
            words.retain(|words| words.at != SAID);
            words.push(Words::plain(&note, SAID));
        }
        if let Some(view) = &mut self.view {
            view.show_details(&self.pack, &self.drag, pointer, width, &mut words);
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::test_room;
    use backup_sim::protocol::{Command, Commands};
    use backup_sim::raid::Raid;
    use backup_sim::stash::{Grid, Stash};
    use backup_sim::utils::rng::Rng;

    use super::*;
    use crate::content::looks::Looks;
    use crate::loot::tests::pack;
    use crate::loot::{Answer, Answers, Store, There};
    use crate::menus::stash::layout;
    use crate::online::book;

    const HERE: Vec3 = Vec3::new(4.0, 0.5, 4.0);

    type Asks = Vec<(u32, Ask)>;

    /// A raid, what its players see, and what is on its way between them for so many steps.
    struct Table {
        store: Store,
        raid: Raid,
        screens: Vec<Search>,
        delay: usize,
        step: usize,
        asks: VecDeque<(usize, u8, Asks)>,
        answers: VecDeque<(usize, Answers)>,
    }

    impl Table {
        fn new(many: u8, delay: usize, chance: u64) -> Self {
            let packs = (0..many).map(|who| {
                let pack = pack("g9", &["bandage", "medkit", "9mm", "g9_magazine"]);
                Store::numbered(who, pack)
            });
            let packs: Vec<Locker> = packs.collect();
            let loadout = |pack| book::loadout(pack, Stats::default()).unwrap();
            let mut raid = Raid::new(test_room(1), 1, &loadout(&packs[0]));
            for pack in &packs[1..] {
                raid = raid.with_player(&loadout(pack));
            }
            let mut store = Store::new(chance, None, raid.level()).unwrap();
            for (who, pack) in (0u8..).zip(&packs) {
                store.enter(who, pack.clone(), Looks::default()).unwrap();
                raid.put_player(who, HERE + Vec3::new(f32::from(who) * 0.7, 0.0, 0.0));
            }
            let screens = packs
                .into_iter()
                .map(|pack| Search::new(pack, Stats::default(), chance));
            Self {
                store,
                raid,
                screens: screens.collect(),
                delay,
                step: 0,
                asks: VecDeque::new(),
                answers: VecDeque::new(),
            }
        }

        fn go_on(&mut self, steps: usize) {
            for _ in 0..steps {
                self.step += 1;
                let at = self.step + self.delay;
                for (who, screen) in (0u8..).zip(&mut self.screens) {
                    self.asks.push_back((at, who, screen.asks(false)));
                }
                self.raid
                    .step_all(&Commands::from([Some(Command::default()); 4]));
                let answers = self.store.step(&mut self.raid).unwrap();
                self.answers.push_back((at, answers));
                while self.asks.front().is_some_and(|(at, ..)| *at <= self.step) {
                    let (_, who, asks) = self.asks.pop_front().unwrap();
                    let answers = self.store.hear(who, &asks, &mut self.raid).unwrap();
                    self.answers.push_back((at, answers));
                }
                while self.answers.front().is_some_and(|(at, _)| *at <= self.step) {
                    let (_, answers) = self.answers.pop_front().unwrap();
                    answers.iter().for_each(|answer| self.tell(answer));
                }
            }
        }

        /// As the scene does with it.
        fn tell(&mut self, (to, answer): &(Option<u8>, Answer)) {
            for (who, screen) in (0u8..).zip(&mut self.screens) {
                if to.is_some_and(|to| to != who) {
                    continue;
                }
                match answer {
                    Answer::Laid(laid) => screen.lay_out(laid),
                    Answer::Done(number) => screen.is_done(*number),
                    Answer::Closed(number) => drop(screen.shut_after(*number)),
                    Answer::Found(id) => drop(screen.find(*id)),
                    Answer::Floor(floor) => screen.lay(self.raid.level(), floor).unwrap(),
                    _ => {}
                }
            }
        }

        /// Until everything has arrived.
        fn settle(&mut self) {
            self.go_on(self.delay * 3 + 3);
        }

        /// Whoever comes back has nothing of what was on its way, and says again what they asked for.
        fn comes_back(&mut self, who: u8) {
            self.asks.retain(|(_, from, _)| *from != who);
            for (_, answers) in &mut self.answers {
                answers.retain(|(to, _)| *to != Some(who));
            }
            let asks = self.screens[usize::from(who)].asks(true);
            let mut answers = self.store.again(who, &mut self.raid).unwrap();
            answers.extend(self.store.hear(who, &asks, &mut self.raid).unwrap());
            self.answers.push_back((self.step + self.delay, answers));
        }

        /// What everybody sees is what there is.
        fn compare(&mut self) {
            for (who, screen) in (0u8..).zip(&self.screens) {
                let (real, unknown) = match self.store.sees(who) {
                    Some(sees) => sees,
                    None => (self.store.pack(who).unwrap().stash.clone(), BTreeSet::new()),
                };
                let things = |stash: &Stash, all: bool| -> Vec<_> {
                    let things = stash.things().map(|(id, p)| (id, p.clone()));
                    let is_seen = |place| all || !lies_there(place);
                    things.filter(|(_, p)| is_seen(p.place)).collect()
                };
                let is_open = screen.is_open();
                assert_eq!(is_open, self.store.open(who).is_some(), "{who}");
                if is_open {
                    let seen = things(&screen.pack.stash, true);
                    assert_eq!(seen, things(&real, true), "{who}");
                    assert_eq!(screen.pack.unknown, unknown);
                }
                assert!(screen.asked.is_empty(), "{:?}", screen.asked);
            }
        }
    }

    /// What two do at once is seen by both as the store has it, however late they hear of it.
    #[test]
    fn everybody_sees_in_the_end_what_there_is() {
        for delay in [0, 5, 17] {
            let mut table = Table::new(2, delay, 3);
            let mut rng = Rng::new(delay as u64 + 1);
            let mut were_open = 0;
            for turn in 0..500 {
                let who = rng.below(2) as usize;
                let screen = &mut table.screens[who];
                let ids: Vec<Id> = screen.pack.stash.things().map(|(id, _)| id).collect();
                let id = ids[rng.below(ids.len() as u32) as usize];
                match rng.below(20) {
                    0..=3 if !screen.is_open() => screen.begin(None),
                    4 => screen.begin(None),
                    5 => screen.end(),
                    6 => screen.ask(Ask::Use(id)),
                    7 if turn % 3 == 0 => table.comes_back(who as u8),
                    8 => screen.drop_one(),
                    9 => screen.take_all(),
                    _ if screen.is_open() => drop(screen.act(Deed::Across(id))),
                    _ => {}
                }
                table.go_on(rng.below(8) as usize);
                if turn % 25 == 24 {
                    table.settle();
                    table.compare();
                    let open = table.screens.iter().filter(|screen| screen.is_open());
                    were_open += open.count();
                }
            }
            assert!(were_open > 10, "{were_open} at a delay of {delay}");
        }
    }

    #[test]
    fn only_the_first_has_what_two_take_and_neither_waits_to_see_it() {
        let mut table = Table::new(2, 10, 3);
        table.screens[0].begin(None);
        table.settle();
        assert!(!table.screens[1].is_open());
        let bandage = table.screens[0].pack.stash.things();
        let kind = "placeholder:bandage";
        let (bandage, _) = bandage
            .into_iter()
            .find(|(_, p)| p.item.kind == kind)
            .unwrap();
        table.screens[0].act(Deed::Across(bandage));
        table.screens[1].begin(None);
        table.settle();
        let has = |table: &Table, who: usize| {
            let there = table.screens[who].pack.stash.get(bandage);
            there.is_some_and(|packed| !lies_there(packed.place))
        };
        assert!(!has(&table, 0) && !has(&table, 1));
        table.screens[1].act(Deed::Across(bandage));
        table.go_on(1);
        table.screens[0].act(Deed::Across(bandage));
        assert!(has(&table, 0) && has(&table, 1), "each of them thinks so");
        table.settle();
        assert_eq!((has(&table, 0), has(&table, 1)), (false, true));
        table.compare();
    }

    #[test]
    fn what_is_used_is_gone_once_the_rules_say_that_it_helps() {
        let mut table = Table::new(1, 5, 3);
        table.screens[0].begin(None);
        table.settle();
        let mut things = table.screens[0].pack.stash.things();
        let is = |kind: &str| placeholders::medicine(kind).is_some();
        let (id, _) = things.find(|(_, p)| is(&p.item.kind)).unwrap();
        drop(things);
        table.screens[0].ask(Ask::Use(id));
        table.settle();
        let used: Vec<bool> = table.screens[0]
            .used()
            .into_iter()
            .map(|(_, helped)| helped)
            .collect();
        let is_there = table.screens[0].pack.stash.get(id).is_some();
        assert_eq!(used, [false], "nobody is hurt");
        assert!(is_there);
        table.compare();
    }

    #[test]
    fn what_is_put_down_lies_there_until_it_is_taken() {
        let mut table = Table::new(1, 0, 5);
        let lies = |table: &mut Table| {
            table.go_on(2);
            table.screens[0].on_the_floor()
        };
        table.screens[0].begin(None);
        assert_eq!(lies(&mut table), None);
        table.screens[0].drop_one();
        let first = lies(&mut table).unwrap();
        assert_eq!(first.len(), 1);
        table.screens[0].drop_one();
        let both = lies(&mut table).unwrap();
        assert_eq!((both.len(), &both[0]), (2, &first[0]));
        // It stays where it is while nobody looks through it, and when somebody does again.
        table.screens[0].end();
        assert_eq!(lies(&mut table), None);
        let near = |table: &Table| table.screens[0].floor_near(HERE, HERE, Vec3::default());
        let (number, ..) = near(&table).unwrap();
        table.screens[0].begin(Some(Where::Floor(number)));
        assert_eq!(lies(&mut table), None);
        table.screens[0].take_all();
        assert_eq!(lies(&mut table), Some(Vec::new()));
        table.screens[0].end();
        table.go_on(2);
        assert_eq!(near(&table), None);
    }

    #[test]
    fn the_key_that_shows_the_details_of_a_thing_does_not_end_the_search() {
        let mut search = Search::new(Locker::dressed(), Stats::default(), 1);
        search.drag.in_raid = true;
        let (gun, _) = layout::slot(Slot::Helmet);
        let mut press = |pointer| {
            let input = Input {
                pointer,
                details: true,
                search: true,
                width: 427.0,
                ..Input::default()
            };
            search.update(&input, None, 0.1);
            (search.has_used_key(), search.drag.details().is_some())
        };
        assert_eq!(press((2.0, 2.0)), (false, false));
        assert_eq!(press((gun.x + 5.0, gun.y + 5.0)), (true, true));
        // The next one hides them, wherever the pointer is, and only then it can end.
        assert_eq!(press((2.0, 2.0)), (true, false));
        assert_eq!(press((2.0, 2.0)), (false, false));
    }

    #[test]
    fn half_a_stack_stays_where_it_is() {
        let mut table = Table::new(1, 0, 5);
        let (level, screen) = (table.raid.level(), &mut table.screens[0]);
        let mut things = screen.pack.stash.things();
        let (id, packed) = things
            .find(|(_, p)| p.item.kind == "placeholder:9mm")
            .unwrap();
        let mut packed = packed.clone();
        drop(things);
        let mut lies = |count, id| {
            packed.item.count = count;
            let place = Place::Tiles {
                grid: Grid::Stash,
                x: 0,
                y: 0,
                turned: false,
            };
            packed.place = place;
            let floor = Floor {
                number: 0,
                at: [4.0, 0.5, 4.0],
                feet: [4.0, 0.5, 4.0],
                facing: 0,
                things: vec![There::new(id, &packed)],
            };
            screen.lay(level, &floor).unwrap();
            match &screen.on_the_floor().unwrap()[..] {
                [
                    Lies {
                        look: Look::Rounds(_, many),
                        at,
                        ..
                    },
                ] => (*many, *at),
                other => panic!("{other:?}"),
            }
        };
        let (many, at) = lies(20, id);
        assert_eq!(many, 12, "no more are shown");
        assert_eq!(lies(3, id), (3, at));
        assert_ne!(lies(3, id + 1).1, at, "others are put down anew");
    }

    #[test]
    fn the_same_raid_puts_things_in_the_same_places() {
        let raid = |chance| {
            let mut table = Table::new(1, 0, chance);
            table.screens[0].begin(None);
            for _ in 0..4 {
                table.go_on(1);
                table.screens[0].drop_one();
            }
            table.go_on(1);
            table.screens[0].on_the_floor().unwrap()
        };
        assert_eq!(raid(5), raid(5));
        assert_ne!(raid(5), raid(6));
    }
}
