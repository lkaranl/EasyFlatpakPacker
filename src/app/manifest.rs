use askama::Template;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

#[derive(Template)]
#[template(path = "manifest.yaml", escape = "none")]
pub struct ManifestTemplate {
    pub app_id: String,
    pub app_name: String,
    pub binary_name: String,
    pub binary_path: String,
    pub sdk_version: String,
}

impl ManifestTemplate {
    pub fn new(
        app_name: String,
        app_id: String,
        binary_path: PathBuf,
        sdk_version: String,
    ) -> Result<Self> {
        let binary_name = binary_path
            .file_name()
            .context("Failed to get binary filename")?
            .to_string_lossy()
            .to_string();

        let binary_path = binary_path
            .canonicalize()
            .context("Failed to resolve binary path")?
            .to_string_lossy()
            .to_string();

        Ok(Self {
            app_id,
            app_name,
            binary_name,
            binary_path,
            sdk_version,
        })
    }

    pub fn render_to_file(&self, output_path: &Path) -> Result<()> {
        let content = self.render().context("Failed to render manifest template")?;
        std::fs::write(output_path, content)
            .context("Failed to write manifest file")?;
        Ok(())
    }
}

/// Validates an application ID to ensure it follows reverse DNS notation
pub fn validate_app_id(app_id: &str) -> Result<()> {
    if app_id.is_empty() {
        anyhow::bail!("Application ID cannot be empty");
    }

    let parts: Vec<&str> = app_id.split('.').collect();
    if parts.len() < 3 {
        anyhow::bail!("Application ID must have at least 3 parts (e.g., com.example.App)");
    }

    for part in parts {
        if part.is_empty() {
            anyhow::bail!("Application ID parts cannot be empty");
        }
        if !part.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            anyhow::bail!("Application ID can only contain alphanumeric characters, underscores, and hyphens");
        }
    }

    Ok(())
}

/// Generates a suggested app ID from an app name
pub fn suggest_app_id(app_name: &str) -> String {
    let sanitized = app_name
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<Vec<_>>()
        .join("");

    if sanitized.is_empty() {
        "com.example.MyApp".to_string()
    } else {
        format!("com.example.{}", sanitized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_suggest_app_id() {
        assert_eq!(suggest_app_id("My Cool App"), "com.example.MyCoolApp");
        assert_eq!(suggest_app_id("simple"), "com.example.Simple");
        assert_eq!(suggest_app_id(""), "com.example.MyApp");
    }

    #[test]
    fn test_validate_app_id() {
        assert!(validate_app_id("com.example.MyApp").is_ok());
        assert!(validate_app_id("org.freedesktop.Platform").is_ok());
        assert!(validate_app_id("invalid").is_err());
        assert!(validate_app_id("com.").is_err());
        assert!(validate_app_id("").is_err());
    }
}
