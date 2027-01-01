use std::sync::Arc;

use anyhow::{Context, Result};
use backup_sim::character::Stat;
use backup_sim::stash::Slot;
use backup_sim::time::Time;
use beam::{Manager, Scene, SceneBehavior};
use uuid::Uuid;

use super::Writing;
use super::booth::Booth;
use super::gunbench::{self, Gunbench};
use super::input::{Input, Typed};
use super::messages::{self, Messages};
use super::pages::{Outcome, Pages};
use super::party::{self, Agree, Goes, Watch};
use super::portrait::Portrait;
use super::region::Region;
use super::screens::{Act, Mode, Screen, Tab, Trade, lounge, maps as places};
use super::settling::{Settling, There};
use super::shop::{Counter, Heard, NO_RADIO};
use super::stash::{Drag, View, Words};
use super::terminal::{self, Closely, Held, Mirror, Panel, Pictures, Points, Session};
use super::together::{Gathers, Next, Together};
use super::workbench::{self, Bench};
use crate::config::keys;
use crate::content::kit::Kit;
use crate::content::looks;
use crate::content::maps;
use crate::content::placeholders::{MOST_ROWS, STASH_SIZE};
use crate::content::recipes;
use crate::content::traders::{self, MONEY};
use crate::logging::events;
use crate::online::connection::Connection;
use crate::online::live::{self, Begins};
use crate::online::messages::{Data, Ticket};
use crate::online::people::{At, Raids, State, Wish};
use crate::online::things::stash;
use crate::online::version::Version;
use crate::online::{AWAY, Right};
use crate::raid::{self, Loading, Setup};
use crate::stage::Stage;
use crate::storage::stash::Locker;
use crate::trade::Deal;
use crate::trade::market;
use crate::utils::now::Now;

pub const NAME: &str = "menu";
/// Where the money is on the stash screen: beside its way back.
const MONEY_AT: (f32, f32) = (153.0, 37.0);
/// Pictures of things that come while the menu is there: enough for one on every tile of the
/// largest stash.
const MORE: usize = MOST_ROWS as usize * STASH_SIZE.wide as usize;

/// How long a raid may wait for the server, in seconds: it may still look at the one before.
const STARTS: f32 = 15.0;
/// So short that it goes on the glass.
const NO_DEAL: &str = "No connection: no deal";
const AWAY_DEAL: &str = "In a raid: no deal";
const NO_RAID: &str = "Nobody answers. One has to be online to go into a raid";

/// How much of the glass's own green is on the player's figure there. Colours have to be told apart.
const GLASS: f32 = 0.12;

/// The menu with these screens open, the last on top, and over them perhaps the messages.
pub fn new(
    stage: &Stage,
    path: &[Screen],
    seed: Option<u64>,
    now: Now,
    locker: Locker,
    messages: bool,
) -> Result<Scene> {
    // Said here if a file of theirs is broken.
    traders::open()?;
    maps::open()?;
    recipes::open()?;
    looks::open()?;
    let booth = Booth::new(stage)?;
    let pictures = Pictures::new(booth.camera(), stage)?;
    let mut pages = Pages::new(path);
    if matches!(pages.screen(), Screen::Maps(_)) {
        pages.select(stage.settings().map.number());
    }
    booth.look_from(pages.screen());
    let together = Together::new(&locker);
    // The nodes have to be in the scene, which needs its behaviour first.
    let scene = Scene::with_behavior(
        NAME,
        Menu {
            stage: stage.clone(),
            seed,
            now,
            pages,
            booth: booth.clone(),
            locker,
            drag: Drag::default(),
            view: None,
            session: Session::default(),
            terminal: None,
            pictures,
            counter: Counter::default(),
            looked: Screen::Title,
            bench: Bench::default(),
            sheet: None,
            gunbench: Gunbench::default(),
            built: None,
            typed: Typed::default(),
            closely: Closely::default(),
            settling: Settling::default(),
            held: Held::default(),
            points: Points::default(),
            mirror: Mirror::default(),
            glass: None,
            panel: None,
            writing: None,
            region: None,
            told: None,
            messages: Messages::new(messages),
            above: None,
            together,
            starts: None,
            maps: party::Maps::default(),
            watch: Watch::default(),
            gathers: None,
            loading: None,
            goes: None,
            time: 0.0,
        },
    );
    scene.add(booth.camera());
    Ok(scene)
}

/// Which of the things worth knowing is said before this raid, from when it is called.
fn tip(raid: Uuid) -> usize {
    raid.as_u64_pair().1 as usize
}

fn write(writing: &mut Writing, words: Vec<Words>) {
    for Words { words, at, color } in words {
        writing.plain(&words, at.0, at.1, color);
    }
}

struct Menu {
    stage: Stage,
    /// For the levels of all raids, in place of one of its own for each.
    seed: Option<u64>,
    /// What time it is in the game.
    now: Now,
    pages: Pages,
    booth: Booth,
    locker: Locker,
    drag: Drag,
    view: Option<View>,
    session: Session,
    terminal: Option<terminal::View>,
    pictures: Pictures,
    counter: Counter,
    /// The screen that was open the last time, for what has to be asked when one is.
    looked: Screen,
    bench: Bench,
    sheet: Option<workbench::View>,
    gunbench: Gunbench,
    /// The gunbench as it is seen.
    built: Option<gunbench::View>,
    /// What was typed in this frame, for the names there.
    typed: Typed,
    closely: Closely,
    /// What was clicked twice is not clicked on again when it is another page.
    settling: Settling<There>,
    held: Held,
    points: Points,
    mirror: Mirror,
    /// The player's own figure: on the glass, and large.
    glass: Option<Portrait>,
    panel: Option<Panel>,
    writing: Option<Writing>,
    region: Option<Region>,
    /// The server's version, once the player has been told that it does not go with the game.
    told: Option<Version>,
    /// Friends, notifications and the party, over everything else.
    messages: Messages,
    above: Option<messages::View>,
    /// The way of the party into a raid, and home again.
    together: Together,
    /// The raid that is to begin once the server knows of all that was done, and for how long yet.
    starts: Option<(Outcome, f32)>,
    /// Which maps the party and the lounge are about.
    maps: party::Maps,
    /// What changes in the party without the player.
    watch: Watch,
    /// What is seen until a raid with others is there, since when, and which one it is.
    gathers: Option<(Uuid, f32, Pages)>,
    /// The raid that is getting ready, and what is seen meanwhile.
    loading: Option<(Loading, Pages)>,
    /// Which one that is, if it is one with others.
    goes: Option<Uuid>,
    /// Seconds since the menu was first shown.
    time: f32,
}

impl Menu {
    /// The player goes to this map, by its number, and will find it chosen next time.
    fn remember(&self, map: usize) {
        let id = maps::Id::of_number(map);
        if self.stage.settings().map != id {
            self.stage.store().change(|settings| settings.map = id);
        }
    }

    /// Whoever has nothing left to go in with is given something.
    fn help_out(&mut self) {
        if self.stage.online().may_deal().is_err() {
            return;
        }
        match self.locker.help_out() {
            Ok(true) => {
                tracing::info!(event = events::KIT_GIVEN);
                self.did(Deal::Help);
            }
            Ok(false) => {}
            Err(error) => self.stage.fail(error),
        }
    }

    /// The server is asked for whatever was done here, if things are up to one.
    fn did(&self, deal: Deal) {
        let online = self.stage.online();
        online.did(deal, &self.locker, &self.stage.character());
    }

    fn follow(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Opened(screen) => {
                self.starts = None;
                tracing::info!(event = events::SCREEN_OPENED, screen = screen.name());
                match screen {
                    // Where one went last is chosen already.
                    Screen::Maps(_) => self.pages.select(self.stage.settings().map.number()),
                    Screen::Looks(kind) => self.pages.restart(self.stage.looks().number(kind)),
                    Screen::Lounge(_, map) => {
                        self.remember(map);
                        self.help_out();
                    }
                    Screen::Gunbench => self.gunbench = Gunbench::open(&self.locker),
                    _ => {}
                }
                self.stage.store().save();
            }
            Outcome::Adjust(setting, up) => self.stage.adjust(setting, up),
            Outcome::Slide(setting, percent) => self.stage.slide(setting, percent),
            Outcome::Bind(action, bind) => {
                let moved = self.stage.bind(action, bind);
                self.pages.tell(moved);
            }
            Outcome::UsualKeys => self.stage.usual_keys(),
            Outcome::Start(mode, map) => {
                if let Some(server) = self.stage.online().apart() {
                    let opened = self.pages.open(Screen::Apart(server));
                    return self.follow(opened);
                }
                if let Some(goes) = self.party() {
                    self.starts = None;
                    return self.wish(Wish::Ready(!goes.is_ready));
                }
                // One that has been handed out, or else any.
                let online = self.stage.online();
                let is_theirs = online.is_there();
                let any = self.seed.is_none() || is_theirs;
                let is_settled = online.is_settled();
                let ticket = (any && is_settled).then(|| online.ticket()).flatten();
                if is_theirs && ticket.is_none() {
                    self.starts.get_or_insert((outcome, STARTS));
                    return;
                }
                self.starts = None;
                // Loading takes a moment, for which a song would stutter.
                self.stage.hush();
                let pack = self.locker.taken_along(raid::ROOM);
                let (chance, seed) = Uuid::new_v4().as_u64_pair();
                let ticket = ticket.unwrap_or_else(|| Ticket {
                    raid: Uuid::new_v4(),
                    seed: self.seed.unwrap_or(seed),
                    chance,
                });
                let character = self.stage.character();
                let going = online.going(ticket.raid, &self.locker, &character);
                let raid = pack.and_then(|pack| {
                    let setup = Setup {
                        mode: mode.name(),
                        seed: ticket.seed,
                        going,
                        map: Some(maps::Id::of_number(map)),
                        kit: Kit {
                            looks: self.stage.looks(),
                            ..self.locker.kit()
                        },
                        pack: Some(pack),
                        chance: ticket.chance,
                        time: self.now.time(),
                        waves: Some(0),
                        ..Setup::default()
                    };
                    Loading::new(&self.stage, setup)
                });
                match raid {
                    Ok(raid) => {
                        self.locker.set_out();
                        let screen = Screen::Loading(map, ticket.chance as usize);
                        self.loading = Some((raid, Pages::new(&[screen])));
                    }
                    Err(error) => self.stage.fail(error),
                }
            }
            Outcome::Spend(_) if self.stage.online().may_deal().is_err() => {
                self.refuse();
            }
            Outcome::Spend(stat) => {
                let goes = self.points.choose(stat, &self.stage.character());
                if goes && self.stage.change_character(|one| one.spend(stat)) {
                    let points = self.stage.character().stats().get(stat);
                    tracing::info!(event = events::POINT_SPENT, stat = ?stat, points);
                    self.stage.save_character();
                    self.know_charisma();
                    self.did(Deal::Spend { stat: stat as u8 });
                }
            }
            Outcome::Wear(kind, number) => {
                if self.stage.looks().number(kind) != number {
                    self.stage.wear(kind, number);
                    let ids = self.stage.looks().ids();
                    tracing::info!(event = events::LOOK_WORN, look = ids[kind as usize]);
                }
            }
            Outcome::Deal(row, all) => {
                let may = self.stage.online().may_deal();
                let heard = match may {
                    Ok(()) => self.counter.choose(row, all, &mut self.locker),
                    Err(AWAY) => Some(self.counter.refuse(AWAY_DEAL)),
                    Err(_) => Some(self.counter.refuse(NO_DEAL)),
                };
                if let Some(deal) = self.counter.dealt() {
                    self.did(deal);
                }
                if let Some(wish) = self.counter.wished() {
                    self.stage.online().wants(wish);
                }
                self.hear(heard);
            }
            Outcome::Make(row) => {
                let level = self.stage.character().stats().crafts();
                let may = self.stage.online().may_deal();
                let heard = match may {
                    Ok(()) => self.bench.choose(row, &mut self.locker, level),
                    Err(why) => Some(self.bench.refuse(why)),
                };
                if let Some(deal) = self.bench.made() {
                    self.did(deal);
                }
                self.hear(heard);
            }
            Outcome::Range => self.go_to_range(),
            Outcome::Refused => self.stage.deal_sound(Heard::Refusal.sound()),
            Outcome::Exit => self.stage.manager.close(),
            // Only there is something to go back to in a raid's own menu, and on the range.
            Outcome::Resume | Outcome::Abandon | Outcome::SetUp | Outcome::Round(_) => {}
        }
    }
}

impl Menu {
    /// What decides what is on the computer's glass.
    fn seen(&self) -> terminal::Seen<'_> {
        terminal::Seen {
            pages: &self.pages,
            session: &self.session,
            counter: &self.counter,
            closely: &self.closely,
            points: &self.points,
            mirror: &self.mirror,
            looks: self.stage.looks(),
        }
    }

    /// Say on the main menu that the server does not go with the game, once, and no longer than
    /// that is so.
    fn check_version(&mut self) {
        let apart = self.stage.online().apart();
        if apart.is_none() {
            self.told = None;
        }
        let outcome = match (self.pages.screen(), apart) {
            (Screen::Main, Some(server)) if self.told != apart => {
                self.told = apart;
                Some(self.pages.open(Screen::Apart(server)))
            }
            (Screen::Apart(server), _) if apart != Some(server) => self.pages.back(),
            _ => None,
        };
        if let Some(outcome) = outcome {
            self.follow(outcome);
        }
    }

    /// A deal, or something that was made: things have come or gone.
    fn hear(&mut self, heard: Option<Heard>) {
        let Some(heard) = heard else { return };
        self.stage.deal_sound(heard.sound());
        let view = self.view.as_mut();
        let made = view.map(|view| view.refresh(&self.locker, &self.stage.manager));
        if let Some(Err(error)) = made {
            self.stage.fail(error);
        }
    }

    /// The messages over the page. Returns what is left of the input for that.
    fn messages(&mut self, input: Input, manager: &Manager, delta: f32) -> Input {
        // On the title any key or click goes on, and the next key may be for something else.
        let is_free = self.pages.screen() != Screen::Title
            && self.pages.waiting().is_none()
            && self.drag.held.is_none()
            && !self.drag.asks()
            && !self.gunbench.is_typing();
        let online = self.stage.online();
        let (people, apart) = (online.people(), online.apart());
        let typed = Typed::read(manager);
        if !self.messages.is_open() {
            self.counter.type_price(&typed);
        }
        let left = self
            .messages
            .update(people, apart, (input, &typed), is_free, delta);
        self.typed = typed;
        left
    }

    /// What is written beside the recipes, while the workbench is open.
    fn recipes(&mut self, width: f32) -> Vec<Words> {
        let is_open = self.pages.screen() == Screen::Workbench;
        self.bench.at(is_open.then(|| self.pages.selected()));
        let Some(view) = &mut self.sheet else {
            return Vec::new();
        };
        if !is_open {
            view.clear();
            return Vec::new();
        }
        let level = self.stage.character().stats().crafts();
        self.pages.say(vec![format!("Crafting level {level}")]);
        let sheet = self.bench.sheet(self.pages.selected(), &self.locker, level);
        view.show(sheet.as_ref(), &self.pages, &self.locker, level, width)
    }

    /// The gunbench, while it is open. Returns the words that go with it.
    fn work(&mut self, input: &Input, delta: f32) -> Vec<Words> {
        if self.pages.screen() != Screen::Gunbench {
            if let Some(view) = &mut self.built {
                view.clear();
            }
            return Vec::new();
        }
        let input = Input {
            click: input.click && !self.messages.is_open(),
            ..*input
        };
        let may = self.stage.online().may_deal();
        let done = self
            .gunbench
            .update((&input, &self.typed), &mut self.locker, may, delta);
        if let Some(deal) = done.0 {
            tracing::info!(event = events::GUN_BUILT, money = self.locker.money);
            self.did(deal);
        }
        self.hear(done.1);
        let view = self.built.as_mut();
        let keys = self.stage.settings().keys;
        let words = view.map(|view| {
            let (locker, pointer) = (&self.locker, input.pointer);
            view.show(&self.gunbench, locker, &keys, pointer, input.width)
        });
        words.unwrap_or_default()
    }

    /// The player's own figure beside the pages about them. Returns the words that go with it.
    fn figure(&mut self, width: f32) -> Vec<Words> {
        let (Some(glass), Some(panel)) = (&mut self.glass, &mut self.panel) else {
            return Vec::new();
        };
        glass.clear();
        panel.clear();
        // The computer may only just be starting.
        let ready = self.session.here() && self.session.starting().is_none();
        if self.pages.screen().section().is_none() || !ready {
            return Vec::new();
        }
        let looks = self.stage.looks();
        let outfit = self.mirror.outfit(&self.pages, looks, &self.locker);
        if let Some((area, turning)) = self.mirror.glass(width) {
            glass.show(&outfit, turning, area, width, self.time);
        }
        panel.show(&self.mirror, &outfit, &self.locker, width, self.time)
    }

    /// Traders ask what is owned about it, not who owns it.
    fn know_charisma(&mut self) {
        self.locker.charisma = self.stage.character().stats().charms();
    }

    /// What a trader's list shows, which changes with every deal.
    fn deal(&mut self) {
        let screen = self.pages.screen();
        let online = self.stage.online();
        let is_there = online.is_there() && online.may_deal().is_ok();
        let is_at_market = screen.tab() == Some(Tab::Market);
        let lacks = is_at_market.then(|| {
            let level = self.stage.character().stats().crafts();
            self.bench.for_a_radio(&self.locker, level)
        });
        self.counter
            .connect(is_there, lacks.flatten(), &self.locker);
        if screen != self.looked {
            self.looked = screen;
            if screen.tab() == Some(Tab::Market) {
                online.wants(market::Wish::Look);
            }
        }
        if self.counter.look(screen, &self.locker) {
            self.pages.restart(0);
        }
        if screen.is_list() {
            self.pages.list(self.counter.offers().len());
            self.counter.at(self.pages.selected());
        }
    }

    /// What the lounge and the stash show of what the player owns.
    ///
    /// Returns what is written beside the tiles.
    fn kit(&mut self, input: &Input, width: f32, delta: f32) -> Vec<Words> {
        let is_character = self.pages.screen() == Screen::Terminal(Tab::Character);
        let stat = Stat::ALL.get(self.pages.selected()).copied();
        let character = self.stage.character();
        self.points.at(stat.filter(|_| is_character), &character);
        match self.pages.screen() {
            Screen::Lounge(_, map) => {
                let stats = self.stage.character().stats();
                let goes = self.party();
                self.pages.call(Goes::row(goes.as_ref()));
                let mut lines = vec![lounge::whither(map)];
                lines.extend(goes.iter().flat_map(Goes::lines));
                if goes.is_none() && self.others().is_some() {
                    lines.push("No connection to your party: you would go alone".into());
                }
                let warns_from = lines.len() + lounge::TOLD;
                lines.extend(lounge::lines(&self.locker, stats));
                lines.extend(self.watch.asks().map(String::from));
                lines.extend(self.together.says().map(String::from));
                lines.extend(self.starts.as_ref().map(|_| "One moment".into()));
                self.pages.say(lines);
                self.pages.warn_from(warns_from);
                self.drag = Drag::default();
                if let Some(view) = &mut self.view {
                    view.show_worn(&self.locker, width);
                }
                return Vec::new();
            }
            Screen::Stash => {
                if self.drag.go_on(input, &mut self.locker, delta) {
                    self.locker.save();
                    let online = self.stage.online();
                    online.moved(&self.locker, &self.stage.character());
                    let manager = &self.stage.manager;
                    let view = self.view.as_mut();
                    let made = view.map(|view| view.refresh(&self.locker, manager));
                    if let Some(Err(error)) = made {
                        self.stage.fail(error);
                    }
                }
                let (stash, catalogue) = (&self.locker.stash, &self.locker.catalogue);
                let held = self.drag.held.map(|held| held.id);
                let named = held.or_else(|| self.drag.meant(input.pointer, stash, catalogue));
                let name = named.and_then(|id| Some(Locker::called(&stash.get(id)?.item)));
                let line = match (name, held) {
                    (Some(name), Some(_)) => format!("{name}: R turns it"),
                    (Some(name), None) => name,
                    (None, _) => {
                        let weight = lounge::weight(&self.locker, self.stage.character().stats());
                        format!("{weight}   Shift+click moves things")
                    }
                };
                let online = self.stage.online();
                let is_heard = !online.is_there() || online.may_deal().is_ok();
                self.pages.say(vec![match is_heard {
                    true => line,
                    false => "Nobody answers: what you move now may not stay".into(),
                }]);
                let view = self.view.as_mut();
                let words =
                    view.map(|view| view.show(&self.locker, &self.drag, input.pointer, width));
                if self.drag.covers_all() {
                    self.pages.say(vec!["Esc goes back".into()]);
                    return words.unwrap_or_default();
                }
                let mut words = words.unwrap_or_default();
                let money = format!("{} {MONEY}", self.locker.money);
                words.push(Words::plain(&money, MONEY_AT));
                if let Some(view) = &mut self.view {
                    view.show_details(
                        &self.locker,
                        &self.drag,
                        input.pointer,
                        input.width,
                        &mut words,
                    );
                }
                return words;
            }
            Screen::Maps(_) => {
                let mut lines = places::lines(self.pages.selected());
                let leader = self.party().and_then(|goes| goes.leader);
                lines.extend(leader.map(|leader| format!("{leader} chooses where you go")));
                self.pages.say(lines);
            }
            _ => {}
        }
        // Not on the stash screen: nothing can be held, and there are no tiles.
        self.drag = Drag::default();
        if let Some(view) = &mut self.view {
            view.clear();
        }
        Vec::new()
    }
}

impl Menu {
    /// Say that nobody answers.
    fn refuse(&mut self) {
        if let Err(why) = self.stage.online().may_deal() {
            self.messages.say(why);
            self.stage.deal_sound(Heard::Refusal.sound());
        }
    }

    /// Show what the player really has, if the server says that this is something else, and go
    /// into a raid that waited for its answer.
    fn put_right(&mut self, delta: f32) {
        if let Some(Right { home, says }) = self.stage.online().right() {
            self.starts = None;
            self.locker.was_helped = home.helped;
            if let Err(error) = self.take_over(&home.data) {
                self.stage.fail(error);
            }
            if let Some(says) = says {
                self.messages.say(says);
            }
        }
        if let Some(news) = self.stage.online().news() {
            let heard = self.counter.hear(news, &self.locker);
            self.hear(heard);
        }
        if let Some((outcome, left)) = self.starts.take() {
            if left <= 0.0 {
                let is_away = self.stage.online().is_away();
                return self.messages.say(if is_away { AWAY } else { NO_RAID });
            }
            self.starts = Some((outcome, left - delta));
            self.follow(outcome);
        }
    }
    /// To the range, with a copy of everything that the player owns. Nothing is told to anybody, and
    /// nothing of it is ever written.
    fn go_to_range(&mut self) {
        if !recipes::has_range(&self.locker.made) {
            return self.stage.deal_sound(Heard::Refusal.sound());
        }
        self.stage.hush();
        let setup = Setup::on_the_range(self.locker.to_try(), self.stage.looks());
        match Loading::new(&self.stage, setup) {
            Ok(range) => {
                self.loading = Some((range, Pages::new(&[Screen::RangeLoading])));
            }
            Err(error) => self.stage.fail(error),
        }
    }

    /// Whom the player would go with now, and whether there is a connection to them.
    fn others(&self) -> Option<(Goes, bool)> {
        let known = self.stage.online().people()?.known();
        Some((Goes::with(known.state.as_deref()?)?, known.is_up))
    }

    /// The same, if there is one. Without, the player goes alone.
    fn party(&self) -> Option<Goes> {
        self.others()
            .filter(|(_, is_up)| *is_up)
            .map(|(goes, _)| goes)
    }

    fn wish(&self, wish: Wish) {
        if let Some(people) = self.stage.online().people() {
            people.wish(wish);
        }
    }

    /// Have the lounge and the party be about the same map.
    fn agree(&mut self) {
        let lounge = match self.pages.screen() {
            Screen::Lounge(Mode::Tunnels, map) => Some(map),
            _ => None,
        };
        match self.maps.agree(self.party().as_ref(), lounge) {
            Some(Agree::Show(map)) => {
                self.pages
                    .become_another(Screen::Lounge(Mode::Tunnels, map));
                self.remember(map);
            }
            Some(Agree::Tell(map)) => {
                if let Some(map) = maps::all().get(map) {
                    self.wish(Wish::GoTo(map.id.into()));
                }
            }
            None => {}
        }
    }

    /// Go with the others when it is time, and take over what the server says of that.
    fn go_together(&mut self, delta: f32) {
        let online = self.stage.online().clone();
        let Some(people) = online.people() else {
            return;
        };
        let join = || online.join(&self.locker, &self.stage.character(), self.stage.looks());
        match self.together.update(people, join, delta) {
            Next::Nothing => {}
            Next::Stay(why) => self.messages.say(why),
            Next::Home(data) => {
                self.together.is_home();
                if let Err(error) = self.take_over(&data) {
                    self.stage.fail(error);
                }
            }
            Next::Go(begins) => {
                self.locker.set_out();
                self.stage.hush();
                self.drag = Drag::default();
                let raid = begins.raid;
                let begun = self.begin_together(begins, people.connection().clone());
                match begun {
                    Ok(loading) => (self.loading, self.goes) = (Some(loading), Some(raid)),
                    Err(error) => self.stage.fail(error),
                }
            }
        }
    }

    fn begin_together(
        &self,
        begins: Arc<Begins>,
        connection: Connection,
    ) -> Result<(Loading, Pages)> {
        let maps = maps::open()?;
        let map = maps.iter().position(|map| map.id == begins.map);
        let map = map.context("there is no such map")?;
        let pack = live::pack::taken(begins.me, &begins.things)?;
        let screen = Screen::Loading(map, tip(begins.raid));
        let others = (0..).zip(&begins.players);
        let others = others.filter(|(who, _)| *who != begins.me);
        let friends = others.map(|(who, mate)| Ok((who, live::pack::appearance(mate)?)));
        let friends = friends.collect::<Result<_>>()?;
        let setup = Setup {
            mode: "together",
            me: begins.me,
            friends,
            seed: begins.seed,
            chance: begins.chance,
            time: Time::from_steps(begins.time),
            map: Some(maps::Id::of_number(map)),
            kit: Kit {
                looks: self.stage.looks(),
                ..pack.kit()
            },
            pack: Some(pack),
            waves: Some(0),
            together: Some(live::Together { connection, begins }),
            ..Setup::default()
        };
        Ok((Loading::new(&self.stage, setup)?, Pages::new(&[screen])))
    }

    /// What the player has is what the server says, and nothing else.
    fn take_over(&mut self, data: &Data) -> Result<()> {
        let stash = stash(&data.things, &data.made, &self.locker.catalogue)?;
        let character = data.person.character();
        let character = character.context("nobody is like this")?;
        self.drag = Drag::default();
        self.locker.take_over(stash, data.money, data.made.clone());
        self.stage.change_character(|one| *one = character);
        self.stage.save_character();
        self.know_charisma();
        self.counter.list_anew(&self.locker);
        self.stage.online().has(&self.locker, &character);
        let view = self.view.as_mut();
        let made = view.map(|view| view.refresh(&self.locker, &self.stage.manager));
        made.unwrap_or(Ok(()))
    }

    /// Whether the raid with others that is getting ready is no longer to be gone to.
    fn stays(&mut self, back: bool) -> bool {
        let online = self.stage.online().clone();
        let (Some(goes), Some(people)) = (self.goes, online.people()) else {
            return false;
        };
        let is_elsewhere = match &mut self.loading {
            Some((raid, _)) => raid.is_elsewhere(),
            None => return false,
        };
        if back {
            people.leave(goes);
        } else if is_elsewhere {
            people.let_be(goes);
        }
        back || is_elsewhere || matches!(people.known().raid, Raids::Nowhere)
    }

    /// Tell the player what others have changed in the party.
    fn watch(&mut self) {
        let online = self.stage.online().clone();
        let known = online.people().map(|people| people.known());
        let state = known.as_ref().and_then(|known| known.state.as_deref());
        let Some(told) = self.watch.update(state) else {
            return;
        };
        if !told.is_empty() {
            let ready = state.is_some_and(State::is_ready);
            tracing::info!(event = events::PARTY_CHANGED, ready);
            self.stage.deal_sound("notice");
        }
        self.messages.note(told);
    }

    /// Show that a raid with others is about to begin, from when everybody is ready until it is
    /// there. Returns whether one is.
    fn gather(&mut self, width: f32, delta: f32) -> bool {
        let Some(Gathers { raid, map, says }) = self.together.gathers() else {
            self.gathers = None;
            return false;
        };
        let before = self.gathers.take().filter(|(which, ..)| *which == raid);
        let (_, since, mut pages) = before.unwrap_or_else(|| {
            let number = maps::all().iter().position(|one| one.id == map);
            let screen = Screen::Loading(number.unwrap_or(0), tip(raid));
            self.drag = Drag::default();
            (raid, 0.0, Pages::new(&[screen]))
        });
        // Something has to move, or it looks as if the game had stopped.
        let dots = ".".repeat(1 + (since * 2.0) as usize % 3);
        // What is worth knowing stays where it is when the loading begins.
        let tip = pages.page().lines.last().cloned().unwrap_or_default();
        pages.say(vec![format!("{says}{dots}"), "Esc stays here".into(), tip]);
        self.show_only(&pages, 0.0, width, delta);
        self.gathers = Some((raid, since + delta, pages));
        self.stage.frame(delta, false);
        true
    }

    /// Nothing but this page, while something is getting ready.
    fn show_only(&mut self, pages: &Pages, share: f32, width: f32, delta: f32) {
        self.messages.close();
        if let Some(above) = &mut self.above {
            above.show(&self.messages, width);
        }
        self.booth
            .stand_radio(recipes::has_radio(&self.locker.made));
        self.booth.update(self.pages.screen(), self.time, delta);
        if let (Some(writing), Some(terminal)) = (&mut self.writing, &mut self.terminal) {
            terminal.clear();
            writing.fps(self.stage.fps(), width);
            writing.show(pages, &self.stage.settings(), self.time);
            writing.progress(share, width);
        }
        if let Some(view) = &mut self.view {
            view.clear();
        }
        if let Some(sheet) = &mut self.sheet {
            sheet.clear();
        }
        if let Some(built) = &mut self.built {
            built.clear();
        }
        if let Some(region) = &mut self.region {
            region.show(pages, self.now.time(), width);
        }
        if let Some(panel) = &mut self.panel {
            panel.clear();
        }
        if let Some(glass) = &self.glass {
            glass.clear();
        }
    }

    /// Go on with the raid that is getting ready, and show that. Returns whether there is one.
    fn wait(&mut self, width: f32, delta: f32, back: bool) -> bool {
        if self.stays(back) {
            (self.loading, self.goes) = (None, None);
        }
        let Some((mut raid, mut pages)) = self.loading.take() else {
            return false;
        };
        if let Some(names) = raid.waits_for() {
            let names = match names.is_empty() {
                true => String::new(),
                false => format!("Waiting for {}", names.join(", ")),
            };
            pages.say(vec![names, "Esc stays here".into()]);
        }
        let ready = raid.go_on(&self.stage);
        self.show_only(&pages, raid.share(), width, delta);
        match ready {
            Ok(None) => self.loading = Some((raid, pages)),
            Ok(Some(raid)) => {
                self.goes = None;
                self.stage.show_new(&raid);
            }
            Err(error) => {
                self.goes = None;
                self.stage.fail(error);
            }
        }
        self.stage.frame(delta, false);
        true
    }

    /// Put away what came out of a raid.
    fn come_home(&mut self, manager: &Manager) {
        let Some(pack) = self.stage.brought_home() else {
            return;
        };
        let view = self.view.as_mut();
        let home = self.locker.bring_home(&pack).and_then(|()| {
            let made = view.map(|view| view.refresh(&self.locker, manager));
            made.unwrap_or(Ok(()))
        });
        if let Err(error) = home {
            self.stage.fail(error);
        }
    }
}

impl SceneBehavior for Menu {
    fn init(&mut self, scene: &Scene, manager: &Manager) {
        // Boxes first, so that words are drawn over them.
        match View::new("things", scene, &self.stage, &self.locker, MORE) {
            Ok(view) => self.view = Some(view),
            Err(error) => return self.stage.fail(error),
        }
        match workbench::View::new(scene, &self.stage, &self.locker) {
            Ok(sheet) => self.sheet = Some(sheet),
            Err(error) => return self.stage.fail(error),
        }
        match gunbench::View::new(scene, &self.stage) {
            Ok(built) => self.built = Some(built),
            Err(error) => return self.stage.fail(error),
        }
        // Behind the glass, which leaves room for it.
        match Portrait::new("oneself", scene, &self.stage, GLASS) {
            Ok(glass) => self.glass = Some(glass),
            Err(error) => return self.stage.fail(error),
        }
        let below = terminal::View::below(scene);
        match Panel::new(scene, &self.stage) {
            Ok(panel) => self.panel = Some(panel),
            Err(error) => return self.stage.fail(error),
        }
        self.region = Some(Region::new(scene));
        self.writing = Some(Writing::new(scene));
        self.terminal = Some(terminal::View::new(scene, below));
        self.above = Some(messages::View::new(scene));
        scene.init_children(manager);
    }

    fn on_enter(&mut self, _: &Scene, manager: &Manager) {
        // Two raids cannot have the same meshes. The next one is made during an update, and
        // the last would only go after that.
        self.stage.forget(raid::NAME);
        let pointer = (manager.get_mouse_x() as f32, manager.get_mouse_y() as f32);
        self.settling.begin(pointer);
        self.come_home(manager);
        // Whoever has lost it all is not to go again with bare hands by pressing one key too many.
        let guns = [Slot::FirstWeapon, Slot::SecondWeapon];
        let is_armed = guns.iter().any(|slot| self.locker.worn(*slot).is_some());
        if matches!(self.pages.screen(), Screen::Lounge(..)) && !is_armed {
            self.pages.select(lounge::STASH);
        }
        let (online, character) = (self.stage.online(), self.stage.character());
        if !self.together.is_busy() {
            online.has(&self.locker, &character);
        }
        if let Some(people) = online.people() {
            people.go(At::Lounge);
        }
    }

    fn update(&mut self, scene: &Scene, delta: f32, manager: &Manager) {
        self.time += delta;
        self.know_charisma();
        let width = manager.get_screen_width() as f32;
        let back = manager.is_key_pressed(keys::ESCAPE);
        let stays = back && self.goes.is_some();
        // The same key is not to close the page below, too.
        if self.wait(width, delta, stays) || stays {
            return scene.update_children(delta, manager);
        }
        if let Some((raid, ..)) = self.gathers.take_if(|_| back) {
            if let Some(people) = self.stage.online().people() {
                people.leave(raid);
            }
            self.together.stays(raid);
            return scene.update_children(delta, manager);
        }
        self.go_together(delta);
        self.watch();
        self.put_right(delta);
        // The page before is not to be seen for a moment in between.
        if self.wait(width, 0.0, false) || self.gather(width, delta) {
            return scene.update_children(delta, manager);
        }
        self.agree();
        self.pages.fit(width);
        let input = Input::read(manager, &self.stage.settings().keys);
        let input = self.messages(input, manager, delta);
        let mut input = self.session.update(self.pages.screen(), input, delta);
        let there = There {
            page: self.pages.asks(),
            throws_away: self.drag.is_sure(),
            starts: self.session.starting().is_some(),
            bench: self.gunbench.asks(),
        };
        self.settling.update(there, &mut input, delta);
        self.held.update(&mut input, self.pages.is_long(), delta);
        // Before moving along the rows, of which there may be more or fewer now.
        self.deal();
        let clicked = terminal::clicks(self.seen(), &mut input);
        self.counter.ask_more(input.dearer);
        let offers = self.counter.offers();
        let input = self.closely.update(&mut self.pages, offers, &input);
        let mut input = self.mirror.update(&self.pages, &input, delta);
        if let Some(row) = self.counter.turn(&input, clicked) {
            self.pages.list(self.counter.offers().len());
            self.pages.restart(row);
        }
        // A list at the pointer has it all to itself.
        let asked = self.drag.asks();
        let made = &self.locker.made;
        let rooms = [
            (recipes::has_gunbench(made), Act::Open(Screen::Gunbench)),
            (recipes::has_range(made), Act::Range),
        ];
        let shut = rooms.into_iter().filter(|(is_open, _)| !is_open);
        let shut = shut.map(|(_, act)| (act, "Build it at the workbench"));
        let mut shut: Vec<_> = shut.collect();
        if !recipes::has_radio(made) {
            let trades = [Trade::Buy, Trade::Sell].map(|trade| Act::Open(Screen::Market(trade)));
            shut.extend(trades.map(|act| (act, NO_RADIO)));
        }
        self.pages.shut(shut);
        // A name is typed there, and no letter of it is for the page.
        let is_at_bench = self.pages.screen() == Screen::Gunbench;
        let is_typing = self.gunbench.is_typing() && is_at_bench;
        let outcome = match asked {
            true if input.back => {
                self.drag.close();
                None
            }
            true => None,
            false if is_typing => None,
            false if input.back && self.drag.close() => None,
            false if is_at_bench && input.back && self.gunbench.back() => None,
            // The rows there are those of the bench.
            false if is_at_bench => self.pages.update(&Input {
                choose: false,
                inventory: false,
                ..input
            }),
            false => self.pages.update(&input),
        };
        if let Some(outcome) = outcome {
            if matches!(outcome, Outcome::Opened(_)) {
                // It was for the page before, and not for what lies there on this one.
                (input.click, input.context, input.choose) = (false, false, false);
            }
            self.follow(outcome);
        }
        self.check_version();
        self.deal();
        self.closely.look(&self.pages, &self.counter, &self.locker);
        let mut words = self.kit(&input, width, delta);
        let figure = self.figure(width);
        words.extend(self.recipes(width));
        words.extend(self.work(&input, delta));
        if let Some(region) = &mut self.region {
            words.extend(region.show(&self.pages, self.now.time(), width));
        }
        self.booth
            .stand_radio(recipes::has_radio(&self.locker.made));
        self.booth.update(self.pages.screen(), self.time, delta);
        if let (Some(writing), Some(terminal)) = (&mut self.writing, &mut self.terminal) {
            writing.fps(self.stage.fps(), width);
            if self.pages.screen().in_terminal() {
                // Opened just now, it has not been told yet.
                self.session
                    .update(self.pages.screen(), Input::default(), 0.0);
                let character = self.stage.character();
                let who = self.pages.selected();
                let has_one = self.pages.screen() == Screen::Terminal(Tab::Traders);
                let help = match has_one {
                    true => self.counter.help(who, &self.locker).to_vec(),
                    false => Vec::new(),
                };
                let seen = terminal::Seen {
                    pages: &self.pages,
                    session: &self.session,
                    counter: &self.counter,
                    closely: &self.closely,
                    points: &self.points,
                    mirror: &self.mirror,
                    looks: self.stage.looks(),
                };
                let about = (&character, self.locker.money, &*help);
                terminal.show(seen, about, writing, width, self.time);
                write(writing, figure);
            } else {
                terminal.clear();
                writing.show(&self.pages, &self.stage.settings(), self.time);
                write(writing, words);
            }
        }
        if let Some(above) = &mut self.above {
            above.show(&self.messages, width);
        }
        let seen = terminal::Seen {
            pages: &self.pages,
            session: &self.session,
            counter: &self.counter,
            closely: &self.closely,
            points: &self.points,
            mirror: &self.mirror,
            looks: self.stage.looks(),
        };
        if let Err(error) = self.pictures.update(seen, self.time, manager) {
            self.stage.fail(error);
        }
        self.stage.frame(delta, true);
        scene.update_children(delta, manager);
    }
}
