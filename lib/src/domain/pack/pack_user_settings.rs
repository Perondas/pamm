use crate::application::addons::externals::ExternalAddon;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct PackUserSettings {
    pub enabled_optionals: HashSet<String>,
    #[serde(default)]
    pub external_addons: HashSet<ExternalAddon>,
    #[serde(default)]
    pub launch_params: Vec<String>,
    #[serde(default)]
    pub disabled_addons: HashSet<String>,
}

/// Which parts of the [`PackUserSettings`] to leave out when working out the
/// addons of a pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IgnoredUserSettings {
    /// Load no optionals, even the ones the user enabled.
    pub optionals: bool,
    /// Load none of the external addons the user added.
    pub externals: bool,
    /// Load required addons even if the user disabled them.
    pub disabled_addons: bool,
}

impl IgnoredUserSettings {
    /// Honor all user settings.
    pub const NONE: Self = Self {
        optionals: false,
        externals: false,
        disabled_addons: false,
    };

    /// Use the pack exactly as its author configured it.
    pub const ALL: Self = Self {
        optionals: true,
        externals: true,
        disabled_addons: true,
    };
}
