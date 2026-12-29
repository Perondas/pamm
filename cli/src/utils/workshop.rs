use anyhow::{Context, anyhow};
use log::error;
use pamm_lib::application::addons::workshop::LocateWorkshopAddons;
use pamm_lib::application::repo::client::ClientRepoHandle;
use pamm_lib::platform::steam::workshop::subscribe_to_item;
use std::time::Duration;
use tokio::time::sleep;

/// Points the user at the workshop addons the pack needs but that cannot be
/// found, as those are not synced by pamm but subscribed to on Steam.
pub async fn report_workshop_addons_not_found(
    handle: &ClientRepoHandle,
    pack_name: &str,
    yes: bool,
) -> anyhow::Result<()> {
    let not_found = handle.workshop_addons_not_found(pack_name).await?;

    if not_found.is_empty() {
        return Ok(());
    }

    println!("\nThe following workshop addons were not found:");

    for addon in &not_found {
        if let Some(url) = addon.workshop_url() {
            println!("  {}: {}", addon.name, url);
        }
    }

    let should_try = yes
        || dialoguer::Confirm::new()
            .with_prompt("Do you want to try subscribing to these addons on Steam?")
            .default(false)
            .interact()?;

    if should_try {
        for addon in &not_found {
            if let Some(id) = addon.workshop_id() {
                println!("Subscribing to {}...", id);
                subscribe_to_item(id)
                    .await
                    .context(anyhow!("Failed to subscribe to {}", addon.name))?;
                sleep(Duration::from_millis(100)).await;
            } else {
                error!(
                    "Addon {} does not have a workshop ID, cannot subscribe.",
                    addon.name
                );
            }
        }
    } else {
        println!("You can subscribe to these addons manually on Steam.");
    }

    Ok(())
}
