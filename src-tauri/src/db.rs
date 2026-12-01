//! Lightweight local configuration storage for the desktop client template.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ClientConfig {
    pub gateway_url: String,
    pub last_profile: String,
}

fn config_file_path() -> Result<PathBuf, String> {
    let base_dir = dirs::home_dir()
        .ok_or_else(|| "Failed to resolve home directory".to_string())?
        .join(".antigravity-client");
    std::fs::create_dir_all(&base_dir)
        .map_err(|e| format!("Failed to create config directory: {}", e))?;
    Ok(base_dir.join("config.json"))
}

pub fn save_client_config(gateway_url: &str, profile: &str) -> Result<(), String> {
    let path = config_file_path()?;
    let cfg = ClientConfig {
        gateway_url: gateway_url.to_string(),
        last_profile: profile.to_string(),
    };
    let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| format!("Failed to write config: {}", e))
}

pub fn clear_client_config() -> Result<(), String> {
    let path = config_file_path()?;
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}
