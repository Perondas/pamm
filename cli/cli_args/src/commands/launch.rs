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

    /// Do not honor user settings for addon selection.
    /// This means that no optionals will be loaded,
    /// the users selection of externals will be ignored,
    /// same for the users selection of disabled addons.
    /// Same as setting all of the `--ignore-*` flags
    #[arg(long, short, default_value = "false")]
    pub do_not_honor_user_settings: bool,

    /// Launch without optionals, even the ones the user enabled
    #[arg(long)]
    pub ignore_optionals: bool,

    /// Launch without the externals the user added
    #[arg(long)]
    pub ignore_externals: bool,

    /// Launch with all required addons, even the ones the user disabled
    #[arg(long)]
    pub ignore_disabled_addons: bool,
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
