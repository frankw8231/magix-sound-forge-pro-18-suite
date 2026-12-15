//! Static build info for Magix Sound Forge Pro 18 Suite.

pub const BUILD_VERSION: &str  = "v2.2.17";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "5d3e11ca2587";
pub const BUILD_TIMESTAMP: u64 = 1728787870;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Magix Sound Forge Pro 18 Suite", BUILD_VERSION, BUILD_CHANNEL)
}
