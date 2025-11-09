use anyhow::{Context, Result};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SdkVersion {
    pub version: String,
    pub display_name: String,
}

impl SdkVersion {
    pub fn new(version: String) -> Self {
        // Simple and clear: just the version number
        let display_name = version.clone();
        Self {
            version,
            display_name,
        }
    }
}

/// Detects installed Flatpak SDKs on the system
pub fn detect_installed_sdks() -> Result<Vec<SdkVersion>> {
    let output = Command::new("flatpak")
        .args(["list", "--runtime", "--columns=application,version"])
        .output()
        .context("Failed to run 'flatpak list'. Make sure flatpak is installed.")?;

    if !output.status.success() {
        anyhow::bail!("Failed to list flatpak runtimes");
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut sdks = Vec::new();

    for line in stdout.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let runtime_name = parts[0];
            let version = parts[1];

            // Look for org.freedesktop.Sdk
            if runtime_name == "org.freedesktop.Sdk" {
                sdks.push(SdkVersion::new(version.to_string()));
            }
        }
    }

    // Sort versions in descending order (newest first)
    sdks.sort_by(|a, b| {
        version_compare(&b.version, &a.version)
    });

    if sdks.is_empty() {
        anyhow::bail!(
            "No Freedesktop SDK found. Install one with:\n  \
            flatpak install flathub org.freedesktop.Sdk"
        );
    }

    Ok(sdks)
}

/// Simple version comparison (descending order)
fn version_compare(a: &str, b: &str) -> std::cmp::Ordering {
    let a_parts: Vec<u32> = a.split('.').filter_map(|s| s.parse().ok()).collect();
    let b_parts: Vec<u32> = b.split('.').filter_map(|s| s.parse().ok()).collect();

    for i in 0..a_parts.len().max(b_parts.len()) {
        let a_val = a_parts.get(i).copied().unwrap_or(0);
        let b_val = b_parts.get(i).copied().unwrap_or(0);

        match a_val.cmp(&b_val) {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }

    std::cmp::Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_compare() {
        assert_eq!(version_compare("23.08", "22.08"), std::cmp::Ordering::Greater);
        assert_eq!(version_compare("23.08", "23.08"), std::cmp::Ordering::Equal);
        assert_eq!(version_compare("22.08", "23.08"), std::cmp::Ordering::Less);
    }
}
