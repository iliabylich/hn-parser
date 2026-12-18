use std::sync::Arc;

use crate::{
    app_state::AppState, config::Config, highlighter::Highlighter, scraper::Scraper, web::Web,
};
use anyhow::Result;
use tokio::sync::Mutex;

mod app_error;
mod app_state;
mod config;
mod highlighter;
mod hn_client;
mod mailer;
mod scraper;
mod templates;
mod views;
mod web;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    env_logger::init();

    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| anyhow::anyhow!("failed to install rustls crypto provider"))?;

    let config = Config::read()?;
    log::info!("Running with config {config:?}");

    let highlighter = Highlighter::new(&config)?;
    let state = Arc::new(Mutex::new(AppState::new(highlighter)));

    let scraper = Scraper::spawn(&config, Arc::clone(&state))?;

    let web = Web::spawn(&config, Arc::clone(&state)).await?;

    tokio::try_join!(scraper, web)?;

    Ok(())
}
