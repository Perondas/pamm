use pamm_cli_args::subcommands::addons::toggle_addon_disabled::ToggleAddonDisabledArgs;
use pamm_lib::application::pack::read::get_pack::GetPack;
use pamm_lib::application::pack::write::save_pack_settings::SavePackSettings;
use pamm_lib::application::repo::client::ClientRepoHandle;
use std::collections::HashSet;
use std::env::current_dir;

pub async fn toggle_addons_disabled(args: ToggleAddonDisabledArgs) -> anyhow::Result<()> {
    let handle = ClientRepoHandle::open(&current_dir()?).await?;

    let (config, mut settings) = handle.get_pack_with_settings(&args.name).await?;

    let mut all_addons = config.mandatory_addons().collect::<Vec<_>>();
    all_addons.sort_by_key(|a| a.name.to_lowercase());

    if all_addons.is_empty() {
        println!("No addons to disable");
        return Ok(());
    }

    let selection = dialoguer::MultiSelect::new()
        .with_prompt("What addons to disable?")
        .items(
            all_addons
                .iter()
                .map(|a| <String as AsRef<str>>::as_ref(&a.name)),
        )
        .defaults(
            &all_addons
                .iter()
                .map(|a| settings.disabled_addons.contains(&a.name))
                .collect::<Vec<_>>(),
        )
        .interact()?;

    let disabled_addons = selection
        .into_iter()
        .map(|i| all_addons[i].name.to_owned())
        .collect::<HashSet<_>>();

    settings.disabled_addons = disabled_addons;

    handle.save_pack_settings(&args.name, &settings).await?;

    Ok(())
}
