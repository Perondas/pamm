use pamm_lib::application::repo::client::ClientRepoHandle;
use pamm_lib::infrastructure::fs::pack::index_generator::IndexGenerator;
use pamm_lib::infrastructure::progress::progress_reporter::ProgressReporter;

/// Indexes a pack after a sync, so the local indexes match the files on disk.
pub async fn index_pack(
    repo_handle: &ClientRepoHandle,
    pack_name: &str,
    progress_reporter: impl ProgressReporter,
) -> anyhow::Result<()> {
    IndexGenerator::from_handle(repo_handle, pack_name, progress_reporter)
        .await?
        .index_addons()
        .await?
        .write_checksum_index_to_fs(&repo_handle.repo_path)
        .await
}
