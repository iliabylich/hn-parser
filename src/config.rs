use anyhow::{Context as _, Result};

pub(crate) struct Config {
    pub(crate) port: u16,
    pub(crate) poll_interval_in_seconds: u64,
    pub(crate) keywords: Vec<String>,
    pub(crate) gmail_email: String,
    pub(crate) gmail_password: String,
}

fn parse_var<T>(name: &str) -> Result<T>
where
    T: std::str::FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    std::env::var(name)
        .with_context(|| format!("failed to read env var {name}"))?
        .parse()
        .with_context(|| format!("failed to parse env var {name}"))
}

impl Config {
    pub(crate) fn read() -> Result<Self> {
        Ok(Self {
            port: parse_var("HNPARSER_PORT")?,
            poll_interval_in_seconds: parse_var("HNPARSER_POLL_INTERVAL_IN_SECONDS")?,
            keywords: parse_var::<String>("HNPARSER_KEYWORDS")?
                .split(',')
                .filter_map(|kw| {
                    if kw.is_empty() {
                        None
                    } else {
                        Some(kw.trim().to_string())
                    }
                })
                .collect(),
            gmail_email: parse_var("HNPARSER_GMAIL_EMAIL")?,
            gmail_password: parse_var("HNPARSER_GMAIL_PASSWORD")?,
        })
    }

    pub(crate) fn poll_interval(&self) -> u64 {
        let mut result = self.poll_interval_in_seconds;
        if result == 0 {
            log::warn!("Polling is disabled");
            result = u64::MAX;
        }
        result
    }
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("port", &self.port)
            .field("poll_interval_in_seconds", &self.poll_interval_in_seconds)
            .field("keywords", &self.keywords)
            .field("gmail_email", &self.gmail_email)
            .field("gmail_password", &"******")
            .finish()
    }
}
