use crate::log_wrapper::LogWrapper;
use crate::progress_reporting::IndicatifProgressReporter;
use crate::utils::diff_to_string::{ToPrettyString, multi_pack_details_string};
use crate::utils::index_pack::index_pack;
use crate::utils::workshop::report_workshop_addons_not_found;
use dialoguer::theme::ColorfulTheme;
use pamm_cli_args::commands::sync_pack::SyncPackArgs;
use pamm_lib::application::pack::sync::config_sync_interactor::ConfigSyncInteractor;
use pamm_lib::application::repo::client::ClientRepoHandle;
use std::env::current_dir;

pub async fn sync_pack_command(args: SyncPackArgs, log_wrapper: LogWrapper) -> anyhow::Result<()> {
    let mut repo_handle = ClientRepoHandle::open(&current_dir()?).await?;

    let progress_reporter = if args.silent {
        IndicatifProgressReporter::disabled(log_wrapper)
    } else {
        IndicatifProgressReporter::new(log_wrapper)
    };

    if repo_handle.is_local_pack(&args.name) {
        println!("Syncing local pack '{}'", args.name);
        repo_handle
            .sync_local_pack(&args.name, &progress_reporter)
            .await?;
        return report_workshop_addons_not_found(&repo_handle, &args.name, args.yes).await;
    }

    if args.yes {
        println!("Skipping confirmation prompts.");
    }

    repo_handle.sync_repo_config(&DialogerInteractor).await?;

    let diffs = repo_handle
        .get_pack_and_parents_diffs(&args.name, progress_reporter.clone(), args.force_refresh)
        .await?;

    if diffs.iter().all(|d| !d.has_changes()) {
        println!("No changes found.");
        return report_workshop_addons_not_found(&repo_handle, &args.name, args.yes).await;
    }

    println!("{}", diffs.to_pretty_string());

    let confirmed = args.yes
        || loop {
            let selection = dialoguer::Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Do you want to download these changes?")
                .items(["Yes", "No", "Show details"])
                .default(1)
                .interact()?;

            match selection {
                0 => break true,
                1 => break false,
                2 => println!("{}", multi_pack_details_string(&diffs)),
                _ => unreachable!(),
            }
        };

    if !confirmed {
        println!("Aborting sync.");
        return Ok(());
    }

    let changed_packs: Vec<String> = diffs
        .iter()
        .filter(|d| d.has_changes())
        .map(|d| d.get_pack_name().to_string())
        .collect();

    repo_handle
        .apply_pack_and_parents_diffs(progress_reporter.clone(), diffs)
        .await?;

    for pack_name in &changed_packs {
        index_pack(&repo_handle, pack_name, progress_reporter.clone()).await?;
    }

    println!("Pack synchronized successfully.");

    report_workshop_addons_not_found(&repo_handle, &args.name, args.yes).await
}

pub(super) struct DialogerInteractor;

impl ConfigSyncInteractor for DialogerInteractor {
    fn confirm_pack_removal(&self, pack_name: &str) -> anyhow::Result<bool> {
        let outcome = dialoguer::Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt(format!(
                "Pack '{}' has been removed from remote repository. Do you want to remove all local files as well?",
                pack_name
            ))
            .default(false)
            .interact()?;
        Ok(outcome)
    }

    fn notify_pack_added(&self, pack_name: &str) -> anyhow::Result<()> {
        println!("Pack '{}' has been added to repository.", pack_name);
        Ok(())
    }
}
