use std::sync::Arc;

use crate::{app_error::AppError, app_state::AppState, config::Config, views::Views};
use anyhow::Context as _;
use anyhow::Result;
use axum::{
    Router,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
};
use tokio::task::JoinHandle;
use tokio::{net::TcpListener, sync::Mutex};

pub(crate) struct Web;

impl Web {
    pub(crate) async fn spawn(
        config: &Config,
        state: Arc<Mutex<AppState>>,
    ) -> Result<JoinHandle<()>> {
        let app = Router::new()
            .route("/", get(get_jobs))
            .route("/jobs/output.css", get(output_css))
            .with_state(state);

        let port = config.port;
        let listener = TcpListener::bind(("127.0.0.1", port))
            .await
            .context("failed to bind")?;
        let addr = listener.local_addr().context("failed to get local addr")?;
        log::info!("Listening on {addr}");

        let handle = tokio::spawn(async move {
            if let Err(err) = axum::serve(listener, app).await {
                log::error!("Failed to spawn web server: {err:?}")
            }
        });
        Ok(handle)
    }
}

async fn get_jobs(State(state): State<Arc<Mutex<AppState>>>) -> Result<Html<String>, AppError> {
    let (post, jobs) = {
        let state = state.lock().await;
        state.get()
    };
    let html = Views::index(post, jobs)?;
    Ok(Html(html))
}

async fn output_css() -> impl IntoResponse {
    let css = Views::output_css();
    (StatusCode::OK, [("content-type", "text/css")], css)
}
