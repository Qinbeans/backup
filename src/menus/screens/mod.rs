//! What is on each screen. One file for each; nothing here draws.

mod apart;
pub mod character;
mod died;
mod earned;
mod escaped;
mod give_up;
mod gunbench;
pub mod keys;
mod loading;
pub mod lounge;
mod main_menu;
pub mod maps;
mod paused;
mod play;
mod range;
mod settings;
mod stash;
pub mod terminal;
mod title;
mod wip;
mod workbench;
mod workshop;

use backup_sim::character::Stat;

use crate::config::bindings::Action;
use crate::config::settings::Settings;
use crate::content::looks::Kind;
use crate::content::traders;
use crate::online::version::Version;
pub use character::Section;
pub use earned::Earned;
pub use keys::Group;
pub use settings::Setting;
pub use terminal::{Tab, Trade};

/// What kind of raid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Tunnels,
    Arena,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Tunnels => "The Tunnels",
            Self::Arena => "The Arena",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Main,
    Play,
    /// Where to go in this kind of raid.
    Maps(Mode),
    /// Getting ready to go to one of the maps, by its number.
    Lounge(Mode, usize),
    /// While a raid on one of the maps, by its number, is getting ready. The second number picks
    /// what is said meanwhile.
    Loading(usize, usize),
    Workshop,
    /// What can be made.
    Workbench,
    /// Where guns are built.
    Gunbench,
    Stash,
    /// The booth's computer.
    Terminal(Tab),
    /// What a trader in it sells, by their place in the list.
    Buy(usize),
    /// What that one takes of what lies in the stash.
    Sell(usize),
    /// What the player has done.
    Records,
    /// What they can look like, of one kind.
    Looks(Kind),
    Settings,
    Interface,
    Sound,
    /// All that has a key, in groups.
    Keys,
    Binds(Group),
    /// Dealing with other players.
    Market(Trade),
    /// While the range is getting ready.
    RangeLoading,
    /// Over the picture, on the range.
    RangePaused,
    /// What the gun there can fire.
    RangeRounds,
    /// What each gun has done there.
    RangeGuns,
    /// Over the picture, during a raid.
    Paused,
    /// Asks whether the raid is really given up.
    GiveUp,
    /// The end of a raid, for the dead.
    Died,
    /// The same for those who left.
    Escaped,
    /// Something of this name that does not exist yet.
    Wip(&'static str),
    /// The server is of this version, which does not go with the game.
    Apart(Version),
}

/// What choosing a row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Open(Screen),
    Back,
    /// Start a raid on one of the maps, by its number.
    Start(Mode, usize),
    /// Go to the range.
    Range,
    /// Have its targets stand again.
    SetUp,
    /// Fire this one of the kinds of round that go into the gun there.
    Round(usize),
    /// Go on with the raid.
    Resume,
    /// Give the raid up.
    Abandon,
    /// Put a point into this.
    Spend(Stat),
    /// Make something at the workbench, by its number.
    Make(usize),
    /// Put everything back on its usual key.
    UsualKeys,
    /// Close the game.
    Exit,
}

impl Act {
    /// What the row says that has to be chosen once more, for what nobody should do by accident.
    pub fn asks_again(self) -> Option<&'static str> {
        match self {
            Self::Exit => Some("Exit? Again to leave"),
            Self::UsualKeys => Some("All keys? Again to reset"),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Choice(&'static str, Act),
    /// Something that is turned up and down where it stands.
    Adjust(Setting),
    /// The same, with a bar to drag.
    Slide(Setting),
    /// The key that something is on.
    Bind(Action),
    /// One of a long list of things to buy or sell, by its number. What it says is with
    /// whoever deals.
    Deal(usize),
    /// Something to look like, by its number among those of the page.
    Look(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub title: &'static str,
    pub lines: Vec<String>,
    /// Whether those are below the rows, which stay in their place then however many there are.
    pub lines_below: bool,
    /// The first of them that is a warning, and so are all after it.
    pub warns_from: usize,
    pub rows: Vec<Row>,
    /// Where the title starts, in pixels of the small picture.
    pub title_top: f32,
    /// Where the lines and rows below it start.
    pub body: (f32, f32),
    /// How far a row can be clicked, from its start.
    pub reach: f32,
    /// From one row to the next.
    pub pitch: f32,
    /// Where the rows are that are places in the region, from its left and its top, from 0 to 1.
    /// Those after them are at the foot of the picture.
    pub places: Vec<[f32; 2]>,
    /// How many of the rows are there at once, where they may be too many for the glass. 0 is all
    /// of them.
    pub window: usize,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            title: "",
            lines: Vec::new(),
            lines_below: false,
            warns_from: usize::MAX,
            rows: Vec::new(),
            title_top: 24.0,
            body: (24.0, 60.0),
            reach: 190.0,
            pitch: super::pages::LINE,
            places: Vec::new(),
            window: 0,
        }
    }
}

impl Screen {
    /// The tab of the booth's computer this belongs to, if it is on there.
    pub fn tab(self) -> Option<Tab> {
        match self {
            Self::Terminal(tab) => Some(tab),
            Self::Buy(_) | Self::Sell(_) => Some(Tab::Traders),
            Self::Market(_) => Some(Tab::Market),
            Self::Records | Self::Looks(_) => Some(Tab::Character),
            _ => None,
        }
    }

    /// Which of the pages about the player this is.
    pub fn section(self) -> Option<Section> {
        match self {
            Self::Terminal(Tab::Character) => Some(Section::Stats),
            Self::Records => Some(Section::Records),
            Self::Looks(kind) => Some(Section::Looks(kind)),
            _ => None,
        }
    }

    pub fn in_terminal(self) -> bool {
        self.tab().is_some()
    }

    /// Whether it lists things to buy or to sell, with their pictures.
    pub fn is_list(self) -> bool {
        matches!(self, Self::Buy(_) | Self::Sell(_) | Self::Market(_))
    }

    /// The list before this one, where there are more than two.
    pub fn before(self) -> Option<Self> {
        match self {
            Self::Market(trade) => Some(Self::Market(trade.beside(false))),
            _ => self.across(),
        }
    }

    /// The other list of a trader who both sells and buys, or the next one of the market.
    pub fn across(self) -> Option<Self> {
        let (index, other) = match self {
            Self::Buy(index) => (index, Self::Sell(index)),
            Self::Sell(index) => (index, Self::Buy(index)),
            Self::Market(trade) => return Some(Self::Market(trade.beside(true))),
            _ => return None,
        };
        let trader = traders::all().get(index)?;
        (!trader.sells.is_empty() && !trader.takes.is_empty()).then_some(other)
    }

    pub fn page(self) -> Page {
        match self {
            Self::Title => title::page(),
            Self::Main => main_menu::page(),
            Self::Play => play::page(),
            Self::Maps(mode) => maps::page(mode),
            Self::Lounge(mode, map) => lounge::page(mode, map),
            Self::Loading(map, chance) => loading::page(map, chance),
            Self::Workshop => workshop::page(),
            Self::Workbench => workbench::page(),
            Self::Gunbench => gunbench::page(),
            Self::Stash => stash::page(),
            Self::Terminal(tab) => terminal::page(tab),
            Self::Buy(_) | Self::Sell(_) | Self::Market(_) => terminal::deals(),
            Self::Records => Section::Records.page(),
            Self::Looks(kind) => Section::Looks(kind).page(),
            Self::Settings => settings::page(),
            Self::Interface => settings::interface_page(),
            Self::Sound => settings::sound_page(),
            Self::Keys => keys::page(),
            Self::Binds(group) => keys::binds(group),
            Self::RangeLoading => range::loading(),
            Self::RangePaused => range::paused(),
            Self::RangeRounds => range::rounds(),
            Self::RangeGuns => range::guns(),
            Self::Paused => paused::page(),
            Self::GiveUp => give_up::page(),
            Self::Died => died::page(),
            Self::Escaped => escaped::page(),
            Self::Wip(name) => wip::page(name),
            Self::Apart(server) => apart::page(server),
        }
    }

    /// For the log.
    pub fn name(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Main => "main",
            Self::Play => "play",
            Self::Maps(Mode::Tunnels) => "maps_tunnels",
            Self::Maps(Mode::Arena) => "maps_arena",
            Self::Lounge(Mode::Tunnels, _) => "lounge_tunnels",
            Self::Lounge(Mode::Arena, _) => "lounge_arena",
            Self::Loading(..) => "loading",
            Self::Workshop => "workshop",
            Self::Workbench => "workbench",
            Self::Gunbench => "gunbench",
            Self::Stash => "stash",
            Self::Terminal(Tab::Traders) => "terminal_traders",
            Self::Terminal(Tab::Market) => "terminal_market",
            Self::Terminal(Tab::Character) => "terminal_character",
            Self::Buy(_) => "terminal_buy",
            Self::Sell(_) => "terminal_sell",
            Self::Market(Trade::Buy) => "market_buy",
            Self::Market(Trade::Sell) => "market_sell",
            Self::Market(Trade::Own) => "market_own",
            Self::Records => "terminal_records",
            Self::Looks(Kind::Face) => "terminal_face",
            Self::Looks(Kind::Hair) => "terminal_hair",
            Self::Looks(Kind::Shirt) => "terminal_shirt",
            Self::Looks(Kind::Pants) => "terminal_pants",
            Self::Settings => "settings",
            Self::Interface => "interface",
            Self::Sound => "sound",
            Self::Keys => "keys",
            Self::Binds(Group::Moving) => "keys_moving",
            Self::Binds(Group::Guns) => "keys_guns",
            Self::Binds(Group::Explosives) => "keys_explosives",
            Self::Binds(Group::Other) => "keys_other",
            Self::RangeLoading => "range_loading",
            Self::RangePaused => "range_paused",
            Self::RangeRounds => "range_rounds",
            Self::RangeGuns => "range_guns",
            Self::Paused => "paused",
            Self::GiveUp => "give_up",
            Self::Died => "died",
            Self::Escaped => "escaped",
            Self::Wip(_) => "wip",
            Self::Apart(_) => "apart",
        }
    }
}

impl Row {
    pub fn label(self) -> &'static str {
        match self {
            Self::Choice(label, _) => label,
            Self::Adjust(setting) | Self::Slide(setting) => setting.label(),
            Self::Bind(action) => action.label(),
            Self::Deal(_) | Self::Look(_) => "",
        }
    }

    /// Whether a click only chooses it, because money or a point goes with it, or to see it on
    /// oneself first. The pointer does not
    /// even do that, on its way to a button.
    pub fn is_chosen_first(&self) -> bool {
        matches!(
            self,
            Self::Deal(_) | Self::Look(_) | Self::Choice(_, Act::Spend(_))
        )
    }

    pub fn value(self, settings: &Settings) -> Option<String> {
        match self {
            Self::Choice(..) | Self::Deal(_) | Self::Look(_) => None,
            Self::Adjust(setting) | Self::Slide(setting) => Some(setting.value(settings)),
            Self::Bind(action) => Some(settings.keys.name(action)),
        }
    }
}
