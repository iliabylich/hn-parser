use crate::{app_error::AppError, config::Config, state_task::StateTaskCtl, views::Views};
use anyhow::Context as _;
use anyhow::Result;
use axum::{
    Router,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub(crate) struct Web;

impl Web {
    pub(crate) async fn spawn(state_ctl: StateTaskCtl, config: &Config) -> Result<JoinHandle<()>> {
        let app = Router::new()
            .route("/", get(get_jobs))
            .route("/jobs/output.css", get(output_css))
            .with_state(state_ctl);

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

async fn get_jobs(State(state): State<StateTaskCtl>) -> Result<Html<String>, AppError> {
    let (post, jobs) = state.get().await?;
    let html = Views::index(post, jobs)?;
    Ok(Html(html))
}

async fn output_css() -> impl IntoResponse {
    let css = Views::output_css();
    (StatusCode::OK, [("content-type", "text/css")], css)
}
