use std::collections::{HashMap, HashSet};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

pub const MARKER: &str = "keychain:";
const SERVICE: &str = "Typserif Desktop";
const MAX_WAIT: Duration = Duration::from_secs(20);
const RETRY_DELAY: Duration = Duration::from_secs(30);

type KeychainResult<T> = Result<T, ()>;

trait Keychain: Send + Sync {
    fn read(&self, name: &str) -> KeychainResult<Option<String>>;
    fn write(&self, name: &str, value: &str) -> KeychainResult<()>;
    fn delete(&self, name: &str) -> KeychainResult<()>;
}

struct SystemKeychain;

fn on_own_thread<T: Send + 'static>(name: &str, run: impl FnOnce(&keyring::v1::Entry) -> keyring::v1::Result<T> + Send + 'static) -> KeychainResult<T> {
    let (sender, receiver) = channel();
    let name = name.to_string();
    std::thread::spawn(move || {
        let result = keyring::v1::Entry::new(SERVICE, &name).and_then(|entry| run(&entry));
        let _ = sender.send(result);
    });
    receiver.recv_timeout(MAX_WAIT).map_err(|_| ())?.map_err(|_| ())
}

impl Keychain for SystemKeychain {
    fn read(&self, name: &str) -> KeychainResult<Option<String>> {
        on_own_thread(name, |entry| match entry.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::v1::Error::NoEntry) => Ok(None),
            Err(error) => Err(error),
        })
    }

    fn write(&self, name: &str, value: &str) -> KeychainResult<()> {
        let value = value.to_string();
        on_own_thread(name, move |entry| {
            entry.set_password(&value)?;
            Ok(entry.get_password()? == value)
        })?
        .then_some(())
        .ok_or(())
    }

    fn delete(&self, name: &str) -> KeychainResult<()> {
        on_own_thread(name, |entry| entry.delete_credential())
    }
}

#[derive(Default)]
struct Known {
    values: HashMap<String, String>,
    missing: HashSet<String>,
    failed_at: Option<Instant>,
}

pub struct Secrets {
    keychain: Arc<dyn Keychain>,
    known: Mutex<Known>,
}

impl Secrets {
    pub fn system() -> Self {
        Secrets { keychain: Arc::new(SystemKeychain), known: Mutex::default() }
    }

    fn known(&self) -> MutexGuard<'_, Known> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn attempt<T>(&self, known: &mut Known, run: impl FnOnce(&dyn Keychain) -> KeychainResult<T>) -> Option<T> {
        if known.failed_at.is_some_and(|failed_at| failed_at.elapsed() < RETRY_DELAY) {
            return None;
        }
        let result = run(&*self.keychain);
        known.failed_at = result.is_err().then(Instant::now);
        result.ok()
    }

    pub fn is_protected(stored: &str) -> bool {
        stored.starts_with(MARKER)
    }

    pub fn protect(&self, name: &str, value: &str) -> String {
        if Self::is_protected(value) {
            return value.to_string();
        }
        let mut known = self.known();
        let marker = format!("{MARKER}{name}");
        if known.values.get(name).is_some_and(|saved| saved == value) {
            return marker;
        }
        match self.attempt(&mut known, |keychain| keychain.write(name, value)) {
            Some(()) => {
                known.missing.remove(name);
                known.values.insert(name.to_string(), value.to_string());
                marker
            }
            None => value.to_string(),
        }
    }

    pub fn reveal(&self, stored: String) -> String {
        let Some(name) = stored.strip_prefix(MARKER) else { return stored };
        let mut known = self.known();
        if let Some(value) = known.values.get(name) {
            return value.clone();
        }
        if known.missing.contains(name) {
            return stored;
        }
        match self.attempt(&mut known, |keychain| keychain.read(name)) {
            Some(Some(value)) => {
                known.values.insert(name.to_string(), value.clone());
                value
            }
            Some(None) => {
                known.missing.insert(name.to_string());
                stored
            }
            None => stored,
        }
    }

    pub fn forget(&self, stored: &str) {
        if let Some(name) = stored.strip_prefix(MARKER) {
            self.forget_name(name);
        }
    }

    pub fn forget_name(&self, name: &str) {
        let mut known = self.known();
        known.values.remove(name);
        let _ = self.keychain.delete(name);
    }
}

#[cfg(test)]
#[derive(Default)]
struct MemoryKeychain {
    values: Mutex<std::collections::BTreeMap<String, String>>,
    is_available: bool,
}

#[cfg(test)]
impl Keychain for MemoryKeychain {
    fn read(&self, name: &str) -> KeychainResult<Option<String>> {
        self.is_available.then(|| self.values.lock().unwrap().get(name).cloned()).ok_or(())
    }

    fn write(&self, name: &str, value: &str) -> KeychainResult<()> {
        self.values.lock().unwrap().insert(name.to_string(), value.to_string());
        self.is_available.then_some(()).ok_or(())
    }

    fn delete(&self, name: &str) -> KeychainResult<()> {
        self.values.lock().unwrap().remove(name).map(|_| ()).ok_or(())
    }
}

#[cfg(test)]
impl Secrets {
    pub fn in_memory(is_available: bool) -> Self {
        Secrets { keychain: Arc::new(MemoryKeychain { is_available, ..MemoryKeychain::default() }), known: Mutex::default() }
    }

    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.known().values.keys().cloned().collect();
        names.sort();
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_that_cannot_be_read_keep_their_marker() {
        let secrets = Secrets::in_memory(false);
        let stored = format!("{MARKER}zotero");
        assert_eq!(secrets.reveal(stored.clone()), stored);
        assert_eq!(secrets.protect("zotero", &stored), stored);
    }

    #[test]
    fn old_plain_values_can_still_be_read() {
        assert_eq!(Secrets::in_memory(true).reveal("plain".to_string()), "plain");
    }
}
