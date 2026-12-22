use pamm_cli_args::subcommands::optionals::toggle_optionals::ToggleOptionalsArgs;
use pamm_lib::application::addons::optionals::GetOptionals;
use pamm_lib::application::addons::optionals::SaveOptionals;
use pamm_lib::application::repo::client::ClientRepoHandle;
use std::env::current_dir;

pub async fn toggle_optionals_command(args: ToggleOptionalsArgs) -> anyhow::Result<()> {
    let handle = ClientRepoHandle::open(&current_dir()?).await?;

    let mut optionals = handle.get_optionals(&args.name).await?;
    optionals.sort_by_key(|a| a.name.to_lowercase());

    let selection = dialoguer::MultiSelect::new()
        .with_prompt("What optionals to enable?")
        .items(
            optionals
                .iter()
                .map(|a| <String as AsRef<str>>::as_ref(&a.name)),
        )
        .defaults(&optionals.iter().map(|e| e.enabled).collect::<Vec<_>>())
        .interact()?;

    optionals.iter_mut().enumerate().for_each(|(i, e)| {
        e.enabled = selection.contains(&i);
    });

    handle.save_optionals(&args.name, &optionals).await
}
