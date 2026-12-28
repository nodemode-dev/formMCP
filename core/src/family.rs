use serde::{Deserialize, Serialize};
use serde_json::Value;

const BUNDLED: &str = include_str!("../data/family.json");
pub const FAMILY_FORMAT: &str = "formmcp-family";
pub const SELF_ID: &str = "formmcp";
pub const RENAMED: &[(&str, &str)] = &[("formslide", "formdeck")];

pub fn current_id(id: &str) -> &str {
    RENAMED.iter().find(|(was, _)| *was == id).map_or(id, |(_, now)| *now)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct App {
    pub id: String,
    pub app: String,
    pub name: String,
    pub kind: String,
    pub summary: String,
    pub repository: String,
    #[serde(default)]
    pub launcher: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    pub state: String,
    pub released: bool,
    pub mcp: bool,
    #[serde(default, skip_serializing_if = "Suite::is_empty")]
    pub suite: Suite,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suite {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub providers: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assistant: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menus: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formslot: Option<Value>,
}

impl Suite {
    pub fn is_empty(&self) -> bool {
        *self == Suite::default()
    }

    pub fn on_android(&self) -> Option<bool> {
        self.android.as_ref().and_then(|a| a.get("available")).and_then(Value::as_bool)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub repository: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Family {
    pub format: String,
    pub format_version: u32,
    pub source: Source,
    pub apps: Vec<App>,
    #[serde(skip)]
    pub note: Option<String>,
}

impl Family {
    pub fn bundled() -> Result<Family, String> {
        let family: Family = serde_json::from_str(BUNDLED).map_err(|e| format!("the bundled family list is not valid ({e}); regenerate it with setup/family.py"))?;
        if family.format != FAMILY_FORMAT {
            return Err(format!("the bundled family list has format {:?}, not {FAMILY_FORMAT:?}", family.format));
        }
        Ok(family)
    }

    pub fn get(&self, name: &str) -> Option<&App> {
        let name = name.trim().to_lowercase();
        let wanted = current_id(&name);
        self.apps.iter().find(|a| a.id == wanted || a.app.to_lowercase() == wanted || a.name.to_lowercase() == wanted)
    }

    pub fn with_mcp(&self) -> impl Iterator<Item = &App> {
        self.apps.iter().filter(|a| a.mcp)
    }

    pub fn describe_source(&self) -> String {
        if let Some(note) = &self.note {
            return note.clone();
        }
        format!("bundled list from {}", self.source.repository)
    }
}
