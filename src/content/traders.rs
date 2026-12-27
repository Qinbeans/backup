//! Stand-ins for the traders and their goods, until the economy is built (docs/GAME.md,
//! "The terminal"). The prices mean nothing yet.

use super::placeholders::looks;

/// A voice on the line. Nobody has quite seen them.
#[derive(Clone, Copy, Debug)]
pub struct Trader {
    pub call_sign: &'static str,
    pub deals_in: &'static str,
    pub says: [&'static str; 2],
    pub sells: &'static [Good],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Good {
    pub name: &'static str,
    /// What it is in the stash.
    pub kind: &'static str,
    pub price: u32,
}

impl Good {
    pub fn model(&self) -> Option<&'static str> {
        looks(self.kind).model
    }
}

const fn good(name: &'static str, kind: &'static str, price: u32) -> Good {
    Good { name, kind, price }
}

pub const TRADERS: [Trader; 4] = [
    Trader {
        call_sign: "NIGHT NURSE",
        deals_in: "medicine",
        says: ["Still bleeding? Good.", "It means you are alive."],
        sells: &[
            good("Bandage", "placeholder:bandage", 40),
            good("Medkit", "placeholder:medkit", 260),
        ],
    },
    Trader {
        call_sign: "FOREMAN",
        deals_in: "guns and sights",
        says: ["I built half of that place.", "Take a gun. Take two."],
        sells: &[
            good("Pistol", "placeholder:pistol", 450),
            good("SMG", "placeholder:smg", 1900),
            good("Shotgun M", "placeholder:shotgun", 1400),
            good("Shotgun S", "placeholder:shotgun_s", 1600),
            good("Red dot", "placeholder:red_dot", 380),
        ],
    },
    Trader {
        call_sign: "MAGPIE",
        deals_in: "anything found",
        says: ["Shiny, rusty, I take it all.", "Do not say where it was."],
        sells: &[
            good("Helmet", "placeholder:helmet", 520),
            good("Backpack", "placeholder:backpack", 300),
        ],
    },
    Trader {
        call_sign: "ACTUARY",
        deals_in: "insurance",
        says: ["I have seen your numbers.", "I would insure the gun."],
        sells: &[],
    },
];
