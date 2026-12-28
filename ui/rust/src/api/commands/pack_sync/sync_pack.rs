use crate::api::commands::pack_sync::cancellation::{DownloadCancelToken, DownloadOutcome};
use crate::api::commands::pack_sync::get_diff::OpaqueDiff;
use crate::api::commands::pack_sync::index_pack::index_pack;
use crate::api::progress_reporting::DartProgressReporter;
use pamm_lib::application::repo::client::ClientRepoHandle;
use pamm_lib::infrastructure::progress::progress_reporter::ProgressReporter;
use std::path::Path;

#[err_wrap]
pub async fn sync_pack(
    pack_name: String,
    repo_path: String,
    dart_progress_reporter: DartProgressReporter,
    diff: OpaqueDiff,
    cancel_token: &DownloadCancelToken,
) -> anyhow::Result<DownloadOutcome> {
    let diff = diff.0;

    if !diff.has_changes() {
        return Ok(DownloadOutcome::Completed);
    }

    let repo_dir = Path::new(&repo_path);

    let handle = ClientRepoHandle::open(repo_dir).await?;

    // Cancelling drops the download future, which stops every in-flight
    // request and closes its files at the next await point.
    let applied = cancel_token
        .token()
        .run_until_cancelled(handle.apply_pack_diff(
            &pack_name,
            dart_progress_reporter.clone(),
            diff,
        ))
        .await;

    let outcome = match applied {
        Some(result) => {
            result?;
            index_pack(&handle, &pack_name, dart_progress_reporter.clone()).await?;
            DownloadOutcome::Completed
        }
        None => {
            dart_progress_reporter.report_message("Download cancelled");
            DownloadOutcome::Cancelled
        }
    };

    dart_progress_reporter.finish();

    Ok(outcome)
}
