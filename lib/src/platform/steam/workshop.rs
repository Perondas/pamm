use crate::platform::steam::ARMA_APP_ID;
use steamworks::{Client, PublishedFileId};

pub(crate) async fn subscribe_to_item(id: u64) -> anyhow::Result<()> {
    let client = Client::init_app(ARMA_APP_ID)?;

    client
        .ugc()
        .subscribe_item(PublishedFileId::from(id), move |_| {
            // This callback seems to be broken. https://github.com/Noxime/steamworks-rs/issues/372
            // Once this issue is resolved, we should supply a future that resolves when the callback is called
        });

    // Just hoping and praying that everything worked
    Ok(())
}
