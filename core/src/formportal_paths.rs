use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Deserialize, Default)]
struct Preferences {
    #[serde(default)]
    apps_folder: Option<String>,
    #[serde(default)]
    app_folders: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Installed {
    #[serde(default)]
    installs: Vec<Install>,
}

#[derive(Deserialize)]
struct Install {
    product: String,
    channel: String,
    current: Current,
}

#[derive(Deserialize)]
struct Current {
    path: PathBuf,
}

pub fn portal_root() -> PathBuf {
    let env = std::env::var("FORMPORTAL_ROOT").unwrap_or_default();
    if !env.trim().is_empty() {
        return PathBuf::from(env.trim());
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default();
    if cfg!(target_os = "macos") {
        let support = home.join("Library").join("Application Support");
        let (new, old) = (support.join("studio.formai.portal"), support.join("dev.formai.portal"));
        return if old.is_dir() && !new.exists() { old } else { new };
    }
    if cfg!(windows) {
        let base = std::env::var_os("LOCALAPPDATA").filter(|b| !b.is_empty());
        return base.map(PathBuf::from).unwrap_or_else(|| home.join("AppData").join("Local")).join("FormPortal");
    }
    let base = std::env::var_os("XDG_DATA_HOME").filter(|b| !b.is_empty());
    base.map(PathBuf::from).unwrap_or_else(|| home.join(".local").join("share")).join("formportal")
}

fn preferences(root: &Path) -> Preferences {
    std::fs::read_to_string(root.join("preferences.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn set(value: Option<&String>) -> Option<PathBuf> {
    value.filter(|f| !f.trim().is_empty()).map(PathBuf::from)
}

pub fn apps_folder_in(root: &Path, product: &str) -> PathBuf {
    let prefs = preferences(root);
    set(prefs.app_folders.get(product)).or_else(|| set(prefs.apps_folder.as_ref())).unwrap_or_else(|| root.join("apps"))
}

pub fn apps_folder(product: &str) -> PathBuf {
    apps_folder_in(&portal_root(), product)
}

pub fn recorded_path_in(root: &Path, product: &str, channel: &str) -> Option<PathBuf> {
    let text = std::fs::read_to_string(root.join("installed.json")).ok()?;
    let state: Installed = serde_json::from_str(&text).ok()?;
    state.installs.into_iter().find(|i| i.product == product && i.channel == channel).map(|i| i.current.path)
}

pub fn install_path_in(root: &Path, product: &str, channel: &str) -> PathBuf {
    recorded_path_in(root, product, channel).unwrap_or_else(|| apps_folder_in(root, product).join(product).join(channel))
}

pub fn install_path(product: &str, channel: &str) -> PathBuf {
    install_path_in(&portal_root(), product, channel)
}

pub fn product_folder_in(root: &Path, product: &str) -> PathBuf {
    apps_folder_in(root, product).join(product)
}
