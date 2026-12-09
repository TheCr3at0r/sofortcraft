use super::server_type::ServerType;
use crate::error::ConfigError;

pub struct ServerConfig {
    name: String,
    version: String,
    port: u16,
    memory: u32,
    server_type: ServerType,
    description: Option<String>,
    eula: bool,
}
impl ServerConfig {
    pub fn calculate_heap(&self) -> u32 {
        self.memory * 75 / 100
    }
    pub fn print_info(&self) {
        println!("Server: {}", self.name);
        println!("Version: {}", self.version);
        println!("Type: {}", self.server_type.as_str());
        println!("Supports Mods: {}", self.server_type.supports_mods());
        println!("Supports Plugins: {}", self.server_type.supports_plugins());
        println!("Port: {}", self.port);
        println!("Memory: {} MiB", self.memory);
        println!("Java Heap: {} MiB", self.calculate_heap());
        println!("EULA: {}", self.eula);
        println!(
            "Description: {}",
            self.description.as_deref().unwrap_or("No Description")
        );
        if let Err(error) = self.validate() {
            println!("Valid: false");
            println!("Error: {}", error.as_str());
        } else {
            println!("Valid: true");
        }
    }
    pub fn set_memory(&mut self, memory: u32) {
        self.memory = memory;
    }
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }
    pub fn set_version(&mut self, version: &str) {
        self.version = version.to_string();
    }
    pub fn set_server_type(&mut self, server_type: ServerType) {
        self.server_type = server_type;
    }
    pub fn set_description(&mut self, description: &str) {
        self.description = Some(description.to_string());
    }
    pub fn clear_description(&mut self) {
        self.description = None;
    }
    pub fn accept_eula(&mut self) {
        self.eula = true;
    }
    pub fn is_valid(&self) -> bool {
        self.validate().is_ok()
    }
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.name.is_empty() {
            return Err(ConfigError::EmptyName);
        }
        if self.version.is_empty() {
            return Err(ConfigError::EmptyVersion);
        }
        if self.port == 0 {
            return Err(ConfigError::InvalidPort);
        }
        if self.memory < 512 {
            return Err(ConfigError::InsufficientMemory);
        }
        if !self.eula {
            return Err(ConfigError::EulaNotAccepted);
        }
        Ok(())
    }
    pub fn new(
        name: String,
        version: String,
        server_type: ServerType,
        port: u16,
        memory: u32,
        description: Option<String>,
        eula: bool,
    ) -> Self {
        Self {
            name,
            version,
            server_type,
            port,
            memory,
            description,
            eula,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_valid_config() -> ServerConfig {
        ServerConfig {
            name: "Test".to_string(),
            version: "1.20.0".to_string(),
            memory: 4096,
            port: 25565,
            server_type: ServerType::Vanilla,
            description: None,
            eula: true,
        }
    }

    #[test]
    fn test_calculate_heap() {
        let mut test_config = create_valid_config();
        test_config.memory = 0;
        assert_eq!(test_config.calculate_heap(), 0);
        test_config.memory = 512;
        assert_eq!(test_config.calculate_heap(), 384);
        test_config.memory = 1024;
        assert_eq!(test_config.calculate_heap(), 768);
        test_config.memory = 4096;
        assert_eq!(test_config.calculate_heap(), 3072);
        test_config.memory = 8192;
        assert_eq!(test_config.calculate_heap(), 6144);
    }

    #[test]
    fn test_validate() {
        let test_config = create_valid_config();
        assert_eq!(test_config.validate(), Ok(()));
        let mut test_config = create_valid_config();
        test_config.name = "".to_string();
        assert_eq!(test_config.validate(), Err(ConfigError::EmptyName));
        let mut test_config = create_valid_config();
        test_config.version = "".to_string();
        assert_eq!(test_config.validate(), Err(ConfigError::EmptyVersion));
        let mut test_config = create_valid_config();
        test_config.port = 0;
        assert_eq!(test_config.validate(), Err(ConfigError::InvalidPort));
        let mut test_config = create_valid_config();
        test_config.memory = 511;
        assert_eq!(test_config.validate(), Err(ConfigError::InsufficientMemory));
        let mut test_config = create_valid_config();
        test_config.memory = 512;
        assert_eq!(test_config.validate(), Ok(()));
        let mut test_config = create_valid_config();
        test_config.eula = false;
        assert_eq!(test_config.validate(), Err(ConfigError::EulaNotAccepted));
    }

    #[test]
    fn test_set_description() {
        let mut test_config = create_valid_config();
        assert_eq!(test_config.description, None);
        test_config.set_description("description");
        assert_eq!(test_config.description, Some("description".to_string()));
        test_config.clear_description();
        assert_eq!(test_config.description, None);
    }
}
