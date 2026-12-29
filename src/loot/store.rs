use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use anyhow::{Result, ensure};
use backup_sim::level::Level;
use backup_sim::party::{MOST_PLAYERS, Member, Out};
use backup_sim::player::BODY;
use backup_sim::protocol::{Change, Snapshot};
use backup_sim::raid::Raid;
use backup_sim::stash::{Grid, Id, Place, Stash, lies_there};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use super::carrier::{Armed, Carrier, FINDS};
use super::ground::{Grounds, REACH};
use super::inside::Insides;
use super::messages::{Answer, Ask, Floor, Laid};
use super::pile::{Found, Pile, Where};
use super::rules::Rules;
use super::written::There;
use crate::content::cast::Cast;
use crate::content::looks::Looks;
use crate::content::maps::Map;
use crate::content::pack::{Container, Npc};
use crate::content::placeholders;
use crate::logging::events;
use crate::storage::keeping::{Kinds, ROOM};
use crate::storage::stash::Locker;

/// Metres from which a body can be searched.
pub const SEARCHED_FROM: f32 = 2.0;
/// Metres from the side of a car or another container from which one gets at what is in it.
pub const OPENED_FROM: f32 = 1.0;
/// So much further away, in metres, somebody can be: they are not quite where they see themselves.
const FURTHER: f32 = 1.0;
/// The numbers of the things of each player begin so far after those of the one before, and those of
/// things that nobody had with them begin here.
const EACH: Id = 1 << 24;
const PILES: Id = 1 << 30;

/// Written over what was put down.
const ON_THE_FLOOR: &str = "On the floor";
/// The numbers from which what lies around gets its chance are not those of bodies and containers.
const LYING: u64 = 1 << 24;

/// What is said, and to whom. Without a number, to everybody.
pub type Answers = Vec<(Option<u8>, Answer)>;

/// All things that there are in a raid, each of them once.
///
/// Whoever runs the raid has it: they call [`Self::step`] after each step of it and
/// [`Self::hear`] for whatever a player asks. The rules are told by the store itself what comes of
/// that, so nobody has to believe a player what they have.
pub struct Store {
    kinds: Arc<Kinds>,
    /// What is on bodies and in containers goes by this.
    chance: u64,
    cast: Option<Cast>,
    containers: BTreeMap<&'static str, Container>,
    carriers: [Option<Carrier>; MOST_PLAYERS],
    piles: BTreeMap<Where, Pile>,
    grounds: Grounds,
    insides: Insides,
    /// The number of the next thing that nobody has.
    next: Id,
    /// To see with what lies there looks like when it is worn.
    model: Locker,
    answers: Answers,
}

impl Store {
    pub fn new(chance: u64, cast: Option<Cast>, level: &Level) -> Result<Self> {
        let mut containers = BTreeMap::new();
        for one in &level.containers {
            if !containers.contains_key(one.kind) {
                containers.insert(one.kind, Container::load(one.kind)?.on(None));
            }
        }
        Ok(Self {
            kinds: Arc::new(Kinds::load()?),
            chance,
            cast,
            containers,
            carriers: Default::default(),
            piles: BTreeMap::new(),
            grounds: Grounds::default(),
            insides: Insides::new(),
            next: PILES,
            model: Locker::unsaved()?,
            answers: Answers::new(),
        })
    }

    /// The same on a map, with what is only there: in its containers, and lying around.
    pub fn on(mut self, map: &Map, level: &Level) -> Result<Self> {
        for (kind, one) in &mut self.containers {
            *one = Container::load(kind)?.on(Some(map.id));
        }
        for (number, lies) in (0u64..).zip(&map.lies) {
            let mut rng = Rng::new(self.chance ^ (LYING + number) << 32);
            if rng.below(100) >= u32::from(lies.loot) {
                continue;
            }
            let at = lies.at.iter().map(|[x, y, z]| Vec3::new(*x, *y, *z));
            // The number of the raid may have put something else there.
            let free: Vec<Vec3> = at.filter(|at| !BODY.is_stuck(level, *at)).collect();
            if free.is_empty() {
                continue;
            }
            let at = free[rng.below(free.len() as u32) as usize];
            let facing = Turn::from_degrees(rng.below(360) as f32);
            self.lay(placeholders::kind(&lies.item)?, at, facing)?;
        }
        Ok(self)
    }

    /// Something lies there that nobody brought.
    fn lay(&mut self, kind: &str, at: Vec3, facing: Turn) -> Result<()> {
        let number = self.grounds.at(at, |_| false);
        let mut pile = Pile::empty(ON_THE_FLOOR, self.next);
        let all = &self.model.catalogue;
        let added = pile
            .things
            .add_anywhere(&all.new_item(kind), Grid::Stash, all);
        ensure!(added.is_ok(), "there is no room on the floor for {kind}");
        self.next = pile.things.next();
        self.piles.insert(Where::Floor(number), pile.told());
        if let Some(ground) = self.grounds.get_mut(number) {
            (ground.is_empty, ground.is_untouched) = (false, true);
            ground.giver = (at, facing);
        }
        self.tell_floor(number);
        Ok(())
    }

    /// The numbers that things have which this player takes along.
    pub fn numbered(who: u8, mut pack: Locker) -> Locker {
        let stash = std::mem::replace(&mut pack.stash, Stash::new(ROOM));
        pack.stash = stash.renumbered(EACH * Id::from(who));
        pack
    }

    /// Who came with the thing of this number, if anybody did.
    pub fn came_with(id: Id) -> Option<u8> {
        let who = u8::try_from(id / EACH).ok()?;
        (usize::from(who) < MOST_PLAYERS).then_some(who)
    }

    /// Somebody comes with what they have, [`Self::numbered`] as the rules know it.
    pub fn enter(&mut self, who: u8, pack: Locker, looks: Looks) -> Result<()> {
        let place = self.carriers.get_mut(usize::from(who));
        let place = place.filter(|place| place.is_none());
        ensure!(place.is_some(), "there is somebody with the number {who}");
        let carrier = Carrier::new(pack, looks);
        carrier.fill_tubes(&mut self.insides)?;
        if let Some(place) = place {
            *place = Some(carrier);
        }
        Ok(())
    }

    /// What this player has with them. While they go through something, that is not in it.
    pub fn pack(&self, who: u8) -> Option<&Locker> {
        Some(&self.carrier(who)?.pack)
    }

    pub fn open(&self, who: u8) -> Option<Where> {
        self.carrier(who)?.open
    }

    fn carrier(&self, who: u8) -> Option<&Carrier> {
        self.carriers.get(usize::from(who))?.as_ref()
    }

    fn carrier_mut(&mut self, who: u8) -> Option<&mut Carrier> {
        self.carriers.get_mut(usize::from(who))?.as_mut()
    }

    fn all(&self) -> impl Iterator<Item = u8> + use<> {
        let all = (0u8..).zip(&self.carriers);
        let all: Vec<u8> = all
            .filter_map(|(who, one)| Some((who, one.as_ref()?).0))
            .collect();
        all.into_iter()
    }

    /// After each step of the raid. Returns what is to be told.
    pub fn step(&mut self, rules: &mut impl Rules) -> Result<Answers> {
        self.look_after(rules)?;
        for who in self.all() {
            if self.open(who).is_none() {
                continue;
            }
            self.count(who, rules)?;
            let at = self.open(who);
            let is_coming = |at| self.piles.get(at).is_some_and(|pile| pile.coming.is_some());
            let is_coming = at.as_ref().is_some_and(is_coming);
            let Some(carrier) = self.carrier_mut(who) else {
                continue;
            };
            carrier.wait = carrier.wait.saturating_sub(1);
            if carrier.wait > 0 {
                continue;
            }
            if is_coming {
                // Somebody else has just found something there. Theirs is found a step later.
                continue;
            }
            carrier.wait = FINDS;
            let pile = at.and_then(|at| Some((at, self.piles.get_mut(&at)?)));
            let found = pile.and_then(|(at, pile)| Some((at, pile.next_found()?, pile)));
            let Some((at, found, pile)) = found else {
                continue;
            };
            match found {
                Found::Lying(id) => {
                    pile.unknown.remove(&id);
                    self.say_found(at, id);
                }
                Found::Held(id) => {
                    pile.coming = Some(id);
                    self.lay_again(at);
                }
                Found::All(bag) => {
                    pile.things.open_up(bag);
                    pile.told.open_up(bag);
                    self.lay_again(at);
                }
            }
        }
        let now = rules.raid().state();
        let feet = now.players.iter().filter(|(_, member)| member.is_there());
        let feet: Vec<Vec3> = feet.map(|(_, member)| member.player.position).collect();
        // With nobody there is nobody who could be away.
        if !feet.is_empty() {
            for number in self.grounds.leave(now.step, &feet) {
                let gone = self.piles.remove(&Where::Floor(number));
                let things = gone.iter().flat_map(|pile| pile.things.things());
                let count = things.filter(|(_, p)| lies_there(p.place)).count();
                tracing::info!(event = events::THINGS_LEFT_BEHIND, count);
                self.tell_floor(number);
            }
        }
        self.tell(rules)
    }

    fn say_found(&mut self, at: Where, id: Id) {
        for other in self.those_at(at) {
            self.answers.push((Some(other), Answer::Found(id)));
        }
    }

    /// Tell all who are there what lies there now.
    fn lay_again(&mut self, at: Where) {
        for other in self.those_at(at) {
            if let Some(other) = self.carrier_mut(other) {
                other.is_stale = true;
            }
        }
    }

    /// What was on its way out of a bag is found.
    fn come(&mut self, at: Option<Where>) {
        let pile = at.and_then(|at| Some((at, self.piles.get_mut(&at)?)));
        let Some((at, pile)) = pile else { return };
        if let Some(id) = pile.coming.take()
            && pile.unknown.remove(&id)
        {
            self.say_found(at, id);
        }
    }

    /// A player asks for these, in their order. Whatever was heard before is not done again.
    pub fn hear(
        &mut self,
        who: u8,
        asked: &[(u32, Ask)],
        rules: &mut impl Rules,
    ) -> Result<Answers> {
        self.look_after(rules)?;
        for (number, ask) in asked {
            let Some(carrier) = self.carrier_mut(who) else {
                break;
            };
            carrier.has_heard = false;
            if *number <= carrier.done {
                continue;
            }
            carrier.done = *number;
            if carrier.is_dead || !is_there(rules.raid().state(), who) {
                continue;
            }
            self.count(who, rules)?;
            let is_far = self.has_strayed(who, rules.raid().state());
            if is_far && matches!(ask, Ask::Do(_) | Ask::Use(_)) {
                self.close(who, rules)?;
                continue;
            }
            match ask {
                Ask::Open(at) => {
                    self.close(who, rules)?;
                    self.begin(who, *at, rules)?;
                }
                Ask::Do(deed) => {
                    self.settle_others(who, rules)?;
                    let is_done = self.with(who, |carrier, pile| {
                        let Some(pile) = pile else { return false };
                        let Locker {
                            stash, catalogue, ..
                        } = &mut carrier.pack;
                        let is_blind = deed.concerns_closed(stash);
                        let is_done = deed.carry_out(&pile.unknown, stash, catalogue).is_ok();
                        stash.keep_unknown(&mut pile.unknown);
                        // They could not know how it goes, or have just got to know it.
                        carrier.is_stale |= is_blind;
                        is_done
                    });
                    self.done(who, is_done, rules.raid().state());
                    if let Some(carrier) = self.carrier_mut(who).filter(|_| is_done) {
                        carrier.has_restocked = true;
                    }
                    // At once: a magazine that the rules do not know of counts as used.
                    self.restock(who, rules)?;
                }
                Ask::Use(id) => {
                    self.settle_others(who, rules)?;
                    let is_done = self.uses(who, *id, rules);
                    self.done(who, is_done, rules.raid().state());
                }
                Ask::Close => self.close(who, rules)?,
            }
        }
        self.tell(rules)
    }

    /// A player is there again with another connection, or with a game that knows nothing yet.
    /// What was open is closed, and they are told all that is different from the beginning.
    pub fn again(&mut self, who: u8, rules: &mut impl Rules) -> Result<Answers> {
        self.look_after(rules)?;
        self.close(who, rules)?;
        let Some(carrier) = self.carrier_mut(who) else {
            return self.tell(rules);
        };
        carrier.has_heard = false;
        let mut all = self.tell(rules)?;
        let mut tell = |answer| all.push((Some(who), answer));
        for (other, one) in (0u8..).zip(&self.carriers) {
            let Some(one) = one else { continue };
            tell(looks(other, one));
            if other == who {
                for (place, gun) in (0u8..).zip(one.seen.guns.clone()) {
                    tell(Answer::Carries { place, gun });
                }
            }
        }
        for (at, pile) in &self.piles {
            match *at {
                Where::Container(number) => tell(Answer::Opened(number)),
                Where::Body(..) => tell(bare(*at, pile)),
                Where::Floor(number) if pile.things.things().count() > 0 => {
                    self.floor(number)
                        .into_iter()
                        .for_each(|f| tell(Answer::Floor(f)));
                }
                _ => {}
            }
        }
        Ok(all)
    }

    /// They are out of the raid. Returns what they have to take home, once, and nothing for whoever
    /// did not get out.
    pub fn leave(&mut self, who: u8, rules: &mut impl Rules) -> Result<Option<Locker>> {
        self.look_after(rules)?;
        self.close(who, rules)?;
        let answers = self.tell(rules)?;
        self.answers.extend(answers);
        if self.carrier(who).is_some_and(|one| one.is_dead) {
            return Ok(None);
        }
        let member = rules.raid().state().players.get(who);
        let member = member.filter(|member| member.out == Some(Out::Escaped));
        let carrier = self.carriers.get_mut(usize::from(who));
        let carrier = carrier.and_then(Option::take);
        let home = carrier.zip(member).map(|(carrier, member)| {
            let player = &member.player;
            let (hands, health) = (&player.hands, &player.health);
            carrier.home(&self.kinds, hands, health, &mut self.insides)
        });
        Ok(home)
    }

    /// Those who are dead leave what they had, those who are gone have nothing open, and those who
    /// gave up have nothing.
    fn look_after(&mut self, rules: &mut impl Rules) -> Result<()> {
        for who in self.all() {
            let is_dead = self.carrier(who).is_none_or(|one| one.is_dead);
            if is_dead || is_there(rules.raid().state(), who) {
                continue;
            }
            self.close(who, rules)?;
            let Some(member) = rules.raid().state().players.get(who) else {
                continue;
            };
            match member.out {
                Some(Out::Escaped) => {}
                Some(Out::GaveUp) => self.carriers[usize::from(who)] = None,
                None => self.dies(who, member)?,
            }
        }
        Ok(())
    }

    fn dies(&mut self, who: u8, member: &Member) -> Result<()> {
        let Some(carrier) = self.carriers[usize::from(who)].as_mut() else {
            return Ok(());
        };
        let catalogue = carrier.pack.catalogue.clone();
        let (hands, health) = (&member.player.hands, &member.player.health);
        let had = carrier.fall(&self.kinds, hands, health, &mut self.insides)?;
        let pile = Pile {
            things: had.things,
            worn: had.worn,
            unknown: had.packed,
            ..Pile::empty("On your friend", 0)
        };
        let mut pile = pile;
        pile.things.close_all(&catalogue);
        let pile = pile.told();
        self.piles.insert(Where::Friend(who), pile);
        Ok(())
    }

    /// Write down what they have fired and taken since the last time.
    fn count(&mut self, who: u8, rules: &mut impl Rules) -> Result<()> {
        let now = rules.raid().state();
        let Some(member) = now.players.get(who) else {
            return Ok(());
        };
        let kinds = self.kinds.clone();
        let (hands, health) = (&member.player.hands, &member.player.health);
        self.with(who, |carrier, _| carrier.count(&kinds, hands, health));
        self.see(who, now);
        // What they have put away is not in their hands any more, and must not be put away again.
        self.restock(who, rules)
    }

    /// Tell the rules what there is to load guns with, if that has changed.
    fn restock(&mut self, who: u8, rules: &mut impl Rules) -> Result<()> {
        // A gun that lies there now can still be in their hands, with what is in it.
        let changes = self.with(who, |carrier, _| {
            let has_restocked = std::mem::take(&mut carrier.has_restocked);
            has_restocked.then(|| anyhow::Ok([carrier.restock()?, carrier.burden()]))
        });
        for change in changes.transpose()?.into_iter().flatten() {
            rules.change(who, change, None);
        }
        Ok(())
    }

    /// Do something with what a player has together with what they go through, and take that apart
    /// again.
    fn with<R: Default>(
        &mut self,
        who: u8,
        act: impl FnOnce(&mut Carrier, Option<&mut Pile>) -> R,
    ) -> R {
        let Some(carrier) = self
            .carriers
            .get_mut(usize::from(who))
            .and_then(Option::as_mut)
        else {
            return R::default();
        };
        let Some(pile) = carrier.open.and_then(|at| self.piles.get_mut(&at)) else {
            return act(carrier, None);
        };
        carrier.pack.stash.lay_open(&mut pile.things);
        let result = act(carrier, Some(pile));
        pile.things = carrier.pack.stash.put_away(pile.things.next());
        result
    }

    /// All who go through this.
    fn those_at(&self, at: Where) -> impl Iterator<Item = u8> + use<> {
        let all: Vec<u8> = self
            .all()
            .filter(|who| self.open(*who) == Some(at))
            .collect();
        all.into_iter()
    }

    /// Something was done with what a player has in front of them, or refused.
    fn done(&mut self, who: u8, is_done: bool, now: &Snapshot) {
        match self.carrier_mut(who) {
            Some(carrier) if !is_done => carrier.is_stale = true,
            _ => self.see(who, now),
        }
    }

    /// Tell the others what is different in front of a player, if anything is.
    fn see(&mut self, who: u8, now: &Snapshot) {
        let Some(at) = self.open(who) else { return };
        let Some(pile) = self.piles.get_mut(&at) else {
            return;
        };
        if pile.things == pile.told {
            return;
        }
        pile.told = pile.things.clone();
        let pile = &self.piles[&at];
        match at {
            Where::Body(..) if !pile.seen.is_empty() => self.answers.push((None, bare(at, pile))),
            Where::Friend(dead) => self.undress(dead),
            Where::Floor(number) => {
                let is_empty = pile.things.things().next().is_none();
                let giver = now.players.get(who);
                let giver = giver.map(|one| (one.player.position, one.wants.yaw));
                if let Some(ground) = self.grounds.get_mut(number) {
                    (ground.is_empty, ground.is_untouched) = (is_empty, false);
                    ground.giver = giver.unwrap_or(ground.giver);
                }
                self.tell_floor(number);
            }
            _ => {}
        }
        for other in self.those_at(at).filter(|other| *other != who) {
            if let Some(other) = self.carrier_mut(other) {
                other.is_stale = true;
            }
        }
    }

    /// Tell what somebody dead has on after others took of it.
    fn undress(&mut self, dead: u8) {
        let Some(pile) = self.piles.get_mut(&Where::Friend(dead)) else {
            return;
        };
        let Some(carrier) = self
            .carriers
            .get_mut(usize::from(dead))
            .and_then(Option::as_mut)
        else {
            return;
        };
        std::mem::swap(&mut self.model.stash, &mut pile.things);
        let model = &self.model;
        let lies = |id: &Id| {
            let there = model.stash.get(*id);
            there.is_some_and(|packed| lies_there(packed.place))
        };
        let worn = |slot| {
            let mut worn = pile.worn.iter();
            let (_, id) = worn.find(|(at, id)| *at == slot && lies(id))?;
            Some(*id)
        };
        let seen = model.appearance_with(carrier.looks, worn);
        std::mem::swap(&mut self.model.stash, &mut pile.things);
        if seen != carrier.seen {
            carrier.seen = seen;
            self.answers.push((None, looks(dead, carrier)));
        }
    }

    fn floor(&self, number: u16) -> Option<Floor> {
        let ground = self.grounds.get(number)?;
        let things = self.piles.get(&Where::Floor(number));
        // What is in a bag is not seen, and nobody is told of it who does not look into it.
        let is_seen = |stash: &Stash, id| stash.under(id).is_some_and(|(_, at)| lies_there(at));
        let things = things.into_iter().flat_map(|pile| {
            let all = pile.things.things();
            all.filter(move |(id, _)| is_seen(&pile.things, *id))
        });
        let (feet, facing) = ground.giver;
        Some(Floor {
            number,
            at: metres(ground.at),
            feet: metres(feet),
            facing: facing.0,
            things: things.map(|(id, packed)| There::new(id, packed)).collect(),
        })
    }

    fn tell_floor(&mut self, number: u16) {
        let floor = self.floor(number);
        self.answers
            .extend(floor.map(|floor| (None, Answer::Floor(floor))));
    }

    /// Whether a player could get at something from where they are.
    fn reaches(&self, who: u8, at: Where, raid: &Raid) -> bool {
        let now = raid.state();
        let Some(member) = now.players.get(who) else {
            return false;
        };
        let feet = member.player.position;
        let within = |at: Vec3, far: f32| (at - feet).length() < far + FURTHER;
        match at {
            Where::Body(number, before) => {
                let enemy = now
                    .enemies
                    .get(usize::from(number))
                    .and_then(Option::as_ref);
                enemy.is_some_and(|enemy| {
                    enemy.before() == before
                        && enemy.is_searchable()
                        && within(enemy.position, SEARCHED_FROM)
                })
            }
            Where::Friend(other) => {
                let other = now.players.get(other).map(|one| one.player.position);
                self.piles.contains_key(&at) && other.is_some_and(|at| within(at, SEARCHED_FROM))
            }
            Where::Container(number) => {
                let one = raid.level().containers.get(usize::from(number));
                let away = one.and_then(|one| one.away(feet));
                away.is_some_and(|away| away < OPENED_FROM + FURTHER)
            }
            // What lies there can lie a little beside it.
            Where::Floor(number) => {
                let ground = self.grounds.get(number);
                ground.is_some_and(|ground| within(ground.at, REACH * 2.0))
            }
        }
    }

    /// Whether a player is not any more where they were when they opened something.
    fn has_strayed(&self, who: u8, now: &Snapshot) -> bool {
        let at = now.players.get(who).map(|one| one.player.position);
        let carrier = self.carrier(who).filter(|one| one.open.is_some());
        let away = carrier.zip(at).map(|(one, at)| (one.stands - at).length());
        away.is_some_and(|away| away > FURTHER * 2.0)
    }

    fn begin(&mut self, who: u8, at: Option<Where>, rules: &mut impl Rules) -> Result<()> {
        let raid = rules.raid();
        let feet = raid.state().players[who].position;
        let at = at.unwrap_or_else(|| {
            let open: BTreeSet<Where> = self.all().filter_map(|who| self.open(who)).collect();
            let uses = |number| open.contains(&Where::Floor(number));
            Where::Floor(self.grounds.at(feet, uses))
        });
        if !self.reaches(who, at, raid) {
            return Ok(());
        }
        if !self.piles.contains_key(&at) {
            let Some(pile) = self.fill(at, raid)? else {
                return Ok(());
            };
            let pile = pile.told();
            self.next = self.next.max(pile.things.next());
            self.piles.insert(at, pile);
            if let Where::Container(number) = at {
                self.answers.push((None, Answer::Opened(number)));
            }
        }
        // What others wear of it, or put there, is settled before somebody else gets at it.
        for other in self.those_at(at) {
            self.settle(other, rules, false)?;
        }
        if let Some(carrier) = self.carrier_mut(who) {
            (carrier.open, carrier.wait, carrier.is_stale) = (Some(at), FINDS, true);
            carrier.stands = feet;
        }
        let mut insides = std::mem::take(&mut self.insides);
        let filled = self.with(who, |carrier, _| Some(carrier.fill_tubes(&mut insides)));
        self.insides = insides;
        filled.unwrap_or(Ok(()))
    }

    /// What is there when somebody looks for the first time.
    fn fill(&mut self, at: Where, raid: &Raid) -> Result<Option<Pile>> {
        let all = (&mut self.insides, &self.model.catalogue);
        let pile = match at {
            Where::Friend(_) => return Ok(None),
            Where::Floor(_) => Pile::empty(ON_THE_FLOOR, self.next),
            Where::Body(who, before) => {
                let enemy = raid.state().enemies[usize::from(who)].as_ref();
                let Some((enemy, cast)) = enemy.zip(self.cast.as_ref()) else {
                    return Ok(None);
                };
                let chance = Npc::chance((who, before), self.chance);
                Pile::body(cast.npc(who.into()), &enemy.health, chance, self.next, all)?
            }
            Where::Container(number) => {
                let one = &raid.level().containers[usize::from(number)];
                let Some(says) = self.containers.get(one.kind) else {
                    return Ok(None);
                };
                let chance = Container::chance(number.into(), self.chance);
                Pile::container(says, chance, self.next, all)?
            }
        };
        Ok(Some(pile))
    }

    /// Whoever goes through the same as this player may have put something there that the rules still
    /// have them wear. That is settled first, or two would have it.
    fn settle_others(&mut self, who: u8, rules: &mut impl Rules) -> Result<()> {
        let Some(at) = self.open(who) else {
            return Ok(());
        };
        for other in self.those_at(at).filter(|other| *other != who) {
            self.settle(other, rules, false)?;
        }
        Ok(())
    }

    /// What a player wears now is what counts. If it is not `for_good`, only if that is something
    /// else than before.
    fn settle(&mut self, who: u8, rules: &mut impl Rules, for_good: bool) -> Result<()> {
        if !for_good {
            self.count(who, rules)?;
            let has_changed = self.carrier(who).is_some_and(Carrier::has_changed);
            if !has_changed {
                return Ok(());
            }
        }
        let Some(member) = rules.raid().state().players.get(who) else {
            return Ok(());
        };
        let hands = member.player.hands;
        let kinds = self.kinds.clone();
        let mut insides = std::mem::take(&mut self.insides);
        let settled = self.with(who, |carrier, _| {
            Some(carrier.settle(&kinds, &hands, &mut insides))
        });
        self.insides = insides;
        let Some(changed) = settled.transpose()? else {
            return Ok(());
        };
        self.see(who, rules.raid().state());
        let Some(carrier) = self.carriers[usize::from(who)].as_mut() else {
            return Ok(());
        };
        carrier.has_restocked = false;
        // What they wear is with them, whatever lies there.
        let worn = carrier.pack.kit().rules()?;
        rules.change(who, carrier.restock()?, None);
        let (armour, plates) = (worn.armour, worn.plates);
        rules.change(who, Change::Wear { armour, plates }, None);
        rules.change(who, carrier.burden(), None);
        for (place, armed) in changed {
            let (gun, carried) = armed
                .map(
                    |Armed {
                         gun,
                         weapon,
                         loaded,
                     }| (gun, (weapon, loaded)),
                )
                .unzip();
            rules.change(who, Change::Carry { place, carried }, gun.as_ref());
            self.answers
                .push((Some(who), Answer::Carries { place, gun }));
        }
        let seen = carrier.pack.appearance(carrier.looks);
        if seen != carrier.seen {
            carrier.seen = seen;
            self.answers.push((None, looks(who, carrier)));
        }
        Ok(())
    }

    fn close(&mut self, who: u8, rules: &mut impl Rules) -> Result<()> {
        if self.open(who).is_none() {
            return Ok(());
        }
        self.count(who, rules)?;
        self.settle(who, rules, true)?;
        if let Some(carrier) = self.carrier_mut(who) {
            (carrier.open, carrier.has_heard) = (None, false);
        }
        Ok(())
    }

    /// Returns whether that begins.
    fn uses(&mut self, who: u8, id: Id, rules: &mut impl Rules) -> bool {
        let medicine = self.with(who, |carrier, pile| {
            let packed = carrier.pack.stash.get(id)?;
            let is_known = pile.is_some_and(|pile| !pile.unknown.contains(&id));
            let lies = matches!(packed.place, Place::Tiles { .. });
            let medicine = placeholders::medicine(&packed.item.kind)?;
            (is_known && lies).then_some(medicine)
        });
        let Some(medicine) = medicine else {
            return false;
        };
        let begins = rules.change(who, Change::Treat(medicine.rules()), None);
        begins
            && self.with(who, |carrier, _| {
                let Locker {
                    stash, catalogue, ..
                } = &mut carrier.pack;
                stash.use_up(id, catalogue).is_ok()
            })
    }

    /// Tell the rules and the players what is different by now.
    fn tell(&mut self, rules: &mut impl Rules) -> Result<Answers> {
        for who in self.all() {
            self.restock(who, rules)?;
            let Some(carrier) = self.carriers[usize::from(who)].as_mut() else {
                continue;
            };
            let is_stale = std::mem::take(&mut carrier.is_stale);
            let has_heard = std::mem::replace(&mut carrier.has_heard, true);
            let pile = carrier
                .open
                .and_then(|at| Some((at, self.piles.get_mut(&at)?)));
            let Some((at, pile)) = pile else {
                if !has_heard {
                    self.answers.push((Some(who), Answer::Closed(carrier.done)));
                }
                continue;
            };
            if is_stale {
                let next = pile.things.next();
                let Locker {
                    stash, catalogue, ..
                } = &mut carrier.pack;
                stash.lay_open(&mut pile.things);
                let room = stash.room(Grid::Stash, catalogue);
                let there = (&pile.unknown, pile.coming);
                let laid = Laid::new(carrier.done, (at, &pile.title), stash, room, there);
                pile.things = stash.put_away(next);
                self.answers.push((Some(who), Answer::Laid(Box::new(laid))));
            } else if !has_heard {
                self.answers.push((Some(who), Answer::Done(carrier.done)));
            }
        }
        let coming = self.piles.iter().filter(|(_, pile)| pile.coming.is_some());
        for at in coming.map(|(at, _)| *at).collect::<Vec<_>>() {
            self.come(Some(at));
        }
        Ok(std::mem::take(&mut self.answers))
    }

    /// What a player would have at home if they were out of the raid now.
    #[cfg(test)]
    pub fn take_home(&mut self, who: u8, raid: &Raid) -> Locker {
        let player = &raid.state().players[who];
        let carrier = self.carriers[usize::from(who)].take().unwrap();
        carrier.home(
            &self.kinds,
            &player.hands,
            &player.health,
            &mut self.insides,
        )
    }

    /// What a player has with what is in front of them, and what they have not found of that.
    #[cfg(test)]
    pub fn sees(&mut self, who: u8) -> Option<(Stash, BTreeSet<Id>)> {
        self.with(who, |carrier, pile| {
            let pile = pile?;
            let Locker {
                stash, catalogue, ..
            } = &carrier.pack;
            let there = (Where::Floor(0), "");
            let room = stash.room(Grid::Stash, catalogue);
            let laid = Laid::new(0, there, stash, room, (&pile.unknown, pile.coming));
            Some((laid.stash(), laid.unknown.iter().copied().collect()))
        })
    }

    /// How many rounds are in guns and not in a magazine, and lie in hands.
    #[cfg(test)]
    pub fn rounds_in_guns(&self, raid: &Raid) -> u64 {
        let mut inside = self.insides.clone();
        let mut all = 0;
        for (who, one) in (0u8..).zip(&self.carriers) {
            let Some(one) = one else { continue };
            let (guns, shells) = one.holds(&raid.state().players[who].hands);
            all += shells as u64;
            let guns = guns.into_iter();
            inside.extend(guns.map(|(id, loaded)| (id, super::inside::Inside::Left(loaded))));
        }
        for (id, item) in self.everything() {
            let Some(super::inside::Inside::Left(loaded)) = inside.get(&id) else {
                continue;
            };
            let takes_any = placeholders::usual_magazine(&item.kind).is_some();
            let tube = loaded.magazine.filter(|_| !takes_any);
            all += u64::from(loaded.chambered) + tube.map_or(0, |tube| u64::from(tube.rounds));
        }
        all
    }

    /// Everything that there is, wherever it is.
    #[cfg(test)]
    pub fn everything(&self) -> Vec<(Id, backup_sim::stash::Item)> {
        let packs = self.carriers.iter().flatten().map(|one| &one.pack.stash);
        let piles = self.piles.values().map(|pile| &pile.things);
        let things = packs.chain(piles).flat_map(|stash| stash.things());
        things
            .map(|(id, packed)| (id, packed.item.clone()))
            .collect()
    }
}

fn metres(at: Vec3) -> [f32; 3] {
    [at.x, at.y, at.z]
}

fn is_there(now: &Snapshot, who: u8) -> bool {
    now.players.get(who).is_some_and(Member::is_there)
}

fn looks(who: u8, one: &Carrier) -> Answer {
    let looks = Box::new(one.seen.clone());
    Answer::Looks { who, looks }
}

/// Which parts of a body are still to be seen.
fn bare(at: Where, pile: &Pile) -> Answer {
    let (who, before) = match at {
        Where::Body(who, before) => (who, before),
        _ => (u8::MAX, 0),
    };
    let there = |id: &Id| {
        let packed = pile.things.get(*id);
        packed.is_some_and(|packed| lies_there(packed.place))
    };
    let parts = pile.seen.iter();
    let parts = parts.map(|(id, part)| (part.clone(), there(id))).collect();
    Answer::Bare { who, before, parts }
}
