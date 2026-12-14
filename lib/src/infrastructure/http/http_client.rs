use anyhow::Context;
use log::{debug, trace};
use reqwest::{Client, RequestBuilder, Response};
use std::sync::LazyLock;
use url::Url;

/// One client for the whole process, so connections to the remote are pooled
/// and reused across the many small requests a sync makes.
static CLIENT: LazyLock<Client> = LazyLock::new(Client::new);

pub(crate) fn get(url: &Url) -> RequestBuilder {
    CLIENT.get(url.clone())
}

/// Sends the request, treating any non-success status as an error.
pub(crate) async fn send(request: RequestBuilder, url: &Url) -> anyhow::Result<Response> {
    debug!("Sending request to {}", url);
    trace!("Request: {:#?}", request);
    CLIENT
        .execute(request.build()?)
        .await
        .with_context(|| format!("Making request to {} failed", url))?
        .error_for_status()
        .with_context(|| format!("Request to {} failed", url))
}
