use std::sync::Arc;

use crate::{app_state::AppState, config::Config, views::Views};
use anyhow::Context as _;
use anyhow::Result;
use axum::{
    Router,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
};
use parking_lot::Mutex;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub(crate) struct Web;

impl Web {
    pub(crate) async fn spawn(
        config: &Config,
        state: Arc<Mutex<AppState>>,
    ) -> Result<JoinHandle<()>> {
        let app = Router::new()
            .route("/", get(index))
            .route("/jobs/main.css", get(main_css))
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

async fn index(State(state): State<Arc<Mutex<AppState>>>) -> Html<String> {
    let state = state.lock();
    let (post, jobs) = state.get();
    Html(Views::index(post, jobs))
}

async fn main_css() -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "text/css")],
        Views::output_css(),
    )
}
