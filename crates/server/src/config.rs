use ai_providers::ProviderConfig;
use serde::Deserialize;
use std::path::Path;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    pub ai: Option<ProviderConfig>,
}

/// File errors intentionally omit contents: config mistakes must not leak secrets.
pub fn load(path: &Path) -> Result<FileConfig, &'static str> {
    let content = std::fs::read_to_string(path).map_err(|_| "Could not read PCB_CONFIG file")?;
    toml::from_str(&content).map_err(|_| "Invalid PCB_CONFIG file; see config/example.toml")
}
