//! winfix-core: tweak definitions, backends, backup/undo.

/// Which OS this binary was compiled for. Proves the cross-compile target.
pub fn target_os() -> &'static str {
    std::env::consts::OS
}
