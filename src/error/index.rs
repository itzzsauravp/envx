use arboard;
use orion::{self};
use std::{fmt::Display, io};

#[allow(dead_code)]
pub enum EnvxError {
    AlreadyRedactedError,
    Crypto(orion::errors::UnknownCryptoError),
    EnvVarNotFoundError(String),
    Io(io::Error),
    MalformedEnvError(usize),
    UnexpectedError,
    ClipboardError(String),
}

impl Display for EnvxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnvxError::AlreadyRedactedError => write!(f, "File has already been redacted"),
            EnvxError::Crypto(err) => write!(f, "Orion operation error: {:?}", err),
            EnvxError::EnvVarNotFoundError(var) => write!(f, "Env variable not found: {var}"),
            EnvxError::Io(err) => write!(f, "IO operation error: {:?}", err),
            EnvxError::MalformedEnvError(line) => write!(f, "Malformed env at line: {line}"),
            EnvxError::UnexpectedError => write!(f, "Unexpected error occured"),
            EnvxError::ClipboardError(err) => write!(f, "{err}"),
        }
    }
}

impl std::fmt::Debug for EnvxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl From<io::Error> for EnvxError {
    fn from(err: io::Error) -> Self {
        EnvxError::Io(err)
    }
}

impl From<orion::errors::UnknownCryptoError> for EnvxError {
    fn from(err: orion::errors::UnknownCryptoError) -> Self {
        EnvxError::Crypto(err)
    }
}

impl From<arboard::Error> for EnvxError {
    fn from(err: arboard::Error) -> Self {
        match err {
            arboard::Error::ClipboardNotSupported => {
                EnvxError::ClipboardError("Clipboard not supoprted".to_string())
            }
            arboard::Error::ClipboardOccupied => {
                EnvxError::ClipboardError("Clipboard already occupied".to_string())
            }
            arboard::Error::ContentNotAvailable => {
                EnvxError::ClipboardError("Clipboard contents not available".to_string())
            }
            arboard::Error::ConversionFailure => {
                EnvxError::ClipboardError("Clipboard conversion faliure".to_string())
            }
            _ => EnvxError::ClipboardError("Clipboard unexpected error occured".to_string()),
        }
    }
}
