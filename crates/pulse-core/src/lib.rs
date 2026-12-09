//! Shared domain types, configuration models, and core error definitions for Pulse.

/// Application version reported across client and server components.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::APP_VERSION;

    #[test]
    fn version_is_populated() {
        assert!(!APP_VERSION.is_empty());
    }
}
