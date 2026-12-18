use crate::{
    config::Config,
    hn_client::{Client, Item},
};
use anyhow::{Context as _, Result};
use std::time::Duration;
use tokio::{
    sync::mpsc::{Receiver, Sender},
    task::JoinHandle,
    time::{Interval, interval},
};

pub(crate) struct ScraperTask;

impl ScraperTask {
    pub(crate) fn spawn(config: &Config) -> (JoinHandle<()>, Receiver<(Item, Vec<Item>)>) {
        let (tx, rx) = tokio::sync::mpsc::channel(8);
        let delay = interval(Duration::from_secs(config.poll_interval()));
        let handle = tokio::spawn(async move { r#loop(tx, delay).await });
        (handle, rx)
    }
}

async fn r#loop(tx: Sender<(Item, Vec<Item>)>, mut delay: Interval) {
    let client = match Client::new() {
        Ok(client) => client,
        Err(err) => {
            log::error!("failed to create HTTP client: {err:?}");
            return;
        }
    };

    loop {
        delay.tick().await;
        if let Err(err) = fetch(&client, &tx).await {
            log::error!("{err:?}");
        }
    }
}

async fn fetch(client: &Client, tx: &Sender<(Item, Vec<Item>)>) -> Result<()> {
    let (root, items) = client.fetch().await?;
    tx.send((root, items)).await.context("channel is closed")?;
    Ok(())
}
