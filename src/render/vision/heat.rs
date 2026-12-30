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
/// From how much on the shader takes it for hot or for warm.
const HOT: f32 = 0.75;
const WARM: f32 = 0.35;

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

/// How warm a piece of a body is. `dead` is for how many seconds, if it is.
fn much(piece: &str, dead: Option<f32>) -> f32 {
    let left = dead.map_or(1.0, |seconds| (0.5_f32).powf(seconds / HALF));
    COLD + (of(piece) - COLD) * left
}

/// The tint of a piece of a body while there is a thermal scope: as it is without, and the shader sees
/// by how opaque it is that it is hot, warm, or as cold as everything else.
pub fn warmth(piece: &str, dead: Option<f32>, tint: Color) -> Color {
    let opaque = match much(piece, dead) {
        much if much > HOT => 254,
        much if much > WARM => 253,
        _ => 255,
    };
    Color::new(tint.r, tint.g, tint.b, opaque)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dead_cool_down_slowly() {
        let after = |seconds| much("torso", Some(seconds));
        assert_eq!(after(0.0), much("torso", None));
        assert!(after(30.0) > 0.6 && after(90.0) < after(30.0));
        assert!((after(900.0) - COLD).abs() < 0.01);
    }

    #[test]
    fn a_face_is_warmer_than_a_helmet_and_that_than_a_gun() {
        let [face, helmet, gun] = ["head", "combat_helmet", "held"].map(|piece| much(piece, None));
        assert!(face > helmet && helmet > gun);
    }
}
