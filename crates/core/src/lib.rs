//! winfix-core: tweak definitions, backends, backup/undo.

pub mod registry;

/// One reversible tweak: a DWORD under HKEY_CURRENT_USER.
pub struct Tweak {
    pub id: &'static str,
    pub key: &'static str,
    pub value: &'static str,
    pub desired: u32,
}

pub const SHOW_FILE_EXTENSIONS: Tweak = Tweak {
    id: "show-file-extensions",
    key: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
    value: "HideFileExt",
    desired: 0,
};

impl Tweak {
    /// True if the registry already holds the desired value.
    pub fn is_applied(&self) -> std::io::Result<bool> {
        let current = registry::read_dword(self.key, self.value)?;
        Ok(current == Some(self.desired))
    }
}
