//! The keys' home on the Mac: the login Keychain, one item for the live talks
//! key (live talks lane 1) and one for the portraits' key
//! (`afm_game::studio`, which keeps it out of the game too). The game keeps the key in memory only; the app saves a copy here
//! when it is pasted into settings, hands it to the game once at start, and
//! removes it when it is cleared. The key never goes in the game folder, a
//! save, a world file, a log or a screen.
//!
//! The Keychain code is compiled on a Mac only. On other systems every call
//! is a no-op that says so, and the key lives for the session.

/// Where the keys are kept: the Keychain items' service, and an account each.
#[cfg(target_os = "macos")]
const SERVICE: &str = "AFM";
pub const TALKS: &str = "Anthropic API key (live talks)";
pub const PORTRAITS: &str = "OpenAI API key (portraits)";

#[cfg(target_os = "macos")]
mod imp {
    use keyring::{Entry, Error};

    fn entry(account: &str) -> Result<Entry, String> {
        Entry::new(super::SERVICE, account).map_err(|e| e.to_string())
    }

    /// The saved key, or none if nothing is saved.
    pub fn get(account: &str) -> Result<Option<String>, String> {
        match entry(account)?.get_password() {
            Ok(k) => Ok(Some(k)),
            Err(Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn set(account: &str, key: &str) -> Result<(), String> {
        entry(account)?.set_password(key).map_err(|e| e.to_string())
    }

    /// Removes the saved key. Nothing saved is fine.
    pub fn clear(account: &str) -> Result<(), String> {
        match entry(account)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn get(_account: &str) -> Result<Option<String>, String> {
        Ok(None)
    }

    pub fn set(_account: &str, _key: &str) -> Result<(), String> {
        Err("This system has no Keychain. The key is kept until you quit AFM.".into())
    }

    pub fn clear(_account: &str) -> Result<(), String> {
        Ok(())
    }
}

pub use imp::{clear, get, set};
