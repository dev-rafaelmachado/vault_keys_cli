use crate::secret::Secret;
use itertools::Itertools;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Vault {
    secrets: Vec<Secret>,
}

impl Vault {
    pub fn new() -> Self {
        Self { secrets: vec![] }
    }

    pub fn add_secret(&mut self, secret: Secret) {
        self.secrets.push(secret);
    }

    pub fn get_secrets(&self, tag: Option<&str>) -> Vec<&Secret> {
        self.secrets
            .iter()
            .sorted_by(|a, b| a.name.cmp(&b.name))
            .filter(|s| match tag {
                Some(t) => s.has_tag(t),
                None => true,
            })
            .collect()
    }

    pub fn get_secret(&self, name: &str) -> Option<&Secret> {
        self.secrets.iter().find(|s| s.name == name)
    }

    pub fn remove_secret(&mut self, name: &str) -> bool {
        if let Some(pos) = self.secrets.iter().position(|s| s.name == name) {
            self.secrets.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn secrets_mut(&mut self) -> &mut Vec<Secret> {
        &mut self.secrets
    }
}
