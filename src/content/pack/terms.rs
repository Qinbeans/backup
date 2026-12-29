use serde::Deserialize;

/// What a part asks of the others on its gun. It is the same in the file of a part, where it counts
/// on every gun, and in that of a gun, where it counts on that one only.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Terms {
    /// Of each of these lists at least one has to be on the gun first: full ids, or tags of parts.
    pub needs: Vec<Vec<String>>,
    /// None of these can be on the gun together with it.
    pub not_with: Vec<String>,
}

impl Terms {
    /// Whether an entry of a list is this part.
    pub fn means(entry: &str, id: &str, tags: &[String]) -> bool {
        match entry.contains(':') {
            true => entry == id,
            false => tags.iter().any(|tag| tag == entry),
        }
    }
}
