use serde::{Deserialize, Serialize};
use std::fmt;

use crate::crypto::EncryptedData;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Secret {
    pub name: String,
    pub content: EncryptedData,
    pub tags: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Secret {
    pub fn new(name: String, content: EncryptedData, tags: Vec<String>) -> Self {
        Self {
            name,
            content,
            tags,
            created_at: chrono::Utc::now(),
        }
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }

    pub fn tags_for_display(&self) -> String {
        self.tags.join(", ")
    }

    pub fn created_at_for_display(&self) -> String {
        self.created_at.format("%Y-%m-%d %H:%M:%S").to_string()
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} | {} | {}",
            self.name,
            self.tags_for_display(),
            self.created_at_for_display()
        )
    }
}
