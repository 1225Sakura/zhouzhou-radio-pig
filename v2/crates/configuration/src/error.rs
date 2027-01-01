use std::fmt;
use std::io;
use std::path::PathBuf;

use thiserror::Error;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataFileKind {
    Settings,
    DefaultSettings,
    Library,
    LibraryLog,
    SessionLog,
    DismissedMarker,
}

impl fmt::Display for DataFileKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Settings => "settings file",
            Self::DefaultSettings => "default settings file",
            Self::Library => "library file",
            Self::LibraryLog => "library log",
            Self::SessionLog => "session log",
            Self::DismissedMarker => "dismissed-session marker",
        })
    }
}

#[derive(Debug, Error)]
pub enum ConfigurationError {
    #[error("settings file is missing: {0}")]
    MissingSettings(PathBuf),

    #[error("invalid {kind} at {path}{}: {source}", self.line_suffix())]
    InvalidJson {
        kind: DataFileKind,
        path: PathBuf,
        line: Option<usize>,
        #[source]
        source: serde_json::Error,
    },

    #[error("invalid {kind} at {path}{}: {message}", self.line_suffix())]
    InvalidData {
        kind: DataFileKind,
        path: PathBuf,
        line: Option<usize>,
        message: String,
    },

    #[error("I/O error while {action} {path}: {source}")]
    Io {
        action: &'static str,
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("settings document must be a JSON object")]
    SettingsNotObject,

    #[error("library document must be a JSON object with a songs array of objects")]
    InvalidLibraryShape,

    #[error("JSON serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl ConfigurationError {
    pub fn line_suffix(&self) -> String {
        match self {
            Self::InvalidJson {
                line: Some(line), ..
            }
            | Self::InvalidData {
                line: Some(line), ..
            } => format!(" line {line}"),
            _ => String::new(),
        }
    }
}
