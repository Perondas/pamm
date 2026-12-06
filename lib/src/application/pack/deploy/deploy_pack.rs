use crate::application::addons::active::GetActiveAddons;
use crate::application::pack::read::get_pack::GetPack;
use crate::application::pack::read::get_repo_info::GetRepoInfo;
use crate::application::repo::server::ServerRepoHandle;
use crate::application::repo::server::missions::ResolveMissions;
use crate::infrastructure::fs::files::util::path_checks::is_file;
use crate::infrastructure::fs::files::util::symlink::create_or_recreate_symlink;
use crate::support::collect_packs::collect_all_addons;
use anyhow::{Context, anyhow, ensure};
use log::{debug, warn};
use run_script::ScriptOptions;
use std::ffi::OsStr;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use tokio::fs;

impl ServerRepoHandle {
    pub async fn deploy_pack(&self, pack_name: &str) -> anyhow::Result<()> {
        let server_dir = self.server_config.server_dir.as_ref().ok_or(anyhow!(
            "Server directory is not set in the server configuration.",
        ))?;

        let pamm_dir = server_dir.join("pamm");

        fs::create_dir_all(&pamm_dir)
            .await
            .context(anyhow!("Failed to create directory at {:?}", pamm_dir))?;

        let symlink_path = pamm_dir.join(&self.get_config().name);
        create_or_recreate_symlink(self.get_repo_path(), &symlink_path).context(anyhow!(
            "Failed to create symlink for server from {:?} to {:?}",
            self.get_repo_path(),
            symlink_path
        ))?;

        debug!(
            "Created symlink for server from {:?} to {:?}",
            self.get_repo_path(),
            symlink_path
        );

        // We still need the optionals keys
        let addons_including_optionals = collect_all_addons(self, pack_name)
            .await?
            .into_iter()
            .map(|addon| addon.repo_rel_path())
            .map(|rel| self.get_repo_path().join(rel))
            .collect::<Vec<_>>();

        let mut keys = Vec::new();
        for addon in &addons_including_optionals {
            keys.extend(get_path_to_keys(addon).await?);
        }

        self.symlink_keys(keys.into_iter(), server_dir).await?;

        debug!(
            "Symlinked keys for pack '{}' to server directory at {:?}",
            pack_name, server_dir
        );

        // The server has every addon in the repo, workshop addons included.
        let resolved_addons = self
            .get_active_addons(pack_name, false)
            .await?
            .iter()
            .map(|addon| addon.repo_rel_path())
            .collect::<Vec<_>>();

        debug!(
            "Resolved addons for pack '{}': {:?}",
            pack_name, resolved_addons
        );

        let mut addon_paths = resolved_addons
            .iter()
            .map(|rel| {
                let p = Path::new("pamm").join(&self.get_config().name).join(rel);
                p.to_str()
                    .map(|s| s.to_string())
                    .context(anyhow!("Failed to convert path to string: {:?}", p))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;

        if let Some(cdlc) = self.get_pack(pack_name).await?.enabled_cdlc {
            addon_paths.push(cdlc.short_form().to_string());
        }

        let mod_launch_param = format!("\"-mod={}\"", addon_paths.join(";"));

        debug!(
            "Deploying pack '{}' with mod launch parameter: {}",
            pack_name, mod_launch_param
        );

        self.symlink_missions(pack_name, server_dir).await?;

        self.process_script_templates(pack_name, &mod_launch_param)
            .await?;

        for script in &self.server_config.post_deploy_commands {
            debug!(
                "Executing post-deploy script for pack '{}': {:?}",
                pack_name, script
            );

            let exit_status = run_post_deploy_script(script.clone()).await?;

            ensure!(
                exit_status.success(),
                "Post-deploy script {:?} failed with {}",
                script,
                exit_status
            );

            debug!(
                "Post-deploy script for pack '{}' finished successfully: {:?}",
                pack_name, script
            );
        }

        Ok(())
    }

    // Creates symlinks to the keys in the server folder
    async fn symlink_keys(
        &self,
        keys: impl Iterator<Item = PathBuf>,
        server_path: &Path,
    ) -> anyhow::Result<()> {
        let key_dir = server_path.join("keys");

        // First remove all our existing symlinks
        remove_symlinks_pointing_to(&key_dir, self.get_repo_path()).await?;

        if !fs::try_exists(&key_dir).await? {
            return Err(anyhow!(
                "Keys directory does not exist at {:?}. Cannot create symlinks.",
                key_dir
            ));
        }

        for key in keys {
            debug!(
                "Creating symlink for key at {:?} in server keys directory at {:?}",
                key, key_dir
            );

            let key_name = key.file_name().ok_or(anyhow!(
                "Failed to get file name for key at {:?}. Cannot create symlink.",
                key
            ))?;
            let dest_path = key_dir.join(key_name);

            create_or_recreate_symlink(&key, &dest_path)?;

            #[cfg(unix)]
            {
                std::os::unix::fs::lchown(
                    &dest_path,
                    self.server_config.file_owner_uid,
                    self.server_config.file_group_gid,
                )
                .context(anyhow!("Failed to change ownership for {:?}", key))?;
            }
        }

        Ok(())
    }

    async fn symlink_missions(&self, pack_name: &str, server_path: &Path) -> anyhow::Result<()> {
        let server_missions_folder = server_path.join("mpmissions");

        // First remove all exising symlinks that link to our repo
        remove_symlinks_pointing_to(&server_missions_folder, self.get_repo_path()).await?;

        // Now create new symlinks for all missions in the repo
        let missions = self.resolve_missions(pack_name).await?;

        for entry in missions {
            let dest_path = server_missions_folder.join(entry.file_name().unwrap_or_default());

            create_or_recreate_symlink(&entry, &dest_path)?;

            #[cfg(unix)]
            {
                std::os::unix::fs::lchown(
                    &dest_path,
                    self.server_config.file_owner_uid,
                    self.server_config.file_group_gid,
                )
                .context(anyhow!("Failed to change ownership for {:?}", dest_path))?;
            }
        }

        Ok(())
    }
}

/// Removes all symlinks in `work_dir` that start with `symlink_target`. Does not enter folders.
async fn remove_symlinks_pointing_to(
    work_dir: impl AsRef<Path> + Debug,
    symlink_target: impl AsRef<Path> + Debug,
) -> anyhow::Result<()> {
    let mut entries = fs::read_dir(work_dir.as_ref())
        .await
        .context(anyhow!("Failed to read {:?}", work_dir))?;

    while let Some(entry) = entries.next_entry().await? {
        if entry.file_type().await?.is_symlink() {
            let target = fs::read_link(entry.path())
                .await
                .context(anyhow!("Failed to read symlink at {:?}", entry.path()))?;

            if target.starts_with(symlink_target.as_ref()) {
                debug!(
                    "Removing existing symlink at {:?} that points to {:?}",
                    entry.path(),
                    target
                );

                #[cfg(windows)]
                if target.is_dir() {
                    fs::remove_dir(entry.path()).await.context(anyhow!(
                        "Failed to remove directory symlink at {:?}",
                        entry.path()
                    ))?;
                } else {
                    fs::remove_file(entry.path())
                        .await
                        .context(anyhow!("Failed to remove symlink at {:?}", entry.path()))?;
                }

                #[cfg(not(windows))]
                fs::remove_file(entry.path())
                    .await
                    .context(anyhow!("Failed to remove symlink at {:?}", entry.path()))?;
            }
        }
    }

    Ok(())
}

/// Runs a post-deploy script to completion. `run_script` only offers a blocking
/// wait, so the whole run happens on the blocking thread pool.
async fn run_post_deploy_script(script: String) -> anyhow::Result<std::process::ExitStatus> {
    tokio::task::spawn_blocking(move || {
        let options = ScriptOptions::new();

        let args = vec![];

        let mut child = run_script::spawn(&script, &args, &options)
            .context(anyhow!("Failed to spawn post-deploy script: {:?}", script))?;

        child.wait().context(anyhow!(
            "Failed to wait for post-deploy script to finish: {:?}",
            script
        ))
    })
    .await?
}

// Looks in the keys folder for any key and returns their paths.
//
// The returned paths are always absolute
async fn get_path_to_keys(addon_path: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(addon_path).await.context(anyhow!(
        "Failed to read addon directory at {:?}",
        addon_path
    ))?;

    let key_dirs = [OsStr::new("keys"), OsStr::new("key")];
    let mut found = Vec::new();

    while let Some(entry) = entries.next_entry().await? {
        if key_dirs.contains(
            &&*entry
                .path()
                .file_name()
                .unwrap_or_default()
                .to_ascii_lowercase(),
        ) {
            found.push(entry.path());
        }
    }

    let mut keys = Vec::new();

    for keys_dir in found {
        if !fs::try_exists(&keys_dir).await? {
            warn!(
                "Keys directory does not exist at {:?}. Returning empty list.",
                keys_dir
            );
            return Ok(vec![]);
        }

        let mut files = fs::read_dir(&keys_dir)
            .await
            .context(anyhow!("Failed to read keys directory at {:?}", keys_dir))?;

        while let Some(entry) = files.next_entry().await? {
            let path = entry.path();
            if is_file(&path).await && path.extension().is_some_and(|ext| ext == "bikey") {
                keys.push(path.canonicalize()?);
            }
        }
    }

    if keys.is_empty() {
        warn!("No .bikey files found for addon at {:?}.", addon_path);
    }

    debug!(
        "Found {} .bikey files in keys for addon {:?}: {:?}",
        keys.len(),
        addon_path,
        keys
    );

    Ok(keys)
}

#[cfg(test)]
mod tests {
    use crate::application::repo::server::ServerRepoHandle;
    use crate::domain::addon::AddonSettings;
    use crate::domain::pack::pack_config::PackConfig;
    use crate::support::test::repo_builder::TestServerRepoBuilder;
    use crate::support::test::test_utils::TestTempDir;
    use anyhow::Context;
    use std::fs;
    use std::path::PathBuf;

    fn create_test_symlink(target: &std::path::Path, link: &std::path::Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, link).unwrap();

        #[cfg(windows)]
        if target.is_dir() {
            std::os::windows::fs::symlink_dir(target, link).unwrap();
        } else {
            std::os::windows::fs::symlink_file(target, link).unwrap();
        }
    }

    struct Fixture {
        _tmp: TestTempDir,
        server: ServerRepoHandle,
        server_dir: PathBuf,
        repo_path: PathBuf,
    }

    impl Fixture {
        async fn new(key: &str) -> Self {
            let tmp = TestTempDir::new(key);
            let server_dir = tmp.path().join("server");
            fs::create_dir_all(&server_dir).unwrap();
            fs::create_dir_all(server_dir.join("keys")).unwrap();
            fs::create_dir_all(server_dir.join("mpmissions")).unwrap();

            let mut pack = PackConfig::new(
                "core".to_string(),
                "core pack".to_string(),
                vec![],
                vec![],
                None,
            );
            pack.addons.insert(
                "@addon1".to_string(),
                AddonSettings {
                    is_optional: false,
                    ..Default::default()
                },
            );
            let fixture = TestServerRepoBuilder::new(tmp.path())
                .repo_name("repo")
                .description("desc")
                .pack(pack)
                .pack_file("core", "addons/@addon1/.keep", b"".as_slice())
                .build()
                .await
                .unwrap();
            let repo_path = fixture.repo_path().to_path_buf();
            let mut server = ServerRepoHandle::open(&repo_path).await.unwrap();

            server.server_config.server_dir = Some(server_dir.clone());

            Self {
                _tmp: tmp,
                server,
                server_dir,
                repo_path,
            }
        }

        // Absolute path to a file inside the fixture's server dir (which lives
        // under the system temp directory).
        fn script_path(&self, name: &str) -> PathBuf {
            self.server_dir.join(name)
        }

        // Absolute path to the `pamm/repo` symlink inside the fixture's server dir.
        fn pamm_symlink(&self) -> PathBuf {
            self.server_dir.join("pamm").join("repo")
        }
    }

    #[tokio::test]
    async fn deploy_pack_writes_template_and_runs_post_deploy_commands() {
        let mut fx = Fixture::new("pamm_deploy_pack_writes_template_and_runs_commands").await;

        let template_path = fx.script_path("deploy-template.txt");
        fs::write(
            &template_path,
            "start {DEPLOYED_PACK}::{MOD_LAUNCH_PARAM} end",
        )
        .unwrap();

        let command_log = fx.script_path("post-deploy.log");
        let command_1 = format!("echo first > \"{}\"", command_log.display());
        let command_2 = format!("echo second >> \"{}\"", command_log.display());

        fx.server.server_config.script_templates.insert(
            template_path.clone(),
            fs::read_to_string(&template_path).unwrap(),
        );
        fx.server
            .server_config
            .post_deploy_commands
            .extend([command_1, command_2]);

        fx.server
            .deploy_pack("core")
            .await
            .context("Failed to deploy pack")
            .unwrap();

        let expected_mod_param = format!(
            "\"-mod={}\"",
            PathBuf::new()
                .join("pamm")
                .join("repo")
                .join("core")
                .join("addons")
                .join("@addon1")
                .to_string_lossy()
        );

        assert!(fx.server_dir.join("pamm").is_dir());
        assert!(fx.pamm_symlink().exists());
        assert!(
            fs::symlink_metadata(fx.pamm_symlink())
                .unwrap()
                .file_type()
                .is_symlink()
        );

        assert_eq!(
            fs::read_to_string(&template_path).unwrap(),
            format!("start core::{} end", expected_mod_param)
        );

        let log_contents = fs::read_to_string(&command_log).unwrap();
        assert_eq!(
            log_contents.lines().map(str::trim_end).collect::<Vec<_>>(),
            vec!["first", "second"]
        );

        assert!(fx.repo_path.join("core/addons/@addon1").is_dir());
    }

    #[tokio::test]
    async fn deploy_pack_skips_templates_without_placeholder() {
        let mut fx = Fixture::new("pamm_deploy_pack_skips_templates_without_placeholder").await;

        let template_path = fx.script_path("deploy-template.txt");
        fs::write(&template_path, "unchanged template").unwrap();
        fx.server.server_config.script_templates.insert(
            template_path.clone(),
            fs::read_to_string(&template_path).unwrap(),
        );

        fx.server.deploy_pack("core").await.unwrap();

        assert_eq!(
            fs::read_to_string(&template_path).unwrap(),
            "unchanged template"
        );
    }

    #[tokio::test]
    async fn get_path_to_keys_finds_key_folders_case_insensitively() {
        let tmp = TestTempDir::new("pamm_get_path_to_keys_finds_key_folders");
        let addon_dir = tmp.path().join("@addon");
        let key_dir = addon_dir.join("KEY");
        let keys_dir = addon_dir.join("KeYs");
        fs::create_dir_all(&key_dir).unwrap();
        fs::create_dir_all(&keys_dir).unwrap();

        let single_key = key_dir.join("single.bikey");
        let multi_key = keys_dir.join("multiple.bikey");
        fs::write(&single_key, b"single").unwrap();
        fs::write(&multi_key, b"multiple").unwrap();
        fs::write(key_dir.join("ignored.txt"), b"ignored").unwrap();

        let keys = super::get_path_to_keys(&addon_dir).await.unwrap();

        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&single_key.canonicalize().unwrap()));
        assert!(keys.contains(&multi_key.canonicalize().unwrap()));
    }

    #[tokio::test]
    async fn remove_symlinks_only_removes_links_pointing_to_target() {
        let tmp = TestTempDir::new("pamm_remove_symlinks_only_removes_matching_links");
        let work_dir = tmp.path().join("work");
        let repo_dir = tmp.path().join("repo");
        let external_dir = tmp.path().join("external");
        fs::create_dir_all(&work_dir).unwrap();
        fs::create_dir_all(&repo_dir).unwrap();
        fs::create_dir_all(&external_dir).unwrap();

        let repo_link = work_dir.join("repo-link");
        let external_link = work_dir.join("external-link");
        create_test_symlink(&repo_dir, &repo_link);
        create_test_symlink(&external_dir, &external_link);

        super::remove_symlinks_pointing_to(&work_dir, &repo_dir)
            .await
            .unwrap();

        assert!(!repo_link.exists());
        assert!(external_link.exists());
        assert_eq!(
            fs::read_link(&external_link)
                .unwrap()
                .canonicalize()
                .unwrap(),
            external_dir.canonicalize().unwrap()
        );
    }

    #[tokio::test]
    async fn deploy_pack_symlinks_key_from_absolute_addon_path() {
        let fx = Fixture::new("pamm_deploy_pack_symlinks_key_from_absolute_path").await;
        let addon_dir = fx.repo_path.join("core/addons/@addon1");
        let key_dir = addon_dir.join("key");
        fs::create_dir_all(&key_dir).unwrap();
        let bikey = key_dir.join("addon.bikey");
        fs::write(&bikey, b"test key").unwrap();

        fx.server.deploy_pack("core").await.unwrap();

        let deployed_key = fx.server_dir.join("keys").join("addon.bikey");
        assert!(deployed_key.exists());
        assert!(
            fs::symlink_metadata(&deployed_key)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            fs::read_link(&deployed_key)
                .unwrap()
                .canonicalize()
                .unwrap(),
            bikey.canonicalize().unwrap()
        );
    }

    #[tokio::test]
    async fn deploy_pack_requires_server_directory() {
        let tmp = TestTempDir::new("pamm_deploy_pack_requires_server_directory");
        let mut pack = PackConfig::new(
            "core".to_string(),
            "core pack".to_string(),
            vec![],
            vec![],
            None,
        );
        pack.addons.insert(
            "@addon1".to_string(),
            AddonSettings {
                is_optional: false,
                ..Default::default()
            },
        );
        let fixture = TestServerRepoBuilder::new(tmp.path())
            .repo_name("repo")
            .description("desc")
            .pack(pack)
            .pack_file("core", "addons/@addon1/.keep", b"".as_slice())
            .build()
            .await
            .unwrap();
        let server = ServerRepoHandle::open(fixture.repo_path()).await.unwrap();

        let err = server.deploy_pack("core").await.unwrap_err().to_string();
        assert!(
            err.contains("Server directory is not set"),
            "unexpected error: {}",
            err
        );
    }
}
