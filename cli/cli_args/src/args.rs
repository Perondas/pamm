use crate::commands::build::BuildArgs;
use crate::commands::deploy::DeployArgs;
use crate::commands::init_remote::InitRemoteArgs;
use crate::commands::launch::LaunchArgs;
use crate::commands::status::StatusArgs;
use crate::commands::sync_pack::SyncPackArgs;
use crate::commands::sync_this_only_pack::SyncThisOnlyPackArgs;
use crate::subcommands::addons::AddonArgs;
use crate::subcommands::externals::ExternalsArgs;
use crate::subcommands::local_packs::LocalPacksArgs;
use crate::subcommands::optionals::OptionalArgs;
use crate::subcommands::pack::PackArgs;
use clap::{Parser, Subcommand};

/// Personal ARMA mod manager CLI
#[derive(Parser, Debug)]
#[command(name = "pamm_cli", author, version, about, long_about = None)]
pub struct Args {
    #[clap(subcommand)]
    pub command: AppSubcommand,

    /// Optional log level (e.g., "info", "debug", "error")
    #[clap(long)]
    pub log_level: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum AppSubcommand {
    /// Initialize a local repository
    Init,
    InitRemote(InitRemoteArgs),
    Build(BuildArgs),
    Sync(SyncPackArgs),
    SyncThisOnly(SyncThisOnlyPackArgs),
    Launch(LaunchArgs),
    #[cfg(target_os = "linux")]
    Linux(crate::subcommands::linux::LinuxArgs),
    Optionals(OptionalArgs),
    Externals(ExternalsArgs),
    Local(LocalPacksArgs),
    Deploy(DeployArgs),
    Status(StatusArgs),
    Pack(PackArgs),
    Addons(AddonArgs),
}
