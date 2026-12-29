use crate::platform::steam::ARMA_APP_ID;
use anyhow::anyhow;
use log::{debug, trace};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::time::Duration;
use steamworks::{Client, PublishedFileId, SteamError};
use tokio::time::sleep;

static CLIENT: tokio::sync::Mutex<Option<Client>> = tokio::sync::Mutex::const_new(None);

pub async fn subscribe_to_item(id: u64) -> anyhow::Result<()> {
    let mut client = CLIENT.lock().await;

    debug!("Subscribing to item: {}", id);

    if client.is_none() {
        trace!("Init new steam client");

        // Only init once. If this fails we don't fill the mutex with a broken one.
        // This does mean that if a client fails after we initialized it, we can never get back to
        // a good state
        let new = Client::init_app(ARMA_APP_ID)?;
        client.replace(new);

        trace!("Init new steam client success");
    }

    let client = client.as_ref().unwrap();

    let callback = Callback::default();
    let c = callback.clone();

    client
        .ugc()
        .subscribe_item(PublishedFileId::from(id), move |res| c.supply(res));

    let c = client.clone();

    let handle = tokio::spawn(async move {
        let mut count = 0;
        while count < 10 {
            c.run_callbacks();
            sleep(Duration::from_millis(100)).await;
            count += 1;
        }

        trace!("Finishing timeout loop");
    });

    tokio::select! {
        _ = handle => {
            Err(anyhow!("Subscription timed out"))
        },
        v = callback => {
            match v {
                Ok(_) => Ok(()),
                Err(e) => Err(anyhow!("Subscription failed with error: {}", e)),
            }
        }
    }
}

type Res = Result<(), SteamError>;

#[derive(Clone, Default)]
struct Callback {
    state: Arc<Mutex<(Option<Waker>, Option<Res>)>>,
}

impl Callback {
    fn supply(&self, response: Result<(), SteamError>) {
        trace!("Got Steam response: {:?}", response);

        let mut state = self.state.lock().unwrap();

        state.1.replace(response);

        if let Some(waker) = &state.0 {
            waker.wake_by_ref();
        }
    }
}

impl Future for Callback {
    type Output = Result<(), SteamError>;

    fn poll(self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> Poll<Self::Output> {
        let mut state = self.state.lock().unwrap();

        if state.1.is_some() {
            Poll::Ready(state.1.take().unwrap())
        } else {
            state.0.replace(cx.waker().clone());
            Poll::Pending
        }
    }
}
