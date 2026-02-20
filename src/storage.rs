use crate::crypto::{decrypt, encrypt};
use crate::vault::Vault;
use std::fs;
use std::path::PathBuf;

/// Retorna o caminho padrão do vault
pub fn get_default_vault_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".vault");
    path.push("vault.json");
    path
}

/// Salva o vault no caminho padrão
pub fn save_vault_default(vault: &Vault, password: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = get_default_vault_path();
    save_vault(vault, &path, password)
}

/// Salva o vault em um caminho específico
pub fn save_vault(
    vault: &Vault,
    path: &PathBuf,
    password: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(vault)?;
    let encrypted = encrypt(json.as_str(), password);
    let file_content = serde_json::to_string(&encrypted)?;
    fs::write(path, file_content)?;
    Ok(())
}

/// Carrega o vault do caminho padrão (ou cria novo se não existir)
pub fn load_vault_default(password: &str) -> Vault {
    let path = get_default_vault_path();
    load_vault(&path, password).unwrap_or_else(|_| Vault::new())
}

/// Carrega o vault de um caminho específico
pub fn load_vault(path: &PathBuf, password: &str) -> Result<Vault, Box<dyn std::error::Error>> {
    let file_content = fs::read_to_string(path)?;
    let encrypted: crate::crypto::EncryptedData = serde_json::from_str(&file_content)?;
    let json = decrypt(&encrypted, password)?;
    let vault = serde_json::from_str(&json)?;
    Ok(vault)
}
