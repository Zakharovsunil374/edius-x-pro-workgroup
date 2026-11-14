//! Static build info for Edius X Pro Workgroup.

pub const BUILD_VERSION: &str  = "v3.3.0";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "328f00d7ead2";
pub const BUILD_TIMESTAMP: u64 = 1729925854;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Edius X Pro Workgroup", BUILD_VERSION, BUILD_CHANNEL)
}
