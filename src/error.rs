#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    EmptyName,
    EmptyVersion,
    InvalidPort,
    InsufficientMemory,
    EulaNotAccepted,
}
impl ConfigError {
    pub fn as_str(&self) -> &str {
        match self {
            Self::EmptyName => "Empty Name",
            Self::EmptyVersion => "Empty Version",
            Self::InvalidPort => "Invalid Port",
            Self::InsufficientMemory => "Insufficient Memory",
            Self::EulaNotAccepted => "EULA not accepted",
        }
    }
}
