use super::{Act, Page, Row, Screen};
use crate::config::constants::FRAME_LIMITS;
use crate::config::settings::Settings;
use crate::menus::pages::{LEFT, SLIDER, VALUES};
use crate::render::window;

/// Something the player can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Borderless,
    Monitor,
    FrameLimit,
    Fps,
    Compass,
    CompassPanel,
    FieldOfView,
    Sensitivity,
    Wobble,
    Swim,
    Bob,
    Shake,
    Aiming,
    Leaning,
    Master,
    Music,
    Sfx,
}

pub fn page() -> Page {
    let mut rows: Vec<Row> = Setting::SEEN.map(Row::Adjust).into();
    rows.extend([
        Row::Choice("Interface", Act::Open(Screen::Interface)),
        Row::Choice("Sound", Act::Open(Screen::Sound)),
        Row::Choice("Keys", Act::Open(Screen::Keys)),
        Row::Choice("Back", Act::Back),
    ]);
    Page {
        title: "Settings",
        rows,
        ..Page::default()
    }
}

pub fn interface_page() -> Page {
    let mut rows: Vec<Row> = Setting::SHOWN.map(Row::Adjust).into();
    rows.push(Row::Choice("Back", Act::Back));
    Page {
        title: "Interface",
        rows,
        ..Page::default()
    }
}

pub fn sound_page() -> Page {
    let mut rows: Vec<Row> = Setting::HEARD.map(Row::Slide).into();
    rows.push(Row::Choice("Back", Act::Back));
    Page {
        title: "Sound",
        rows,
        reach: VALUES - LEFT + SLIDER + 10.0,
        ..Page::default()
    }
}

impl Setting {
    /// The ones on the page of settings itself.
    pub const SEEN: [Self; 7] = [
        Self::FieldOfView,
        Self::Sensitivity,
        Self::Wobble,
        Self::Swim,
        Self::Bob,
        Self::Aiming,
        Self::Leaning,
    ];
    pub const SHOWN: [Self; 7] = [
        Self::Borderless,
        Self::Monitor,
        Self::FrameLimit,
        Self::Fps,
        Self::Compass,
        Self::CompassPanel,
        Self::Shake,
    ];
    pub const HEARD: [Self; 3] = [Self::Master, Self::Music, Self::Sfx];

    pub fn label(self) -> &'static str {
        match self {
            Self::Borderless => "Window",
            Self::Monitor => "Screen",
            Self::FrameLimit => "FPS limit",
            Self::Fps => "Show FPS",
            Self::Compass => "Compass",
            Self::CompassPanel => "Compass panel",
            Self::FieldOfView => "Field of view",
            Self::Sensitivity => "Mouse speed",
            Self::Wobble => "Wobble",
            Self::Swim => "Texture swim",
            Self::Bob => "Gun swing",
            Self::Shake => "Blast effects",
            Self::Aiming => "Aiming",
            Self::Leaning => "Lean tilt",
            Self::Master => "Master",
            Self::Music => "Music",
            Self::Sfx => "SFX",
        }
    }

    pub fn value(self, settings: &Settings) -> String {
        let percent = |share: f32| match (share * 100.0).round() {
            0.0 => "off".into(),
            percent => format!("{percent}%"),
        };
        match self {
            Self::Borderless if settings.borderless => "borderless".into(),
            Self::Borderless => "windowed".into(),
            Self::Monitor if settings.screen == 0 => "automatic".into(),
            Self::Monitor => settings.screen.to_string(),
            Self::FrameLimit if settings.frame_limit == 0 => "none".into(),
            Self::FrameLimit => settings.frame_limit.to_string(),
            Self::Fps if settings.show_fps => "on".into(),
            Self::Fps => "off".into(),
            Self::Compass if settings.show_compass => "on".into(),
            Self::Compass => "off".into(),
            Self::CompassPanel => percent(settings.compass_panel),
            Self::FieldOfView => format!("{:.0}", settings.field_of_view),
            Self::Sensitivity => format!("{:.2}", settings.sensitivity),
            Self::Wobble if settings.wobble == 0.0 => "off".into(),
            Self::Wobble => format!("{:.1}", settings.wobble),
            Self::Swim => percent(settings.swim),
            Self::Bob => percent(settings.bob),
            Self::Shake => percent(settings.shake),
            Self::Aiming if settings.aim_stays => "press once".into(),
            Self::Aiming => "hold".into(),
            Self::Leaning if settings.lean_tilts => "on".into(),
            Self::Leaning => "off".into(),
            Self::Master => percent(settings.master),
            Self::Music => percent(settings.music),
            Self::Sfx => percent(settings.sfx),
        }
    }

    /// Whether it changes nothing now, as what it is about is off.
    pub fn is_idle(self, settings: &Settings) -> bool {
        self == Self::CompassPanel && !settings.show_compass
    }

    /// One step up or down. Going too far is put right by [`Settings::sound`].
    pub fn adjust(self, settings: &mut Settings, up: bool) {
        // To the nearest whole step, so that adding tenths does not drift.
        let step = |value: f32, step: f32| {
            let steps = (value / step).round() + if up { 1.0 } else { -1.0 };
            steps * step
        };
        match self {
            Self::Borderless => settings.borderless = !settings.borderless,
            Self::Monitor => {
                // Round and round, with the automatic choice between the last and the first.
                let choices = window::screens() + 1;
                let now = settings.screen.min(choices - 1);
                settings.screen = (now + if up { 1 } else { choices - 1 }) % choices;
            }
            Self::FrameLimit => {
                // None is the highest.
                let all = FRAME_LIMITS.into_iter();
                let next = match (settings.frame_limit, up) {
                    (0, true) => None,
                    (0, false) => all.max(),
                    (now, true) => all.filter(|limit| *limit > now).min().or(Some(0)),
                    (now, false) => all.filter(|limit| *limit < now).max(),
                };
                settings.frame_limit = next.unwrap_or(settings.frame_limit);
            }
            Self::Fps => settings.show_fps = !settings.show_fps,
            Self::Compass => settings.show_compass = !settings.show_compass,
            Self::CompassPanel => settings.compass_panel = step(settings.compass_panel, 0.05),
            Self::FieldOfView => settings.field_of_view = step(settings.field_of_view, 5.0),
            Self::Sensitivity => settings.sensitivity = step(settings.sensitivity, 0.01),
            Self::Wobble => settings.wobble = step(settings.wobble, 0.5),
            Self::Swim => settings.swim = step(settings.swim, 0.1),
            Self::Bob => settings.bob = step(settings.bob, 0.1),
            Self::Shake => settings.shake = step(settings.shake, 0.1),
            Self::Aiming => settings.aim_stays = !settings.aim_stays,
            Self::Leaning => settings.lean_tilts = !settings.lean_tilts,
            Self::Master => settings.master = step(settings.master, 0.05),
            Self::Music => settings.music = step(settings.music, 0.05),
            Self::Sfx => settings.sfx = step(settings.sfx, 0.05),
        }
    }

    /// Put a slider here.
    pub fn slide(self, settings: &mut Settings, percent: u8) {
        let share = f32::from(percent) / 100.0;
        match self {
            Self::Master => settings.master = share,
            Self::Music => settings.music = share,
            Self::Sfx => settings.sfx = share,
            _ => {}
        }
    }

    /// Where its slider is, from 0 to 1, if it has one.
    pub fn share(self, settings: &Settings) -> Option<f32> {
        match self {
            Self::Master => Some(settings.master),
            Self::Music => Some(settings.music),
            Self::Sfx => Some(settings.sfx),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_of_the_compass_goes_from_nothing_to_solid() {
        let panel = Setting::CompassPanel;
        let mut settings = Settings::default();
        assert_eq!(panel.value(&settings), "65%");
        for (up, end) in [(true, "100%"), (false, "off")] {
            for _ in 0..30 {
                panel.adjust(&mut settings, up);
                settings = settings.sound();
            }
            assert_eq!(panel.value(&settings), end);
        }
        assert!(!panel.is_idle(&settings));
        settings.show_compass = false;
        assert!(panel.is_idle(&settings) && !Setting::Compass.is_idle(&settings));
    }

    #[test]
    fn every_setting_goes_both_ways_and_stops_at_its_ends() {
        let all = Setting::SEEN.into_iter().chain(Setting::SHOWN);
        for setting in all.chain(Setting::HEARD) {
            let mut settings = Settings::default();
            for up in [false, true] {
                let before = setting.value(&settings);
                let ends: Vec<String> = (0..120)
                    .map(|_| {
                        setting.adjust(&mut settings, up);
                        settings = settings.sound();
                        setting.value(&settings)
                    })
                    .collect();
                assert_ne!(ends[0], before, "{setting:?} up: {up}");
                if !matches!(
                    setting,
                    Setting::Borderless
                        | Setting::Monitor
                        | Setting::Fps
                        | Setting::Compass
                        | Setting::Aiming
                        | Setting::Leaning
                ) {
                    assert_eq!(ends[118], ends[119], "{setting:?} up: {up}");
                }
            }
        }
    }
}
