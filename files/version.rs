//! Static build info for Jetbrains Fleet 1 30.

pub const BUILD_VERSION: &str  = "v3.0.29";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "328c7761c7d1";
pub const BUILD_TIMESTAMP: u64 = 1713098353;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Jetbrains Fleet 1 30", BUILD_VERSION, BUILD_CHANNEL)
}
