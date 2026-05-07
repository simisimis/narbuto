use std::sync::{Arc, RwLock};

use crate::domain::Post;

use super::error::Result;

#[derive(Debug, Default)]
pub struct ContentStore {
    posts: Vec<Post>,
}

impl ContentStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn posts(&self) -> &[Post] {
        &self.posts
    }

    pub fn replace_posts(&mut self, posts: Vec<Post>) {
        self.posts = posts;
    }
}

#[derive(Debug, Clone, Default)]
pub struct ContentCache {
    posts: Arc<RwLock<Vec<Post>>>,
}

impl ContentCache {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn replace_posts(&self, posts: Vec<Post>) {
        if let Ok(mut guard) = self.posts.write() {
            *guard = posts;
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<Post> {
        self.posts
            .read()
            .map(|posts| posts.clone())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn find_post_by_slug(&self, slug: &str) -> Option<Post> {
        self.posts.read().ok().and_then(|posts| {
            posts
                .iter()
                .find(|post| post.metadata.slug == slug)
                .cloned()
        })
    }
}

pub(crate) fn apply_refresh_result(
    cache: &ContentCache,
    refresh_result: Result<Vec<Post>>,
) -> Result<()> {
    match refresh_result {
        Ok(posts) => {
            cache.replace_posts(posts);
            Ok(())
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::{PostMetadata, ProjectStatus};

    use super::*;

    #[test]
    fn keeps_existing_cache_when_refresh_fails() {
        let cache = ContentCache::new();
        cache.replace_posts(vec![Post {
            metadata: PostMetadata {
                title: "Old".to_string(),
                slug: "old".to_string(),
                summary: String::new(),
                date: "2026-01-01".to_string(),
                tags: vec![],
                status: ProjectStatus::Done,
            },
            body_html: "<p>old</p>".to_string(),
        }]);

        let result = apply_refresh_result(
            &cache,
            Err(super::super::error::ContentError::MissingFrontMatter {
                slug: "new".to_string(),
            }),
        );

        assert!(result.is_err());
        let snapshot = cache.snapshot();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].metadata.slug, "old");
    }

    #[test]
    fn replaces_cache_when_refresh_succeeds() {
        let cache = ContentCache::new();
        cache.replace_posts(vec![Post {
            metadata: PostMetadata {
                title: "Old".to_string(),
                slug: "old".to_string(),
                summary: String::new(),
                date: "2026-01-01".to_string(),
                tags: vec!["legacy".to_string()],
                status: ProjectStatus::Done,
            },
            body_html: "<p>old</p>".to_string(),
        }]);

        let new_posts = vec![Post {
            metadata: PostMetadata {
                title: "New".to_string(),
                slug: "new".to_string(),
                summary: String::new(),
                date: "2026-02-01".to_string(),
                tags: vec!["iot".to_string()],
                status: ProjectStatus::Ongoing,
            },
            body_html: "<p>new</p>".to_string(),
        }];

        apply_refresh_result(&cache, Ok(new_posts)).expect("refresh success should replace cache");

        let snapshot = cache.snapshot();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].metadata.slug, "new");
    }

    #[test]
    fn finds_post_by_slug() {
        let cache = ContentCache::new();
        cache.replace_posts(vec![Post {
            metadata: PostMetadata {
                title: "Lookup".to_string(),
                slug: "lookup".to_string(),
                summary: String::new(),
                date: "2026-03-01".to_string(),
                tags: vec!["nix".to_string()],
                status: ProjectStatus::Backlog,
            },
            body_html: "<p>lookup</p>".to_string(),
        }]);

        assert!(cache.find_post_by_slug("lookup").is_some());
        assert!(cache.find_post_by_slug("missing").is_none());
    }
}
