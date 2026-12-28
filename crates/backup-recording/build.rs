//! Works out a number for the rules as they are: two raids only go the same way if it is the
//! same. It comes from their source, so that nobody has to remember to raise it.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn files(folder: &Path, all: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, all)?;
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            all.push(path);
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let rules = Path::new("../backup-sim/src");
    println!("cargo::rerun-if-changed={}", rules.display());
    let mut all = Vec::new();
    files(rules, &mut all)?;
    all.sort();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for path in all {
        // Some systems end lines in their own way.
        let text = fs::read(&path)?;
        for byte in text.into_iter().filter(|byte| *byte != b'\r') {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("there is no OUT_DIR"))?;
    fs::write(Path::new(&out).join("rules"), hash.to_le_bytes())
}
