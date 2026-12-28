use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::Engine;
use keyring::{Entry, Error};

use crate::settings;

const FILE: &str = "secrets-private.json";
const INDEX: &str = "keys.json";
const TURN: &str = "keys.lock";
const KEY_FILE: &str = ".store-key";
const MARK: &str = "fms1:";
const ABOUT: &[u8] = b"formmcp-secret";
const NONCE: usize = 12;
const KEY: usize = 32;

static FILE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Keychain,
    File,
}

impl Kept {
    pub fn words(self) -> &'static str {
        match self {
            Kept::Keychain => "the system keychain",
            Kept::File => "an encrypted file only you can read",
        }
    }
}

fn engine() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

fn said(what: &str, e: impl std::fmt::Display) -> String {
    format!("the encrypted secrets file could not be {what} ({e})")
}

fn slot(service: &str, account: &str) -> String {
    format!("{service}/{account}")
}

fn write_private(path: &Path, body: &[u8], fresh: bool) -> std::io::Result<()> {
    let mut open = fs::OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.mode(0o600);
    }
    if fresh {
        return open.open(path).and_then(|mut f| f.write_all(body).and_then(|()| f.sync_all()));
    }
    let part = path.with_extension(format!("part-{}", std::process::id()));
    let _ = fs::remove_file(&part);
    let done = open.open(&part).and_then(|mut f| f.write_all(body).and_then(|()| f.sync_all())).and_then(|()| fs::rename(&part, path));
    if done.is_err() {
        let _ = fs::remove_file(&part);
    }
    done
}

fn key(folder: &Path, make: bool) -> Result<Option<Vec<u8>>, String> {
    let path = folder.join(KEY_FILE);
    if let Some(found) = fs::read(&path).ok().filter(|k| k.len() == KEY) {
        return Ok(Some(found));
    }
    if !make {
        return Ok(None);
    }
    let mut made = vec![0u8; KEY];
    getrandom::getrandom(&mut made).map_err(|e| said("sealed", e))?;
    fs::create_dir_all(folder).map_err(|e| said("written", e))?;
    match write_private(&path, &made, true) {
        Ok(()) => Ok(Some(made)),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => key(folder, false)?.map(Some).ok_or_else(|| said("opened", format!("{} is not a 32-byte key", path.display()))),
        Err(e) => Err(said("written", e)),
    }
}

fn cipher(key: &[u8]) -> Result<Aes256Gcm, String> {
    Aes256Gcm::new_from_slice(key).map_err(|e| said("opened", e))
}

fn all(folder: &Path) -> Result<BTreeMap<String, String>, String> {
    match fs::read(folder.join(FILE)) {
        Ok(body) => Ok(serde_json::from_slice(&body).unwrap_or_default()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(e) => Err(said("opened", e)),
    }
}

// One change at a time over every formMCP process, or two of them drop each other's keys.
pub(crate) fn turn() -> (Option<fs::File>, MutexGuard<'static, ()>) {
    let here = FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _ = fs::create_dir_all(folder());
    let everywhere = fs::File::create(folder().join(TURN)).ok().filter(|f| f.lock().is_ok());
    (everywhere, here)
}

fn save(folder: &Path, map: &BTreeMap<String, String>) -> Result<(), String> {
    let path = folder.join(FILE);
    if map.is_empty() {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(said("written", e)),
            _ => Ok(()),
        };
    }
    fs::create_dir_all(folder).map_err(|e| said("written", e))?;
    let body = serde_json::to_vec_pretty(map).map_err(|e| said("written", e))?;
    write_private(&path, &body, false).map_err(|e| said("written", e))
}

fn folder() -> PathBuf {
    settings::dir()
}

fn file_get(name: &str) -> Option<String> {
    let folder = folder();
    let raw = engine().decode(all(&folder).ok()?.get(name)?.strip_prefix(MARK)?).ok().filter(|r| r.len() > NONCE)?;
    let key = key(&folder, false).ok()??;
    let plain = cipher(&key).ok()?.decrypt(Nonce::from_slice(&raw[..NONCE]), Payload { msg: &raw[NONCE..], aad: ABOUT }).ok()?;
    String::from_utf8(plain).ok()
}

fn file_set(name: &str, value: &str) -> Result<(), String> {
    let folder = folder();
    let key = key(&folder, true)?.ok_or_else(|| said("sealed", "it has no key"))?;
    let mut nonce = [0u8; NONCE];
    getrandom::getrandom(&mut nonce).map_err(|e| said("sealed", e))?;
    let body = cipher(&key)?.encrypt(Nonce::from_slice(&nonce), Payload { msg: value.as_bytes(), aad: ABOUT }).map_err(|e| said("sealed", e))?;
    let mut map = all(&folder)?;
    map.insert(name.to_string(), format!("{MARK}{}", engine().encode([nonce.as_slice(), &body].concat())));
    save(&folder, &map)
}

fn file_drop(name: &str) -> Result<bool, String> {
    let folder = folder();
    let mut map = all(&folder)?;
    let had = map.remove(name).is_some();
    if had {
        save(&folder, &map)?;
    }
    Ok(had)
}

fn index() -> BTreeMap<String, bool> {
    fs::read(folder().join(INDEX)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn note(name: &str, there: bool) {
    let mut map = index();
    if map.get(name) == Some(&there) {
        return;
    }
    map.insert(name.to_string(), there);
    if let Ok(body) = serde_json::to_vec_pretty(&map) {
        let _ = fs::create_dir_all(folder()).and_then(|()| write_private(&folder().join(INDEX), &body, false));
    }
}

pub fn known(service: &str, account: &str) -> Result<bool, Error> {
    if let Some(there) = index().get(&slot(service, account)) {
        return Ok(*there);
    }
    get(service, account).map(|found| found.is_some())
}

pub fn set(service: &str, account: &str, value: &str) -> Result<Kept, String> {
    let _turn = turn();
    keep(service, account, value)
}

fn keep(service: &str, account: &str, value: &str) -> Result<Kept, String> {
    let name = slot(service, account);
    let back = Entry::new(service, account).and_then(|e| e.set_password(value).and_then(|()| e.get_password()));
    let kept = if back.is_ok_and(|back| back == value) {
        file_drop(&name)?;
        Kept::Keychain
    } else {
        file_set(&name, value)?;
        Kept::File
    };
    note(&name, true);
    Ok(kept)
}

pub fn get(service: &str, account: &str) -> Result<Option<String>, Error> {
    let name = slot(service, account);
    // The file before the keychain, and once more in turn: another formMCP may be moving or replacing this key now.
    let turn = file_get(&name).map(|_| turn());
    let filed = turn.as_ref().and_then(|_| file_get(&name));
    let held = Entry::new(service, account).and_then(|e| e.get_password());
    // A value in the file is newer than the keychain's: keep() drops the file copy whenever the keychain takes one.
    let found = match (filed, held) {
        // An empty value: removed while the keychain refused, so an older one may still be in there.
        (Some(value), held) if value.is_empty() => {
            let gone = match held {
                Ok(_) => Entry::new(service, account).and_then(|e| e.delete_credential()).is_ok(),
                Err(e) => matches!(e, Error::NoEntry),
            };
            if gone {
                let _ = file_drop(&name);
            }
            None
        }
        (Some(value), Ok(_) | Err(Error::NoEntry)) => {
            let _ = keep(service, account, &value);
            Some(value)
        }
        (Some(value), Err(_)) => Some(value),
        (None, Ok(value)) => Some(value),
        (None, Err(Error::NoEntry)) => None,
        (None, Err(refused)) => return Err(refused),
    };
    note(&name, found.is_some());
    Ok(found)
}

pub fn delete(service: &str, account: &str) -> Result<(), Error> {
    let _turn = turn();
    let name = slot(service, account);
    let said = |e: String| Error::PlatformFailure(e.into());
    match Entry::new(service, account).and_then(|e| e.delete_credential()) {
        Ok(()) | Err(Error::NoEntry) => {
            file_drop(&name).map_err(said)?;
        }
        Err(refused) if !all(&folder()).is_ok_and(|kept| kept.contains_key(&name)) => return Err(refused),
        Err(_) => file_set(&name, "").map_err(said)?,
    }
    note(&name, false);
    Ok(())
}
