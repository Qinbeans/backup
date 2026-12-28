//! What a release says of itself. It is signed, because a hash from the same place as the file
//! only tells whether a download is whole.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail, ensure};
use backup::online::version::Version;
use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;

use crate::web;

/// The only kind of manifest that is known here.
const SCHEMA: u32 = 1;
/// The longest one, in bytes, and the longest game.
const MOST: u64 = 1 << 20;
const MOST_GAME: u64 = 4 << 30;

/// What a build for this computer is called.
pub const PLATFORM: &str = if cfg!(windows) {
    "windows-x86_64"
} else {
    "linux-x86_64"
};

#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    pub version: Version,
    /// The name of the release, if it has one.
    pub name: Option<String>,
    /// Its page.
    pub notes: String,
    /// What is new, a line each.
    pub changes: Vec<String>,
    /// The launcher that is on the same page, if there is one.
    pub launcher: Option<Version>,
    build: Option<Build>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Build {
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

impl Build {
    pub fn is_zip(&self) -> bool {
        self.url.ends_with(".zip")
    }
}

#[derive(Deserialize)]
struct Schema {
    schema: u32,
}

/// As it is written, see docs/LAUNCHER.md.
#[derive(Deserialize)]
struct Written {
    version: String,
    #[serde(default)]
    name: Option<String>,
    notes: String,
    #[serde(default)]
    changes: Vec<String>,
    #[serde(default)]
    launcher: Option<String>,
    builds: BTreeMap<String, Build>,
}

impl Manifest {
    /// None if there is no build for this computer.
    pub fn build(&self) -> Option<&Build> {
        self.build.as_ref()
    }

    /// One that says next to nothing.
    #[cfg(test)]
    pub fn plain(version: Version, size: u64) -> Self {
        let (url, sha256) = (String::new(), String::new());
        Self {
            version,
            name: None,
            notes: String::new(),
            changes: Vec::new(),
            launcher: None,
            build: Some(Build { url, size, sha256 }),
        }
    }
}

impl Latest {
    /// Believes nothing in a manifest before the signature is good. `releases` is where all of it
    /// has to come from.
    pub fn read(text: &str, signature: &str, key: &str, releases: &str) -> Result<Self> {
        let key = PublicKey::from_base64(key).context("This launcher was built without a key")?;
        let signature = Signature::decode(signature)?;
        key.verify(text.as_bytes(), &signature, false)
            .context("The newest release is not signed by us")?;

        let Schema { schema } = serde_json::from_str(text)?;
        if schema != SCHEMA {
            return Ok(Self::Beyond);
        }
        let mut all: Written = serde_json::from_str(text)?;
        let version = all.version.parse();
        let version = version.map_err(|_| anyhow::anyhow!("{:?} is no version", all.version))?;
        let from = |url: &str, path: &str| url.starts_with(&format!("{releases}/{path}/"));
        ensure!(from(&all.notes, "tag"), "its notes are somewhere else");
        let build = all.builds.remove(PLATFORM);
        if let Some(Build { url, size, sha256 }) = &build {
            ensure!(from(url, "download"), "it is to come from somewhere else");
            ensure!((1..=MOST_GAME).contains(size), "it has {size} bytes");
            let is_hash = sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit());
            ensure!(is_hash, "its hash is none");
        }
        // Nobody is kept from playing by one that cannot be read.
        let launcher = all.launcher.and_then(|version| version.parse().ok());
        Ok(Self::Release(Manifest {
            version,
            name: all.name,
            notes: all.notes,
            changes: all.changes,
            launcher,
            build,
        }))
    }
}

/// What there is.
#[derive(Clone, Debug, PartialEq)]
pub enum Latest {
    Release(Manifest),
    /// Only a newer launcher can read what the newest release says.
    Beyond,
    /// The newest release says nothing of itself, as those before 0.6.0, or there is none at all.
    Silent,
}

/// Look for the newest release. Needs no account, and does not count against any limit.
pub fn look(releases: &str, key: &str) -> Result<Latest> {
    let agent = web::agent(releases, 5);
    let get = |name: &str| -> Result<Option<String>> {
        let answer = agent
            .get(format!("{releases}/latest/download/{name}"))
            .call();
        let mut answer = answer.context("The releases could not be reached")?;
        match answer.status().as_u16() {
            200 => {}
            404 => return Ok(None),
            code => bail!("The releases could not be reached ({code})"),
        }
        let body = answer.body_mut().with_config().limit(MOST);
        let body = body.read_to_string();
        Ok(Some(body.context("The releases could not be reached")?))
    };
    let Some(text) = get("manifest.json")? else {
        return Ok(Latest::Silent);
    };
    let signature = get("manifest.json.minisig")?;
    let signature = signature.context("The newest release is not signed")?;
    Latest::read(&text, &signature, key, releases)
}
