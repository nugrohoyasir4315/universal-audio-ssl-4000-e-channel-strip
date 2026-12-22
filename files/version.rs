//! Static build info for Universal Audio Ssl 4000 E Channel Strip.

pub const BUILD_VERSION: &str  = "v2.9.15";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "39272dd1564b";
pub const BUILD_TIMESTAMP: u64 = 1737746884;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Universal Audio Ssl 4000 E Channel Strip", BUILD_VERSION, BUILD_CHANNEL)
}
