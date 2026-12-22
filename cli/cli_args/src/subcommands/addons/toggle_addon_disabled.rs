use clap::Args;

/// Interactively enable or disable addons of a pack
#[derive(Debug, Args)]
pub struct ToggleAddonDisabledArgs {
    /// Pack name
    #[arg()]
    pub name: String,
}
