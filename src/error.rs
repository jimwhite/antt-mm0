use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Malformed = 2,
    Invalid = 3,
    Unsupported = 4,
    MissingDependency = 5,
    ResourceExhausted = 6,
    Internal = 7,
}

#[derive(Debug)]
pub struct Error {
    pub exit: Exit,
    pub message: String,
}

impl Error {
    pub fn new(exit: Exit, message: impl Into<String>) -> Self {
        Self {
            exit,
            message: message.into(),
        }
    }

    pub fn malformed(message: impl Into<String>) -> Self {
        Self::new(Exit::Malformed, message)
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(Exit::Invalid, message)
    }
    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::new(Exit::Unsupported, message)
    }
    pub fn missing(message: impl Into<String>) -> Self {
        Self::new(Exit::MissingDependency, message)
    }
    pub fn resource(message: impl Into<String>) -> Self {
        Self::new(Exit::ResourceExhausted, message)
    }
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(Exit::Internal, message)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::internal(format!("I/O error: {value}"))
    }
}

pub type Result<T> = std::result::Result<T, Error>;
