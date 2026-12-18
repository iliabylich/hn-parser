use crate::{highlighter::Highlighter, hn_client::Item};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) post: Post,
    pub(crate) jobs: HashMap<u32, Job>,
    pub(crate) list: Vec<Job>,
}

impl State {
    pub(crate) fn push_and_return_diff(
        &mut self,
        root: Item,
        items: Vec<Item>,
        highlighter: &Highlighter,
    ) -> Option<Vec<Job>> {
        self.post = Post::from(root);
        let mut new = vec![];
        for item in items {
            let job = Job::from(item);
            if !highlighter.can_highlight(&job.text) {
                continue;
            }

            if !self.jobs.contains_key(&job.id) {
                new.push(job.clone());
            }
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
