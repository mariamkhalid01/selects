use std::path::Path;

/// Every variant carries a message that is safe to show to the person using the app.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    NotFound(String),
    Permission(String),
    Conflict(String),
    Invalid(String),
    Unsupported(String),
    Internal(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn kind(&self) -> &'static str {
        match self {
            Error::NotFound(_) => "not_found",
            Error::Permission(_) => "permission",
            Error::Conflict(_) => "conflict",
            Error::Invalid(_) => "invalid",
            Error::Unsupported(_) => "unsupported",
            Error::Internal(_) => "internal",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Error::NotFound(m)
            | Error::Permission(m)
            | Error::Conflict(m)
            | Error::Invalid(m)
            | Error::Unsupported(m)
            | Error::Internal(m) => m,
        }
    }

    pub fn io(e: &std::io::Error, path: &Path) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        match e.kind() {
            std::io::ErrorKind::NotFound => {
                Error::NotFound(format!("“{name}” is no longer at that location."))
            }
            std::io::ErrorKind::PermissionDenied => {
                Error::Permission(format!("Selects doesn’t have permission to use “{name}”."))
            }
            std::io::ErrorKind::AlreadyExists => {
                Error::Conflict(format!("“{name}” already exists."))
            }
            _ => Error::Internal(format!("Couldn’t use “{name}”: {e}")),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}
impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Internal(format!("Library database error: {e}"))
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Invalid(format!("Unexpected request: {e}"))
    }
}
