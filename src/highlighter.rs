use crate::config::Config;
use anyhow::{Context as _, Result};
use std::borrow::Cow;

#[derive(Debug, Default, Clone)]
pub(crate) struct Highlighter {
    regexes: Vec<regex::Regex>,
}

const PRE: &str = r#"<span class="highlight-container"><span class="highlight">"#;
const POST: &str = r#"</span></span>"#;

impl Highlighter {
    pub(crate) fn new(config: &Config) -> Result<Self> {
        let regexes = config
            .keywords
            .iter()
            .map(|string| {
                let regex = format!("\\b{string}\\b");
                regex::RegexBuilder::new(&regex)
                    .case_insensitive(true)
                    .build()
                    .context("invalid regex")
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { regexes })
    }

    pub(crate) fn highlight(&self, mut text: String) -> Option<String> {
        let replacer = |captures: &regex::Captures<'_>| format!("{PRE}{}{POST}", &captures[0]);

        let mut changed = false;
        for re in self.regexes.iter() {
            match re.replace_all(&text, replacer) {
                Cow::Borrowed(_) => {}
                Cow::Owned(new) => {
                    text = new;
                    changed = true;
                }
            }
        }
        changed.then_some(text)
    }
}
