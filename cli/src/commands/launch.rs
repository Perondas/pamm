use pamm_cli_args::commands::launch::{LaunchArgs, LaunchMode};
use pamm_lib::application::pack::launch::launch_pack::LaunchParams;
use pamm_lib::application::repo::client::ClientRepoHandle;
use pamm_lib::domain::pack::pack_user_settings::IgnoredUserSettings;
use std::env::current_dir;

pub async fn launch_command(args: LaunchArgs) -> anyhow::Result<()> {
    let handle = ClientRepoHandle::open(&current_dir()?).await?;

    let ignored = if args.do_not_honor_user_settings {
        IgnoredUserSettings::ALL
    } else {
        IgnoredUserSettings {
            optionals: args.ignore_optionals,
            externals: args.ignore_externals,
            disabled_addons: args.ignore_disabled_addons,
        }
    };

    let launch_params = LaunchParams::new(to_lib_mode(args.launch_type), ignored);
    let outcome = handle.launch_pack(&args.name, &launch_params).await?;

    if let Some(preset_path) = outcome.preset_path {
        println!("Wrote preset to {preset_path}");
        #[cfg(target_os = "linux")]
        println!("If Arma starts without mods, check `pamm linux`.");
    }

    Ok(())
}

fn to_lib_mode(mode: LaunchMode) -> pamm_lib::application::pack::launch::launch_pack::LaunchMode {
    use pamm_lib::application::pack::launch::launch_pack::LaunchMode as LibLaunchMode;

    match mode {
        #[cfg(target_os = "windows")]
        LaunchMode::File => LibLaunchMode::Executable,
        _ => LibLaunchMode::Steam,
    }
}
