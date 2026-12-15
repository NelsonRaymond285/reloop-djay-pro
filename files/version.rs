//! Static build info for Reloop Djay Pro.

pub const BUILD_VERSION: &str  = "v4.4.0";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "47043c0137fe";
pub const BUILD_TIMESTAMP: u64 = 1766120044;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Reloop Djay Pro", BUILD_VERSION, BUILD_CHANNEL)
}
