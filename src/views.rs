use askama::Template;

use crate::{
    app_state::{Job, Post},
    templates::{Email, Index, MAIN_CSS},
};

pub(crate) struct Views;

impl Views {
    pub(crate) fn index(post: Post, jobs: Vec<Job>) -> String {
        Index { post, jobs }
            .render()
            .unwrap_or_else(|err| unreachable!("{err:?}"))
    }

    pub(crate) fn jobs_email(jobs: Vec<Job>) -> String {
        Email { jobs }
            .render()
            .unwrap_or_else(|err| unreachable!("{err:?}"))
    }

    pub(crate) fn output_css() -> &'static str {
        MAIN_CSS
    }
}
