use crate::{app_state::AppState, config::Config, hn_client::Client, mailer::Mailer};
use anyhow::{Context as _, Result};
use std::{sync::Arc, time::Duration};
use tokio::{sync::Mutex, task::JoinHandle, time::interval};

pub(crate) struct Scraper;

impl Scraper {
    pub(crate) fn spawn(config: &Config, state: Arc<Mutex<AppState>>) -> Result<JoinHandle<()>> {
        let mut delay = interval(Duration::from_secs(config.poll_interval()));
        let client = Client::new().context("failed to create HTTP client")?;
        let mailer = Mailer::new(config).context("failed to create Mailer")?;

        let handle = tokio::task::spawn(async move {
            loop {
                delay.tick().await;
                if let Err(err) = Self::tick(&client, &mailer, &state).await {
                    log::error!("{err:?}");
                };
            }
        });
        Ok(handle)
    }

    async fn tick(client: &Client, mailer: &Mailer, state: &Arc<Mutex<AppState>>) -> Result<()> {
        let (root, items) = client.fetch().await?;

        let mut state = state.lock().await;
        let Some(diff) = state.push_and_return_diff(root, items) else {
            return Ok(());
        };
        mailer.send(diff).await?;
        Ok(())
    }
}
