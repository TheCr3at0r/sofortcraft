pub enum ServerType {
    Vanilla,
    Paper,
    Fabric,
    Forge,
    NeoForge,
}
impl ServerType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::Paper => "Paper",
            Self::Fabric => "Fabric",
            Self::Forge => "Forge",
            Self::NeoForge => "NeoForge",
        }
    }
    pub fn supports_mods(&self) -> bool {
        matches!(self, Self::Fabric | Self::Forge | Self::NeoForge)
    }
    pub fn supports_plugins(&self) -> bool {
        matches!(self, Self::Paper)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_as_str() {
        assert_eq!(ServerType::Vanilla.as_str(), "Vanilla");
        assert_eq!(ServerType::Paper.as_str(), "Paper");
        assert_eq!(ServerType::Fabric.as_str(), "Fabric");
        assert_eq!(ServerType::Forge.as_str(), "Forge");
        assert_eq!(ServerType::NeoForge.as_str(), "NeoForge");
    }

    #[test]
    fn test_supports_mods() {
        assert!(!ServerType::Vanilla.supports_mods());
        assert!(!ServerType::Paper.supports_mods());
        assert!(ServerType::Fabric.supports_mods());
        assert!(ServerType::Forge.supports_mods());
        assert!(ServerType::NeoForge.supports_mods());
    }

    #[test]
    fn test_supports_plugins() {
        assert!(!ServerType::Vanilla.supports_plugins());
        assert!(ServerType::Paper.supports_plugins());
        assert!(!ServerType::Fabric.supports_plugins());
        assert!(!ServerType::Forge.supports_plugins());
        assert!(!ServerType::NeoForge.supports_plugins());
    }
}
