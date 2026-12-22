use clap::{Args, ValueEnum};

/// Launch a pack by name
#[derive(Debug, Args)]
pub struct LaunchArgs {
    /// Pack name
    #[arg()]
    pub name: String,

    /// How to start the game
    #[arg(long, value_enum, default_value_t = LaunchMode::Steam)]
    pub launch_type: LaunchMode,

    /// Honor user settings for addon selection.
    /// Disabling means that no optionals will be loaded,
    /// the users selection of externals will be ignored,
    /// same for the users selection of disabled addons
    #[arg(long, default_value = "true")]
    pub honor_user_settings: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
#[non_exhaustive]
pub enum LaunchMode {
    /// Launch through Steam
    Steam,
    /// Launch the game executable directly
    #[cfg(target_os = "windows")]
    File,
}
