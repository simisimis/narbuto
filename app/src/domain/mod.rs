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
    pub status: ProjectStatus,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProjectStatus {
    #[default]
    Backlog,
    Ongoing,
    Done,
}

impl ProjectStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Ongoing => "ongoing",
            Self::Done => "done",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "backlog" => Some(Self::Backlog),
            "ongoing" => Some(Self::Ongoing),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}

#[must_use]
pub fn filter_posts_by_tag<'a>(posts: &'a [Post], tag: &str) -> Vec<&'a Post> {
    posts
        .iter()
        .filter(|post| post.metadata.tags.iter().any(|existing| existing == tag))
        .collect()
}
