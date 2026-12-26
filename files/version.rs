//! Static build info for Zonealarm Anti Ransomware.

pub const BUILD_VERSION: &str  = "v2.2.7";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "cd70f7a169df";
pub const BUILD_TIMESTAMP: u64 = 1736619122;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Zonealarm Anti Ransomware", BUILD_VERSION, BUILD_CHANNEL)
}
