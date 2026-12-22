use crate::commands::input::from_cli_input::FromCliInputWithContext;
use anyhow::Result;
use dialoguer::theme::ColorfulTheme;
use pamm_lib::domain::cdlc::Cdlc;
use pamm_lib::domain::pack::pack_config::PackConfig;
use pamm_lib::infrastructure::fs::files::file_names::fixed_file::FixedFile;
use std::path::PathBuf;
use strum::IntoEnumIterator;

impl FromCliInputWithContext for PackConfig {
    fn from_cli_input(existing_packs: &[&str]) -> Result<Self> {
        let name = dialoguer::Input::<String>::with_theme(&ColorfulTheme::default())
            .with_prompt("Pack Name")
            .allow_empty(true)
            .validate_with(|_input: &String| -> Result<(), &str> {
                let path = PackConfig::file_name();
                if PathBuf::from(path).exists() {
                    Err("A folder or file with this name already exists")
                } else {
                    Ok(())
                }
            })
            .interact_text()?;

        let description = dialoguer::Input::<String>::with_theme(&ColorfulTheme::default())
            .with_prompt("Description")
            .allow_empty(true)
            .interact_text()?;

        let client_params = dialoguer::Input::<String>::with_theme(&ColorfulTheme::default())
            .with_prompt("Client Prams")
            .default("-noSplash -skipIntro".to_string())
            .allow_empty(true)
            .interact_text()?
            .split(" ")
            .map(|s| s.to_string())
            .collect();

        let mut parents = Vec::new();

        if !existing_packs.is_empty() {
            parents = dialoguer::MultiSelect::new()
                .with_prompt("Select Parent Pack (if any) ESC to skip")
                .items(existing_packs)
                .interact_opt()?
                .unwrap_or_default()
                .into_iter()
                .map(|i| existing_packs[i].to_string())
                .collect();
        }

        let cdlcs = Cdlc::iter().collect::<Vec<_>>();

        let cdlc = dialoguer::MultiSelect::new()
            .with_prompt("Select enabled CDLC (if any) ESC to skip")
            .items(cdlcs.iter().map(Cdlc::name))
            .interact_opt()?
            .map(|i| i.iter().map(|&index| cdlcs[index]).collect())
            .unwrap_or_default();

        let visible = dialoguer::Confirm::new()
            .with_prompt("Should this pack be visible to regular users?")
            .default(true)
            .interact()?;

        Ok(PackConfig::new(
            name,
            description,
            client_params,
            parents,
            cdlc,
            visible,
        ))
    }
}
