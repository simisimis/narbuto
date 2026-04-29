#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Post {
    pub metadata: PostMetadata,
    pub body_html: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostMetadata {
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub date: String,
    pub tags: Vec<String>,
}

#[must_use]
pub fn filter_posts_by_tag<'a>(posts: &'a [Post], tag: &str) -> Vec<&'a Post> {
    posts
        .iter()
        .filter(|post| post.metadata.tags.iter().any(|existing| existing == tag))
        .collect()
}
