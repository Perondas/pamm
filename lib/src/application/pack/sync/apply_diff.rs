use crate::application::pack::read::get_pack::GetPack;
use crate::application::repo::client::ClientRepoHandle;
use crate::domain::pack::pack_diff::PackDiff;
use crate::infrastructure::progress::progress_reporter::ProgressReporter;
use anyhow::ensure;

impl ClientRepoHandle {
    pub async fn apply_pack_diff(
        &self,
        pack_name: &str,
        progress_reporter: impl ProgressReporter,
        diff: PackDiff,
    ) -> anyhow::Result<()> {
        ensure!(
            diff.target_index.pack_name == pack_name,
            "Diff pack name '{}' does not match target pack name '{}'",
            diff.target_index.pack_name,
            pack_name
        );

        let (config, _) = self.get_pack_with_settings(pack_name).await?;

        let diff_applier = config.diff_applier(self, self.get_remote_url(), progress_reporter);

        let target_index = diff.target_index.clone();

        diff_applier.apply(diff).await?;

        // Only written once everything is applied. Until then the index keeps
        // describing the old files, so a pack whose sync failed or was
        // cancelled is still reported as out of date.
        target_index
            .write_checksum_index_to_fs(&self.repo_path)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::index::checksum_index::ChecksumIndex;
    use crate::domain::pack::pack_diff::diff_packs;
    use crate::domain::pack::pack_index::PackIndex;
    use crate::infrastructure::fs::files::fs_readable::KnownFSReadable;
    use crate::infrastructure::fs::pack::index_generator::IndexGenerator;
    use crate::infrastructure::progress::progress_reporter::NoopProgressReporter;
    use crate::support::test::repo_builder::default_client_repo;
    use crate::support::test::test_utils::TestTempDir;
    use std::fs;
    use std::path::PathBuf;

    struct Fixture {
        _tmp: TestTempDir,
        repo_path: PathBuf,
        handle: ClientRepoHandle,
        diff: PackDiff,
        old_checksum: Vec<u8>,
        target_checksum: Vec<u8>,
    }

    impl Fixture {
        /// An indexed client repo, and a diff deleting `old.txt` from it.
        /// Deleting needs no remote, so neither do these tests.
        async fn new(key: &str) -> Self {
            let tmp = TestTempDir::new(key);
            let target = default_client_repo(tmp.path())
                .repo_name("target")
                .pack_file("core", "addons/@addon/keep.txt", b"keep")
                .build()
                .await
                .unwrap();
            let repo = default_client_repo(tmp.path())
                .pack_file("core", "addons/@addon/keep.txt", b"keep")
                .pack_file("core", "addons/@addon/old.txt", b"old")
                .build()
                .await
                .unwrap();
            let repo_path = repo.repo_path().to_path_buf();

            let target_handle = ClientRepoHandle::open(target.repo_path()).await.unwrap();
            let handle = ClientRepoHandle::open(&repo_path).await.unwrap();

            let old = index(&handle).await;
            let target = index(&target_handle).await;
            old.write_checksum_index_to_fs(&repo_path).await.unwrap();

            Self {
                _tmp: tmp,
                repo_path,
                handle,
                old_checksum: old.addons[0].checksum.clone(),
                target_checksum: target.addons[0].checksum.clone(),
                diff: diff_packs(old, target).unwrap(),
            }
        }

        fn old_file(&self) -> PathBuf {
            self.repo_path.join("core/addons/@addon/old.txt")
        }
    }

    async fn index(handle: &ClientRepoHandle) -> PackIndex {
        IndexGenerator::from_handle(handle, "core", NoopProgressReporter)
            .await
            .unwrap()
            .index_addons()
            .await
            .unwrap()
    }

    async fn stored_checksum(repo_path: &std::path::Path) -> Vec<u8> {
        ChecksumIndex::read_from_known(repo_path.join("core/indexes"))
            .await
            .unwrap()
            .checksums["@addon"]
            .clone()
    }

    #[tokio::test]
    async fn a_successful_apply_stores_the_target_checksums() {
        let fx = Fixture::new("pamm_apply_diff_success").await;
        let old_file = fx.old_file();

        fx.handle
            .apply_pack_diff("core", NoopProgressReporter, fx.diff)
            .await
            .unwrap();

        assert!(!old_file.exists());
        assert_eq!(stored_checksum(&fx.repo_path).await, fx.target_checksum);
    }

    #[tokio::test]
    async fn a_failed_apply_keeps_the_old_checksums() {
        let fx = Fixture::new("pamm_apply_diff_failure").await;

        // Makes the deletion fail.
        fs::remove_file(fx.old_file()).unwrap();

        fx.handle
            .apply_pack_diff("core", NoopProgressReporter, fx.diff)
            .await
            .unwrap_err();

        assert_eq!(stored_checksum(&fx.repo_path).await, fx.old_checksum);
    }
}
