//! What the places on guns, helmets and carriers are called on the screen: the same everywhere.

/// In the middle of a line.
pub fn called(place: &str) -> String {
    match place {
        "left" => "left rail".into(),
        "right" => "right rail".into(),
        "under" => "lower rail".into(),
        "left_2" => "second left rail".into(),
        "right_2" => "second right rail".into(),
        "under_2" => "second lower rail".into(),
        "top_2" => "top rail".into(),
        "left_mount" => "left holes".into(),
        "right_mount" => "right holes".into(),
        "under_mount" => "lower holes".into(),
        // It holds a rail for sights, or is one. On some guns that is at the side.
        "rail" => "sight rail".into(),
        "canted" => "canted sight".into(),
        "front" => "front plate".into(),
        "back" => "back plate".into(),
        "arms" => "sleeves".into(),
        "legs" => "skirt".into(),
        _ => place.replace('_', " "),
    }
}

/// At its beginning.
pub fn title(place: &str) -> String {
    let mut name = called(place);
    if let Some(first) = name.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    name
}
