//! Everything about a player as numbers, to compare them by.

use super::{Player, Treating};

impl Player {
    pub(crate) fn where_it_is(&self) -> impl Iterator<Item = u8> + use<> {
        let Self {
            position,
            velocity,
            rising,
            stands,
            walked,
            touching,
            eyes,
            lifted,
            leaning,
            goggles,
            // The rest is how they are.
            running: _,
            hands: _,
            health: _,
            injuries: _,
            grenades: _,
            treating: _,
            stats: _,
            grams: _,
        } = *self;
        let floats = [
            position.x, position.y, position.z, velocity.x, velocity.y, velocity.z, walked, rising,
            eyes, lifted,
        ];
        let floats = floats.into_iter().chain(leaning.numbers());
        let floats = floats.flat_map(|f| f.to_bits().to_le_bytes());
        floats.chain([touching, stands, goggles].map(u8::from))
    }

    pub(crate) fn how_it_is(&self) -> impl Iterator<Item = u8> + '_ {
        let treating = self.treating.iter().flat_map(Treating::numbers);
        let numbers = self.running.numbers().into_iter();
        let numbers = numbers
            .chain(self.hands.numbers())
            .chain(self.health.numbers())
            .chain(self.injuries.numbers())
            .chain(self.grenades.numbers())
            .chain(treating);
        let stats = self.stats.all().into_iter();
        stats
            .chain(self.grams.to_le_bytes())
            .chain(numbers.flat_map(u32::to_le_bytes))
    }
}
