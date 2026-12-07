// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-xapp — per-application defaults store (settings keyed by app id).
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultsError {
    EmptyKey,
}

impl fmt::Display for DefaultsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => write!(f, "key must not be empty"),
        }
    }
}

impl std::error::Error for DefaultsError {}

/// Key/value settings store scoped per application id.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AppDefaults {
    /// app_id -> (key -> value)
    apps: BTreeMap<String, BTreeMap<String, String>>,
}

impl AppDefaults {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a default; returns the previous value if any.
    pub fn set(
        &mut self,
        app: &str,
        key: &str,
        value: &str,
    ) -> Result<Option<String>, DefaultsError> {
        if key.trim().is_empty() {
            return Err(DefaultsError::EmptyKey);
        }
        Ok(self
            .apps
            .entry(app.to_string())
            .or_default()
            .insert(key.to_string(), value.to_string()))
    }

    pub fn get(&self, app: &str, key: &str) -> Option<&str> {
        self.apps.get(app)?.get(key).map(String::as_str)
    }

    pub fn remove(&mut self, app: &str, key: &str) -> Option<String> {
        self.apps.get_mut(app)?.remove(key)
    }

    /// All keys for an app.
    pub fn keys(&self, app: &str) -> Vec<&str> {
        self.apps
            .get(app)
            .map(|m| m.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// All registered app ids.
    pub fn apps(&self) -> Vec<&str> {
        self.apps.keys().map(String::as_str).collect()
    }

    /// Remove an entire app entry.
    pub fn remove_app(&mut self, app: &str) -> Option<BTreeMap<String, String>> {
        self.apps.remove(app)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_get_roundtrip_aaa() {
        let mut d = AppDefaults::new();
        d.set("editor", "theme", "dark").unwrap();
        assert_eq!(d.get("editor", "theme"), Some("dark"));
    }

    #[test]
    fn test_set_returns_previous_aaa() {
        let mut d = AppDefaults::new();
        assert_eq!(d.set("app", "k", "v1").unwrap(), None);
        assert_eq!(d.set("app", "k", "v2").unwrap(), Some("v1".into()));
    }

    #[test]
    fn test_apps_isolated_aaa() {
        let mut d = AppDefaults::new();
        d.set("a", "k", "1").unwrap();
        d.set("b", "k", "2").unwrap();
        assert_eq!(d.get("a", "k"), Some("1"));
        assert_eq!(d.get("b", "k"), Some("2"));
        assert_eq!(d.apps().len(), 2);
    }

    #[test]
    fn test_empty_key_rejected_aaa() {
        assert_eq!(
            AppDefaults::new().set("a", "  ", "v").unwrap_err(),
            DefaultsError::EmptyKey
        );
    }

    #[test]
    fn test_remove_app_aaa() {
        let mut d = AppDefaults::new();
        d.set("a", "k", "v").unwrap();
        assert!(d.remove_app("a").is_some());
        assert!(d.get("a", "k").is_none());
        assert!(d.apps().is_empty());
    }
}
