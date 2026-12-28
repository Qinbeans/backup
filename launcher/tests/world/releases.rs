//! Releases as they are on GitHub, with a key of their own.

use std::collections::BTreeMap;
use std::io::{Cursor, Write};
use std::sync::{Arc, Mutex};

use backup_launcher::release::PLATFORM;
use minisign::{KeyAlgorithm, KeyPair};
use ruzstd::encoding::{CompressionLevel, compress_to_vec};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::PROGRAM;
use super::web::{Reply, serve};

/// Makes what is sent of a file.
type How = fn(Vec<u8>) -> Reply;
type Files = Arc<Mutex<BTreeMap<String, Vec<u8>>>>;

pub struct Releases {
    pub address: String,
    pub key: String,
    pair: KeyPair,
    files: Files,
    /// How the archive is sent.
    pub how: Arc<Mutex<How>>,
    /// The version of the launcher that comes with the next release.
    pub launcher: Mutex<Option<String>>,
}

/// An archive with these files, as releases have one.
pub fn tar(version: &str, files: &[(&str, impl AsRef<[u8]>)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for (name, text) in files {
        let text = text.as_ref();
        let mut head = tar::Header::new_gnu();
        head.set_size(text.len() as u64);
        head.set_mode(if *name == PROGRAM { 0o755 } else { 0o644 });
        let path = format!("backup-{version}-linux-x86_64/{name}");
        tar.append_data(&mut head, path, text).unwrap();
    }
    pressed(&tar.into_inner().unwrap())
}

pub fn pressed(tar: &[u8]) -> Vec<u8> {
    compress_to_vec(tar, CompressionLevel::Fastest)
}

pub fn zip(version: &str, files: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in files {
        // What packs it on Windows writes these.
        let path = format!(r"backup-{version}-windows-x86_64\{name}").replace('/', r"\");
        let options = zip::write::SimpleFileOptions::default().unix_permissions(0o755);
        zip.start_file(path, options).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

impl Releases {
    /// There is one, but it says nothing of itself.
    pub fn start(port: u16) -> Self {
        let files = Files::default();
        let how: Arc<Mutex<How>> = Arc::new(Mutex::new(Reply::ok));
        let (all, sent) = (Arc::clone(&files), Arc::clone(&how));
        let address = serve(port, move |asked| {
            let Some(path) = asked.what.strip_prefix("GET /releases/") else {
                return Reply::code(404);
            };
            let file = all.lock().unwrap().get(path).cloned();
            match file {
                None => Reply::code(404),
                Some(file) if path.starts_with("latest/") => Reply::ok(file),
                Some(file) => (sent.lock().unwrap())(file),
            }
        });
        let pair = KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519).unwrap();
        Self {
            address: format!("{address}/releases"),
            key: pair.pk.to_base64(),
            pair,
            files,
            how,
            launcher: Mutex::default(),
        }
    }

    pub fn put(&self, path: &str, file: Vec<u8>) {
        self.files.lock().unwrap().insert(path.into(), file);
    }

    pub fn forget(&self, path: &str) {
        self.files.lock().unwrap().remove(path);
    }

    /// What the manifest says of this archive.
    pub fn manifest(&self, version: &str, archive: &[u8], end: &str) -> Value {
        let hash = Sha256::digest(archive);
        let hash: String = hash.iter().map(|byte| format!("{byte:02x}")).collect();
        let name = format!("v{version}/backup-{version}-{PLATFORM}.{end}");
        json!({
            "schema": 1,
            "version": version,
            "name": "A Name",
            "released": "2027-01-31",
            "notes": format!("{}/tag/v{version}", self.address),
            "changes": [
                "Friends and parties: up to four go into The Tunnels together.",
                "Deer graze on the Moor and in the Forest.",
            ],
            "launcher": *self.launcher.lock().unwrap(),
            "builds": { PLATFORM: {
                "url": format!("{}/download/{name}", self.address),
                "size": archive.len(),
                "sha256": hash,
            } },
        })
    }

    pub fn sign(&self, text: &str) -> String {
        let text = Cursor::new(text.as_bytes());
        let (public, secret) = (Some(&self.pair.pk), &self.pair.sk);
        let signed = minisign::sign(public, secret, text, None, None).unwrap();
        signed.into_string()
    }

    pub fn publish(&self, manifest: &Value) {
        let text = manifest.to_string();
        self.put(
            "latest/download/manifest.json.minisig",
            self.sign(&text).into(),
        );
        self.put("latest/download/manifest.json", text.into());
    }

    /// A whole release.
    pub fn release(&self, version: &str, archive: Vec<u8>) {
        let manifest = self.manifest(version, &archive, "tar.zst");
        self.publish(&manifest);
        let url = manifest["builds"][PLATFORM]["url"].as_str().unwrap();
        let path = url.strip_prefix(&self.address).unwrap();
        self.put(&path[1..], archive);
    }
}
