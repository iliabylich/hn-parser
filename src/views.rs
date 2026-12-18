use crate::app_state::{Job, Post};
use askama::Template;

macro_rules! timeago {
    ($timestamp:expr) => {{
        use std::time::{Duration, SystemTime, UNIX_EPOCH};

        let moment = UNIX_EPOCH + Duration::from_secs($timestamp.try_into().unwrap_or(0));
        let delta = SystemTime::now().duration_since(moment).unwrap_or_default();

        let mut formatter = timeago::Formatter::new();
        formatter.num_items(3);

        formatter.convert(delta)
    }};
}

#[derive(Template)]
#[template(path = "index.html", escape = "none")]
struct Index<'a> {
    post: &'a Post,
    jobs: &'a [Job],
}

#[derive(Template)]
#[template(path = "email.html", escape = "none")]
struct Email<'a> {
    jobs: &'a [Job],
}

static MAIN_CSS: &str = include_str!("../templates/output.css");

pub(crate) struct Views;

impl Views {
    pub(crate) fn index(post: &Post, jobs: &[Job]) -> String {
        Index { post, jobs }
            .render()
            .unwrap_or_else(|err| unreachable!("{err:?}"))
    }

    pub(crate) fn jobs_email(jobs: &[Job]) -> String {
        Email { jobs }
            .render()
            .unwrap_or_else(|err| unreachable!("{err:?}"))
    }

    pub(crate) fn output_css() -> &'static str {
        MAIN_CSS
    }
}
