use crate::error::Result;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Where captures taken with Selects are saved. `None` follows the macOS screenshot location.
    pub save_dir: Option<String>,
    pub auto_copy: bool,
    /// Put the file on the clipboard next to the image, so it can be pasted into Finder too.
    pub copy_file_too: bool,
    pub capture_sound: bool,
    pub appearance: Appearance,
    /// Stay out of the Dock while no window is open.
    pub menu_bar_only: bool,
    pub thumb_size: u32,
    pub show_names: bool,
    pub read_text: bool,
    pub onboarded: bool,
    pub shortcuts: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    System,
    Light,
    Dark,
}

/// The numbers continue where Apple’s ⇧⌘3, 4 and 5 leave off.
pub fn default_shortcuts() -> BTreeMap<String, String> {
    [
        ("captureScreen", "Alt+Cmd+3"),
        ("captureArea", "Alt+Cmd+4"),
        ("captureWindow", "Alt+Cmd+5"),
        ("repeatArea", "Alt+Cmd+6"),
        ("copyText", "Alt+Cmd+7"),
        ("toggleStack", "Alt+Cmd+9"),
        ("pasteNext", "Alt+Cmd+0"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            save_dir: None,
            auto_copy: true,
            copy_file_too: false,
            capture_sound: true,
            appearance: Appearance::System,
            menu_bar_only: false,
            thumb_size: 200,
            show_names: true,
            read_text: true,
            onboarded: false,
            shortcuts: default_shortcuts(),
        }
    }
}

impl Settings {
    pub fn load(db: &Connection) -> Result<Self> {
        let raw: Option<String> = db
            .query_row("SELECT value FROM meta WHERE key='settings'", [], |r| r.get(0))
            .optional()?;
        let mut s: Settings =
            raw.and_then(|r| serde_json::from_str(&r).ok()).unwrap_or_default();
        for (k, v) in default_shortcuts() {
            s.shortcuts.entry(k).or_insert(v);
        }
        s.thumb_size = s.thumb_size.clamp(120, 360);
        Ok(s)
    }

    pub fn save(&self, db: &Connection) -> Result<()> {
        db.execute(
            "INSERT INTO meta(key,value) VALUES('settings',?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [serde_json::to_string(self)?],
        )?;
        Ok(())
    }
}
