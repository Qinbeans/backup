use super::{Act, Page, Row, Screen};
use crate::config::settings::Settings;

/// Something the player can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Borderless,
    FieldOfView,
    Sensitivity,
    Wobble,
    Swim,
    Bob,
    Aiming,
    Leaning,
}

pub fn page() -> Page {
    let mut rows: Vec<Row> = Setting::ALL.map(Row::Adjust).into();
    rows.extend([
        Row::Choice("Sound", Act::Open(Screen::Wip("Sound"))),
        Row::Choice("Keys", Act::Open(Screen::Wip("Keys"))),
        Row::Choice("Back", Act::Back),
    ]);
    Page {
        title: "Settings",
        rows,
        ..Page::default()
    }
}

impl Setting {
    pub const ALL: [Self; 8] = [
        Self::Borderless,
        Self::FieldOfView,
        Self::Sensitivity,
        Self::Wobble,
        Self::Swim,
        Self::Bob,
        Self::Aiming,
        Self::Leaning,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Borderless => "Window",
            Self::FieldOfView => "Field of view",
            Self::Sensitivity => "Mouse speed",
            Self::Wobble => "Wobble",
            Self::Swim => "Texture swim",
            Self::Bob => "Gun swing",
            Self::Aiming => "Aiming",
            Self::Leaning => "Lean tilt",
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
            Self::FieldOfView => format!("{:.0}", settings.field_of_view),
            Self::Sensitivity => format!("{:.2}", settings.sensitivity),
            Self::Wobble if settings.wobble == 0.0 => "off".into(),
            Self::Wobble => format!("{:.1}", settings.wobble),
            Self::Swim => percent(settings.swim),
            Self::Bob => percent(settings.bob),
            Self::Aiming if settings.aim_stays => "press once".into(),
            Self::Aiming => "hold".into(),
            Self::Leaning if settings.lean_tilts => "on".into(),
            Self::Leaning => "off".into(),
        }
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
            Self::FieldOfView => settings.field_of_view = step(settings.field_of_view, 5.0),
            Self::Sensitivity => settings.sensitivity = step(settings.sensitivity, 0.01),
            Self::Wobble => settings.wobble = step(settings.wobble, 0.5),
            Self::Swim => settings.swim = step(settings.swim, 0.1),
            Self::Bob => settings.bob = step(settings.bob, 0.1),
            Self::Aiming => settings.aim_stays = !settings.aim_stays,
            Self::Leaning => settings.lean_tilts = !settings.lean_tilts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_goes_both_ways_and_stops_at_its_ends() {
        for setting in Setting::ALL {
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
                    Setting::Borderless | Setting::Aiming | Setting::Leaning
                ) {
                    assert_eq!(ends[118], ends[119], "{setting:?} up: {up}");
                }
            }
        }
    }
}
