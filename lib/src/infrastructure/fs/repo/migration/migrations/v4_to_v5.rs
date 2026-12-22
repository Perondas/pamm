use crate::domain::pack::pack_config::PackConfig;
use crate::domain::repo::repo_config::RepoConfig;
use crate::domain::repo::repo_user_settings::RepoUserSettings;
use crate::infrastructure::fs::files::file_names::fixed_file::FixedFile;
use anyhow::{Context, bail};
use log::{info, warn};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Migrates the repo from v4 to v5.
/// A pack's `"enabled_cdlc"` value changes from a single CDLC or `null` to an array.
pub fn migrate_v4_to_v5(repo_path: &Path, repo_config: &RepoConfig) -> anyhow::Result<()> {
    info!(
        "Starting migration from v4 to v5 for repo: {}",
        repo_config.name
    );

    let mut packs = repo_config.packs.iter().cloned().collect::<Vec<_>>();
    packs.extend(read_local_packs(repo_path)?);

    for pack in packs {
        let config_path = repo_path.join(&pack).join(PackConfig::file_name());

        if !config_path.is_file() {
            warn!(
                "Pack config for {} not found at {:?}, skipping",
                pack, config_path
            );
            continue;
        }

        migrate_pack_config(&config_path)
            .with_context(|| format!("migrating pack config of {}", pack))?;
    }

    info!(
        "Migration from v4 to v5 completed successfully for repo: {}",
        repo_config.name
    );

    Ok(())
}

/// Local packs live only in a client's `user.repo.settings.json`.
fn read_local_packs(repo_path: &Path) -> anyhow::Result<Vec<String>> {
    let settings_path = repo_path.join(RepoUserSettings::file_name());

    if !settings_path.is_file() {
        return Ok(Vec::new());
    }

    let settings: RepoUserSettings = serde_json::from_str(&fs::read_to_string(&settings_path)?)
        .with_context(|| format!("reading {:?}", settings_path))?;

    Ok(settings.local_packs)
}

fn migrate_pack_config(config_path: &Path) -> anyhow::Result<()> {
    let mut value: Value = serde_json::from_str(&fs::read_to_string(config_path)?)?;
    let object = value
        .as_object_mut()
        .context("pack config is not a JSON object")?;

    match object.remove("enabled_cdlc") {
        None | Some(Value::Null) => {
            object.insert("enabled_cdlc".to_string(), Value::Array(Vec::new()));
        }
        Some(Value::String(cdlc)) => {
            object.insert(
                "enabled_cdlc".to_string(),
                Value::Array(vec![Value::String(cdlc)]),
            );
        }
        Some(Value::Array(cdlcs)) => {
            object.insert("enabled_cdlc".to_string(), Value::Array(cdlcs));
        }
        Some(other) => bail!("unexpected value for enabled_cdlc: {}", other),
    }

    let config: PackConfig = serde_json::from_value(value)?;
    fs::write(config_path, serde_json::to_string_pretty(&config)?)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::test::test_utils::TestTempDir;
    use std::collections::HashSet;

    fn write_pack_config(repo_path: &Path, pack: &str, enabled_cdlc: &str) {
        fs::create_dir_all(repo_path.join(pack)).unwrap();
        fs::write(
            repo_path.join(pack).join("pack.config.json"),
            format!(
                r#"{{
  "name": "{pack}",
  "description": "desc",
  "client_params": [],
  "parents": [],
  "addons": {{}},
  "customization": null,
  "enabled_cdlc": {enabled_cdlc}
}}"#
            ),
        )
        .unwrap();
    }

    fn read_enabled_cdlc(repo_path: &Path, pack: &str) -> Vec<crate::domain::cdlc::Cdlc> {
        let content = fs::read_to_string(repo_path.join(pack).join("pack.config.json")).unwrap();
        let config: PackConfig = serde_json::from_str(&content).unwrap();
        config.enabled_cdlc
    }

    fn repo_config(packs: &[&str]) -> RepoConfig {
        RepoConfig::new(
            "repo".to_string(),
            "desc".to_string(),
            packs.iter().map(|p| p.to_string()).collect::<HashSet<_>>(),
        )
    }

    #[test]
    fn converts_null_and_single_cdlc_to_arrays() {
        let tmp = TestTempDir::new("pamm_migrate_v4_to_v5_cdlc");
        let repo_path = tmp.path();
        write_pack_config(repo_path, "none", "null");
        write_pack_config(repo_path, "mission", r#""GlobalMobilization""#);

        migrate_v4_to_v5(repo_path, &repo_config(&["none", "mission"])).unwrap();

        assert!(read_enabled_cdlc(repo_path, "none").is_empty());
        assert_eq!(
            read_enabled_cdlc(repo_path, "mission"),
            vec![crate::domain::cdlc::Cdlc::GlobalMobilization]
        );
        let content = fs::read_to_string(repo_path.join("mission/pack.config.json")).unwrap();
        let value: Value = serde_json::from_str(&content).unwrap();
        assert!(value["enabled_cdlc"].is_array());
    }

    #[test]
    fn keeps_existing_array_and_is_idempotent() {
        let tmp = TestTempDir::new("pamm_migrate_v4_to_v5_idempotent");
        let repo_path = tmp.path();
        write_pack_config(
            repo_path,
            "mission",
            r#"["GlobalMobilization", "WesternSahara"]"#,
        );

        migrate_v4_to_v5(repo_path, &repo_config(&["mission"])).unwrap();
        migrate_v4_to_v5(repo_path, &repo_config(&["mission"])).unwrap();

        assert_eq!(
            read_enabled_cdlc(repo_path, "mission"),
            vec![
                crate::domain::cdlc::Cdlc::GlobalMobilization,
                crate::domain::cdlc::Cdlc::WesternSahara
            ]
        );
    }

    #[test]
    fn migrates_local_packs() {
        let tmp = TestTempDir::new("pamm_migrate_v4_to_v5_local");
        let repo_path = tmp.path();
        write_pack_config(repo_path, "mission", r#""SogPrairieFire""#);

        let mut settings = RepoUserSettings::new(url::Url::parse("http://localhost/").unwrap());
        settings.local_packs.push("mission".to_string());
        fs::write(
            repo_path.join("user.repo.settings.json"),
            serde_json::to_string(&settings).unwrap(),
        )
        .unwrap();

        migrate_v4_to_v5(repo_path, &repo_config(&[])).unwrap();

        assert_eq!(
            read_enabled_cdlc(repo_path, "mission"),
            vec![crate::domain::cdlc::Cdlc::SogPrairieFire]
        );
    }
}
