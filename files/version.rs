//! Static build info for Vortex Mod Manager.

pub const BUILD_VERSION: &str  = "v1.9.19";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "c84f13d74275";
pub const BUILD_TIMESTAMP: u64 = 1778408727;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vortex Mod Manager", BUILD_VERSION, BUILD_CHANNEL)
}
