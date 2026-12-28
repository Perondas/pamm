use flutter_rust_bridge::frb;
use tokio_util::sync::CancellationToken;

/// Handed to a download so the Dart side can stop it.
#[frb(opaque)]
pub struct DownloadCancelToken(CancellationToken);

impl DownloadCancelToken {
    #[frb(sync)]
    pub fn cancel(&self) {
        self.0.cancel();
    }

    #[frb(ignore)]
    pub(crate) fn token(&self) -> CancellationToken {
        self.0.clone()
    }
}

#[frb(sync)]
pub fn create_download_cancel_token() -> DownloadCancelToken {
    DownloadCancelToken(CancellationToken::new())
}

pub enum DownloadOutcome {
    Completed,
    Cancelled,
}
