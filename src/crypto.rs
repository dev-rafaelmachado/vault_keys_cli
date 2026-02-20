use aes_gcm::{
    Aes256Gcm, Key, Nonce,
    aead::{Aead, KeyInit},
};
use base64::{Engine as _, engine::general_purpose};
use rand_core::{OsRng, TryRngCore};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedData {
    pub salt: String,
    pub nonce: String,
    pub ciphertext: String,
}

pub fn derive_key(password: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(password.as_bytes(), salt, 600_000, &mut key);
    key
}

pub fn encrypt(plaintext: &str, password: &str) -> EncryptedData {
    // Gera salt e nonce aleatórios
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    OsRng
        .try_fill_bytes(&mut salt)
        .expect("failed to generate salt");
    OsRng
        .try_fill_bytes(&mut nonce_bytes)
        .expect("failed to generate nonce");

    let key_bytes = derive_key(password, &salt);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .expect("encryption failed");

    EncryptedData {
        salt: general_purpose::STANDARD.encode(salt),
        nonce: general_purpose::STANDARD.encode(nonce_bytes),
        ciphertext: general_purpose::STANDARD.encode(ciphertext),
    }
}

pub fn decrypt(encrypted: &EncryptedData, password: &str) -> Result<String, String> {
    let salt = general_purpose::STANDARD
        .decode(&encrypted.salt)
        .map_err(|e| format!("invalid salt: {e}"))?;
    let nonce_bytes = general_purpose::STANDARD
        .decode(&encrypted.nonce)
        .map_err(|e| format!("invalid nonce: {e}"))?;
    let ciphertext = general_purpose::STANDARD
        .decode(&encrypted.ciphertext)
        .map_err(|e| format!("invalid ciphertext: {e}"))?;

    let key_bytes = derive_key(password, &salt);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext.as_slice())
        .map_err(|_| "decryption failed — senha incorreta ou dados corrompidos".to_string())?;

    String::from_utf8(plaintext).map_err(|e| format!("invalid utf-8: {e}"))
}
