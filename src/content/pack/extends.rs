//! Files that only say what is different from another one.

use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value};

use super::file;
use crate::config::paths;

/// No file builds on more others than this, so that a circle of them is noticed.
const DEEPEST: usize = 8;

/// Where one is: `<kind>s/<name>/<kind>.json`. An npc is `npcs/<name>.json`, and what several of them
/// build on is in the folder of their model, `npcs/<name>/<name>.json`.
fn place(kind: &str, name: &str, is_base: bool) -> String {
    match (kind, is_base) {
        ("npc", false) => format!("npcs/{name}.json"),
        ("npc", true) => format!("npcs/{name}/{name}.json"),
        _ => format!("{kind}s/{name}/{kind}.json"),
    }
}

/// Read one together with everything it builds on.
pub fn read(kind: &str, name: &str) -> Result<Map<String, Value>> {
    let mut read = load(kind, name)?;
    ensure!(
        read.remove("abstract").is_none(),
        "{name} is abstract: it is only there to be built on"
    );
    Ok(read)
}

fn load(kind: &str, name: &str) -> Result<Map<String, Value>> {
    let core = paths::core_pack()?;
    let one = |name: &str, is_base| file::json(&core.join(place(kind, name, is_base)));
    together(one(name, false)?, &|name| one(name, true))
        .with_context(|| format!("{name} cannot be read"))
}

/// `one` reads a single file by its name.
fn together(
    mut own: Map<String, Value>,
    one: &dyn Fn(&str) -> Result<Map<String, Value>>,
) -> Result<Map<String, Value>> {
    for _ in 0..DEEPEST {
        let Some(base) = own.remove("extends") else {
            return Ok(own);
        };
        let base = base.as_str().context("extends has to be an id")?;
        let mut read = one(super::name(base)?)?;
        let is_abstract = read.remove("abstract") == Some(Value::Bool(true));
        ensure!(
            is_abstract,
            "{base} is not abstract, so nothing can extend it"
        );
        read.remove("_");
        cover(&mut read, own);
        own = read;
    }
    anyhow::bail!("it builds on too many others, or on itself")
}

/// Put `own` over what is below, field by field. Lists are replaced as a whole.
fn cover(below: &mut Map<String, Value>, own: Map<String, Value>) {
    for (name, value) in own {
        match (below.get_mut(&name), value) {
            (Some(Value::Object(below)), Value::Object(own)) => cover(below, own),
            (_, value) => drop(below.insert(name, value)),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn object(value: Value) -> Map<String, Value> {
        serde_json::from_value(value).unwrap()
    }

    fn files(name: &str) -> Result<Map<String, Value>> {
        Ok(object(match name {
            "base" => json!({"abstract": true, "_": "why", "a": {"x": 1, "y": [1, 2]}, "b": 1}),
            "middle" => json!({"abstract": true, "extends": "core:base", "b": 2}),
            "loop" => json!({"abstract": true, "extends": "core:loop"}),
            _ => json!({"b": 3}),
        }))
    }

    #[test]
    fn only_differences_have_to_be_said() {
        let own = object(json!({"extends": "core:middle", "a": {"y": [3]}, "c": 4}));
        let read = together(own, &files).unwrap();
        let expected = json!({"a": {"x": 1, "y": [3]}, "b": 2, "c": 4});
        assert_eq!(Value::Object(read), expected);
    }

    #[test]
    fn mistakes_are_named() {
        for (base, named) in [
            ("core:gun", "not abstract"),
            ("core:loop", "on itself"),
            ("other:gun", "core pack"),
        ] {
            let error = together(object(json!({"extends": base})), &files).unwrap_err();
            assert!(error.to_string().contains(named), "{error}");
        }
        assert!(read("weapon", "shotgun_base").is_err(), "it is no gun");
        assert!(read("npc", "elite_raider").is_err(), "it is nobody");
    }
}
