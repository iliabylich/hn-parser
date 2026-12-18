use anyhow::{Context as _, Result, bail};
use http_body_util::{BodyExt as _, Empty};
use hyper::body::Bytes;
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::{
    client::legacy::{Client as HyperClient, connect::HttpConnector},
    rt::TokioExecutor,
};
use serde::{Deserialize, de::DeserializeOwned};

pub(crate) struct Client {
    inner: HyperClient<HttpsConnector<HttpConnector>, Empty<Bytes>>,
}

impl Client {
    const CONCURRENCY: usize = 20;
    const POST_TITLE: &str = "Ask HN: Who is hiring?";

    pub(crate) fn new() -> Result<Self> {
        let connector = HttpsConnectorBuilder::new()
            .with_provider_and_platform_verifier(rustls::crypto::aws_lc_rs::default_provider())
            .context("failed to initialize platform verifier")?
            .https_only()
            .enable_http1()
            .build();
        let inner = HyperClient::builder(TokioExecutor::new()).build(connector);
        Ok(Self { inner })
    }

    pub(crate) async fn fetch(&self) -> Result<(Item, Vec<Item>)> {
        let user = self.get_user("whoishiring").await?;
        let root = self.get_last_post_of_user(&user).await?;
        let children = if let Some(kids) = &root.kids {
            self.get_items(kids).await?
        } else {
            vec![]
        };
        Ok((root, children))
    }

    async fn get_user(&self, username: &str) -> Result<User> {
        self.get_json(&user_url(username))
            .await
            .context("failed to get user")
    }

    async fn get_item(&self, id: u32) -> Result<Item> {
        self.get_json(&item_url(id))
            .await
            .with_context(|| format!("failed to get item {id}"))
    }

    async fn get_items(&self, ids: &[u32]) -> Result<Vec<Item>> {
        let urls = ids.iter().copied().map(item_url).collect::<Vec<_>>();
        self.get_json_many(&urls).await
    }

    async fn get_last_post_of_user(&self, user: &User) -> Result<Item> {
        let mut ids = user.submitted.clone();
        ids.sort_unstable_by_key(|id| -i64::from(*id));
        for id in ids {
            let item = self.get_item(id).await?;
            if let Some(title) = item.title.as_ref()
                && title.contains(Self::POST_TITLE)
            {
                return Ok(item);
            }
        }
        bail!("failed to find post")
    }

    pub(crate) async fn get_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        let uri = url.parse().context("invalid url")?;
        let response = self.inner.get(uri).await.context("request failed")?;
        let status = response.status();
        if !status.is_success() {
            bail!("unexpected status {status} from {url}");
        }
        let body = response
            .into_body()
            .collect()
            .await
            .context("failed to read response body")?
            .to_bytes();
        serde_json::from_slice(&body).context("failed to parse response body")
    }

    async fn get_json_many<T: DeserializeOwned>(&self, urls: &[String]) -> Result<Vec<T>> {
        let mut out = Vec::with_capacity(urls.len());
        for chunk in urls.chunks(Self::CONCURRENCY) {
            let mut chunk = chunk
                .iter()
                .map(|url| self.get_json::<T>(url))
                .collect::<futures_util::future::JoinAll<_>>()
                .await
                .into_iter()
                .collect::<Result<Vec<_>>>()?;
            out.append(&mut chunk);
        }
        Ok(out)
    }
}

#[derive(Deserialize, Debug)]
pub(crate) struct User {
    pub(crate) submitted: Vec<u32>,
}

fn user_url(username: &str) -> String {
    format!("https://hacker-news.firebaseio.com/v0/user/{username}.json?print=pretty")
}

#[derive(Deserialize, Debug)]
pub(crate) struct Item {
    pub(crate) id: u32,
    pub(crate) by: Option<String>,
    pub(crate) text: Option<String>,
    pub(crate) title: Option<String>,
    pub(crate) kids: Option<Vec<u32>>,
    pub(crate) time: i64,
}

fn item_url(id: u32) -> String {
    format!("https://hacker-news.firebaseio.com/v0/item/{id}.json?print=pretty")
}
