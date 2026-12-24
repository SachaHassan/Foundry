//! Fichiers sur disque : dossier de données, sauvegarde et réglages.

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

const SURVIVAL_SAVE: &str = "save.txt";
const CREATIVE_SAVE: &str = "save_creative.txt";

/// Un emplacement de sauvegarde par mode de jeu.
pub fn save_file(creative: bool) -> &'static str {
    if creative {
        CREATIVE_SAVE
    } else {
        SURVIVAL_SAVE
    }
}
const SETTINGS_FILE: &str = "settings.txt";

/// Dossier de données propre à l'OS (AppData, Application Support, ~/.local/share).
pub fn data_dir() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    base.unwrap_or_else(|| PathBuf::from(".")).join("Foundry")
}

/// Écriture atomique : fichier temporaire puis renommage.
pub fn write(name: &str, text: &str) -> io::Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!("{name}.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(&tmp, dir.join(name))
}

pub fn read(name: &str) -> Option<String> {
    fs::read_to_string(data_dir().join(name)).ok()
}

/// Temps de jeu inscrit dans l'en-tête d'une sauvegarde (pour l'afficher sur l'écran titre).
pub fn peek_playtime(text: &str) -> Option<f32> {
    let meta = text.lines().nth(1)?;
    let mut parts = meta.split_whitespace();
    if parts.next()? != "M" {
        return None;
    }
    parts.next()?; // graine
    parts.next()?.parse::<f32>().ok()
}

#[derive(Clone, PartialEq)]
pub struct Settings {
    pub music: f32,
    pub sfx: f32,
    pub fullscreen: bool,
    pub show_help: bool,
    pub autosave_minutes: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { music: 0.5, sfx: 0.7, fullscreen: false, show_help: true, autosave_minutes: 3 }
    }
}

impl Settings {
    pub fn load() -> Self {
        let mut settings = Settings::default();
        let Some(text) = read(SETTINGS_FILE) else {
            return settings;
        };
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let (Some(key), Some(value)) = (parts.next(), parts.next()) else {
                continue;
            };
            match key {
                "music" => settings.music = value.parse::<f32>().unwrap_or(settings.music).clamp(0.0, 1.0),
                "sfx" => settings.sfx = value.parse::<f32>().unwrap_or(settings.sfx).clamp(0.0, 1.0),
                "fullscreen" => settings.fullscreen = value == "1",
                "show_help" => settings.show_help = value == "1",
                "autosave" => settings.autosave_minutes = value.parse::<u32>().unwrap_or(settings.autosave_minutes),
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self) {
        let text = format!(
            "music {}\nsfx {}\nfullscreen {}\nshow_help {}\nautosave {}\n",
            self.music, self.sfx, self.fullscreen as u8, self.show_help as u8, self.autosave_minutes
        );
        let _ = write(SETTINGS_FILE, &text);
    }
}
