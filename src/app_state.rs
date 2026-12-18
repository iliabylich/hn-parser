use crate::{highlighter::Highlighter, hn_client::Item};
use std::collections::HashMap;

pub(crate) struct AppState {
    pub(crate) post: Post,
    pub(crate) jobs: HashMap<u32, Job>,
    pub(crate) list: Vec<Job>,
    highlighter: Highlighter,
}

impl AppState {
    pub(crate) fn new(highlighter: Highlighter) -> Self {
        Self {
            post: Post::default(),
            jobs: HashMap::new(),
            list: vec![],
            highlighter,
        }
    }

    pub(crate) fn push_and_return_diff(
        &mut self,
        root: Item,
        items: Vec<Item>,
    ) -> Option<Vec<Job>> {
        let mut new = vec![];

        self.post = Post::from(root);
        for item in items {
            let mut job = Job::from(item);
            if self.jobs.contains_key(&job.id) {
                continue;
            }
            let Some(highlighted) = self.highlighter.highlight(job.text) else {
                continue;
            };
            job.text = highlighted;

            new.push(job.clone());
            self.jobs.insert(job.id, job);
        }
        self.list = self.jobs.values().cloned().collect::<Vec<_>>();
        self.list.sort_unstable_by_key(|job| job.time);

        new.sort_unstable_by_key(|job| job.time);
        if new.is_empty() { None } else { Some(new) }
    }

    pub(crate) fn get(&self) -> (Post, Vec<Job>) {
        (self.post.clone(), self.list.clone())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Post {
    pub(crate) id: u32,
    pub(crate) title: String,
}

impl Default for Post {
    fn default() -> Self {
        Self {
            id: 0,
            title: String::from("???"),
        }
    }
}

impl From<Item> for Post {
    fn from(item: Item) -> Self {
        Self {
            id: item.id,
            title: item.title.unwrap_or_else(|| String::from("???")),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Job {
    pub(crate) id: u32,
    pub(crate) text: String,
    pub(crate) by: String,
    pub(crate) time: i64,
}

impl From<Item> for Job {
    fn from(item: Item) -> Self {
        Self {
            id: item.id,
            text: item.text.unwrap_or_default(),
            by: item.by.unwrap_or_default(),
            time: item.time,
        }
    }
}
