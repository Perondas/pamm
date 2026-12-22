use crate::subcommands::addons::toggle_addon_disabled::ToggleAddonDisabledArgs;
use clap::Subcommand;

pub mod toggle_addon_disabled;

#[derive(Debug, clap::Args)]
pub struct AddonArgs {
    #[clap(subcommand)]
    pub command: AddonsSubcommand,
}

#[derive(Debug, Subcommand)]
/// Manage optional addons
pub enum AddonsSubcommand {
    Disable(ToggleAddonDisabledArgs),
}
