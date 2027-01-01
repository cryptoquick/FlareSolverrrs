use std::fmt;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    ChromeNotFound,
    Timeout,
    AccessDenied,
    Cdp,
    Io,
    Config,
    Challenge,
}

#[derive(Debug, Clone)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn msg(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Challenge, message)
    }

    pub fn access_denied() -> Self {
        Self::new(
            ErrorKind::AccessDenied,
            "Cloudflare has blocked this request. Probably your IP is banned for this site, check in your web browser.",
        )
    }

    pub fn timeout_after(seconds: f64) -> Self {
        Self::new(
            ErrorKind::Timeout,
            format!("Error solving the challenge. Timeout after {seconds} seconds."),
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Self::new(ErrorKind::Io, e.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Self::new(ErrorKind::Cdp, e.to_string())
    }
}

impl From<url::ParseError> for Error {
    fn from(e: url::ParseError) -> Self {
        Self::new(ErrorKind::Config, e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
