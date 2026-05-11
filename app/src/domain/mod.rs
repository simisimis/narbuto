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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_status_case_insensitively() {
        assert_eq!(
            ProjectStatus::parse(" backlog "),
            Some(ProjectStatus::Backlog)
        );
        assert_eq!(
            ProjectStatus::parse("ONGOING"),
            Some(ProjectStatus::Ongoing)
        );
        assert_eq!(ProjectStatus::parse("done"), Some(ProjectStatus::Done));
        assert_eq!(ProjectStatus::parse("unknown"), None);
    }

    #[test]
    fn filters_posts_by_exact_tag() {
        let posts = vec![
            Post {
                metadata: PostMetadata {
                    title: "A".to_string(),
                    slug: "a".to_string(),
                    summary: String::new(),
                    date: "2026-01-01".to_string(),
                    tags: vec!["iot".to_string()],
                    status: ProjectStatus::Ongoing,
                },
                body_html: String::new(),
            },
            Post {
                metadata: PostMetadata {
                    title: "B".to_string(),
                    slug: "b".to_string(),
                    summary: String::new(),
                    date: "2026-01-02".to_string(),
                    tags: vec!["nix".to_string()],
                    status: ProjectStatus::Done,
                },
                body_html: String::new(),
            },
        ];

        let filtered = filter_posts_by_tag(&posts, "iot");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].metadata.slug, "a");
    }
}
