//! How warm bodies are to a thermal scope.

use beam::Color;

/// Half of the warmth of the dead is gone after so many seconds.
const HALF: f32 = 90.0;
/// What is as warm as what is around it.
const COLD: f32 = 0.17;
/// Skin, clothes, what is worn over those, and a gun.
const SKIN: f32 = 1.0;
const CLOTHES: f32 = 0.82;
const GEAR: f32 = 0.52;
const METAL: f32 = 0.30;
/// It shines by itself, which the shader sees by this.
const SHINES: u8 = 250;

/// What of the names of pieces says that they are worn over the clothes.
const WORN: [&str; 14] = [
    "helmet", "hat", "vest", "carrier", "jacket", "suit", "pack", "coat", "box", "hoot", "tank",
    "mask", "shield", "belt",
];

fn of(piece: &str) -> f32 {
    let bare = ["head", "hand", "gloves"];
    if piece == "held" || piece.contains("wrench") || piece.contains("barrel") || piece == "gun" {
        METAL
    } else if WORN.iter().any(|worn| piece.contains(worn)) {
        GEAR
    } else if bare.iter().any(|name| piece.starts_with(name)) {
        SKIN
    } else {
        CLOTHES
    }
}

/// The tint of a piece of a body for a thermal scope. `dead` is for how many seconds, if it is.
pub fn warmth(piece: &str, dead: Option<f32>) -> Color {
    let left = dead.map_or(1.0, |seconds| (0.5_f32).powf(seconds / HALF));
    let much = ((COLD + (of(piece) - COLD) * left) * 255.0) as u8;
    Color::new(much, much, much, SHINES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dead_cool_down_slowly() {
        let after = |seconds| warmth("torso", Some(seconds)).r;
        assert_eq!(after(0.0), warmth("torso", None).r);
        assert!(after(30.0) > 150 && after(90.0) < after(30.0));
        assert!(after(900.0).abs_diff((COLD * 255.0) as u8) <= 1);
    }

    #[test]
    fn a_face_is_warmer_than_a_helmet_and_that_than_a_gun() {
        let [face, helmet, gun] =
            ["head", "combat_helmet", "held"].map(|piece| warmth(piece, None).r);
        assert!(face > helmet && helmet > gun);
    }
}
