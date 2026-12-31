//! Settings that last between runs, kept in the config directory.
//!
//! Author: David M. Anderson
//! Built with AI assistance (Claude, Anthropic)

use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::category::Category;

/// How the window lays out the source and its transcription.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WindowLayout {
    SideBySide,
    /// The source across the whole width, with the selected row's transcription
    /// beneath its source.
    #[default]
    SelectedLine,
    SourceOnly,
}

impl WindowLayout {
    pub const ALL: [WindowLayout; 3] = [
        WindowLayout::SideBySide,
        WindowLayout::SelectedLine,
        WindowLayout::SourceOnly,
    ];

    /// The id a config file names it by.
    pub fn as_str(self) -> &'static str {
        match self {
            WindowLayout::SideBySide => "side-by-side",
            WindowLayout::SelectedLine => "selected-line",
            WindowLayout::SourceOnly => "source",
        }
    }

    /// The name shown to the reader.
    pub fn label(self) -> &'static str {
        match self {
            WindowLayout::SideBySide => "Side by side",
            WindowLayout::SelectedLine => "Selected line",
            WindowLayout::SourceOnly => "Source",
        }
    }
}

/// What the reader has chosen: the categories left as written, not expanded, the ones
/// that start off and are expanded, and the window's layout.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub keep: Vec<Category>,
    pub expand: Vec<Category>,
    pub layout: WindowLayout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid config: {}", self.0)
    }
}

impl std::error::Error for ConfigError {}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    #[serde(default)]
    keep: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    expand: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    layout: Option<String>,
}

impl Config {
    /// `config.toml` in plene's directory under the config directory, which is
    /// `$XDG_CONFIG_HOME`, or `~/.config` when that is unset or not absolute.
    pub fn path() -> Option<PathBuf> {
        config_dir().map(|dir| dir.join("config.toml"))
    }

    /// The config in effect: the file at `path()`, or the default when there is none.
    /// Each warning and error names the file.
    pub fn load() -> Result<(Config, Vec<String>), String> {
        match Config::path().filter(|path| path.exists()) {
            Some(path) => Config::load_from(&path),
            None => Ok((Config::default(), Vec::new())),
        }
    }

    pub fn load_from(path: &Path) -> Result<(Config, Vec<String>), String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let (config, warnings) =
            Config::parse(&text).map_err(|error| format!("{}: {error}", path.display()))?;
        let warnings = warnings
            .into_iter()
            .map(|warning| format!("{}: {warning}", path.display()))
            .collect();
        Ok((config, warnings))
    }

    /// The categories to leave as written under this config.
    pub fn kept(&self) -> Vec<Category> {
        Category::kept(&self.keep, &self.expand)
    }

    /// The config that has `kept` left as written: the ones that expand by default in
    /// `keep`, and the ones that start off, which are not kept, in `expand`.
    pub fn from_kept(kept: &[Category]) -> Config {
        let named = |starting_off: bool| -> Vec<Category> {
            Category::ALL
                .iter()
                .copied()
                .filter(|category| category.opt_in() == starting_off)
                .filter(|category| kept.contains(category) != starting_off)
                .collect()
        };
        Config {
            keep: named(false),
            expand: named(true),
            ..Config::default()
        }
    }

    /// Parses a config file. A category that is not one is skipped with a warning, and
    /// one named twice counts once. `expand` takes only the categories that start off. A
    /// layout that is not one is skipped with a warning too.
    pub fn parse(text: &str) -> Result<(Config, Vec<String>), ConfigError> {
        let file: ConfigFile =
            toml::from_str(text).map_err(|error| ConfigError(error.to_string()))?;
        let mut keep = Vec::new();
        let mut expand = Vec::new();
        let mut warnings = Vec::new();
        for id in file.keep {
            match id.parse::<Category>() {
                Ok(category) if !keep.contains(&category) => keep.push(category),
                Ok(_) => {}
                Err(unknown) => warnings.push(format!("skipping {unknown}")),
            }
        }
        for id in file.expand {
            match Category::from_opt_in_str(&id) {
                Ok(category) if !expand.contains(&category) => expand.push(category),
                Ok(_) => {}
                Err(problem) => warnings.push(format!("skipping {problem}")),
            }
        }
        let mut layout = WindowLayout::default();
        if let Some(id) = file.layout {
            match WindowLayout::ALL.iter().find(|known| known.as_str() == id) {
                Some(known) => layout = *known,
                None => warnings.push(format!("skipping unknown layout `{id}`")),
            }
        }
        let config = Config {
            keep,
            expand,
            layout,
        };
        Ok((config, warnings))
    }

    /// The config as a file `parse` reads back, with the categories in their usual order
    /// and the layout when it is not the default.
    pub fn to_toml(&self) -> String {
        let listed = |list: &[Category]| -> Vec<String> {
            Category::ALL
                .iter()
                .filter(|category| list.contains(category))
                .map(|category| category.as_str().to_string())
                .collect()
        };
        let file = ConfigFile {
            keep: listed(&self.keep),
            expand: listed(&self.expand),
            layout: (self.layout != WindowLayout::default())
                .then(|| self.layout.as_str().to_string()),
        };
        toml::to_string(&file).expect("a config serializes")
    }

    /// Writes the config to `path`, making its directory if need be. The file is written
    /// beside the real one and moved into place, so a failure cannot leave half a file.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
        }
        let staging = path.with_extension("toml.tmp");
        std::fs::write(&staging, self.to_toml())
            .and_then(|()| std::fs::rename(&staging, path))
            .map_err(|error| format!("{}: {error}", path.display()))
    }
}

/// `$XDG_CONFIG_HOME/plene`, or `~/.config/plene` when `XDG_CONFIG_HOME` is unset or not
/// absolute, which the XDG spec says to ignore.
pub(crate) fn config_dir() -> Option<PathBuf> {
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".config")))?;
    Some(config_home.join("plene"))
}
