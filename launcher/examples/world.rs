//! Releases and a provider on this computer, to try a launcher by hand. See docs/LAUNCHER.md.
//!
//!     cargo run --example world
//!
//! It prints what to build the launcher with, and then does what lines on its input say:
//! `release VERSION ARCHIVE.tar.zst` puts out another one, `launcher VERSION` is what comes with the
//! next, `silent` is as if the newest said nothing of
//! itself, and `send whole`, `send half` or
//! `send slowly` is how it is downloaded.

#[path = "../tests/world/mod.rs"]
mod world;

use std::io::stdin;

use world::provider;
use world::releases::Releases;
use world::web::Reply;

fn main() {
    let releases = Releases::start(4791);
    let issuer = provider::start(4792, "Ann");
    println!("BACKUP_RELEASES={}", releases.address);
    println!("BACKUP_RELEASE_KEY={}", releases.key);
    println!("BACKUP_ISSUER={issuer}");
    println!("BACKUP_CLIENT_ID={}", provider::CLIENT);
    for line in stdin().lines().map_while(Result::ok) {
        let how: fn(Vec<u8>) -> Reply = match line.split(' ').collect::<Vec<_>>()[..] {
            ["release", version, archive] => {
                match std::fs::read(archive) {
                    Ok(archive) => releases.release(version, archive),
                    Err(error) => println!("{archive}: {error}"),
                }
                continue;
            }
            ["launcher", version] => {
                *releases.launcher.lock().unwrap() = Some(version.into());
                continue;
            }
            ["silent"] => {
                releases.forget("latest/download/manifest.json");
                continue;
            }
            ["send", "whole"] => Reply::ok,
            ["send", "half"] => |file| Reply {
                cut: Some(file.len() / 2),
                ..Reply::ok(file)
            },
            ["send", "slowly"] => |file| Reply {
                pause: Some(file.len() * 2 / 3),
                ..Reply::ok(file)
            },
            _ => {
                println!(
                    "release VERSION ARCHIVE, launcher VERSION, silent, or send whole, half or slowly"
                );
                continue;
            }
        };
        *releases.how.lock().unwrap() = how;
    }
}
