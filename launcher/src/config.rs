//! What a launcher is built for. Like the server's address in the game, it comes from variables
//! when it is built, and nothing can change it later.

use backup::online::address;

/// Where the releases are, if nobody says otherwise.
const RELEASES: &str = "https://github.com/Qinbeans/backup/releases";

#[derive(Clone, Debug)]
pub struct Config {
    /// The page of the releases. Nothing is downloaded from anywhere else.
    pub releases: String,
    /// The public half of the key that manifests are signed with. Without it none is believed.
    pub key: String,
    /// None is to play without a server, and so without signing in.
    pub online: Option<Online>,
}

#[derive(Clone, Debug)]
pub struct Online {
    pub server: String,
    /// Where players sign in, exactly as the provider calls itself.
    pub issuer: String,
    /// What the launcher is called there.
    pub client_id: String,
}

impl Config {
    /// `BACKUP_SERVER`, `BACKUP_ISSUER`, `BACKUP_CLIENT_ID`, `BACKUP_RELEASE_KEY` and
    /// `BACKUP_RELEASES`.
    pub fn built() -> Self {
        let set = |value: Option<&'static str>| value.filter(|value| !value.is_empty());
        let online = || {
            Some(Online {
                server: address::ADDRESS?.into(),
                issuer: set(option_env!("BACKUP_ISSUER"))?.into(),
                client_id: set(option_env!("BACKUP_CLIENT_ID"))?.into(),
            })
        };
        Self {
            releases: set(option_env!("BACKUP_RELEASES"))
                .unwrap_or(RELEASES)
                .into(),
            key: set(option_env!("BACKUP_RELEASE_KEY"))
                .unwrap_or_default()
                .into(),
            online: online(),
        }
    }
}
