//! Signing in with any provider of OpenID Connect: in the player's own browser, so that nothing
//! of ours ever sees a password.

mod answer;
mod keep;
mod provider;

pub use answer::PORTS;
pub use keep::{Keep, Kept};
pub use provider::{Proof, Provider};
