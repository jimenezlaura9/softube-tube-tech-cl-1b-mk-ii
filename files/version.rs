//! Static build info for Softube Tube Tech Cl 1B Mk Ii.

pub const BUILD_VERSION: &str  = "v1.1.4";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "70335e95e2e2";
pub const BUILD_TIMESTAMP: u64 = 1755782940;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Softube Tube Tech Cl 1B Mk Ii", BUILD_VERSION, BUILD_CHANNEL)
}
