use pulldown_cmark::{
    Options,
    Parser,
    html,
};
use serde::Deserialize;

use crate::domain::{
    Post,
    PostMetadata,
    ProjectStatus,
};

use super::{
    error::{
        ContentError,
        Result,
    },
    github::ProjectDocument,
};

pub fn build_posts_from_documents(documents: Vec<ProjectDocument>) -> Result<Vec<Post>> {
    let mut posts = Vec::with_capacity(documents.len());

    for document in documents {
        posts.push(build_post_from_document(document)?);
    }

    posts.sort_by(|left, right| right.metadata.date.cmp(&left.metadata.date));
    Ok(posts)
}

fn build_post_from_document(document: ProjectDocument) -> Result<Post> {
    let project_slug = document.slug.clone();
    let (front_matter, body_markdown) = parse_front_matter(&project_slug, &document.markdown)?;

    let metadata = PostMetadata {
        title: required_string(&project_slug, "title", front_matter.title)?,
        slug: front_matter.slug.unwrap_or(project_slug.clone()),
        summary: front_matter.summary.unwrap_or_default(),
        date: required_string(&project_slug, "date", front_matter.date)?,
        tags: front_matter.tags.unwrap_or_default(),
        status: parse_status(&project_slug, front_matter.status)?,
    };

    Ok(Post {
        metadata,
        body_html: markdown_to_html(&body_markdown),
    })
}

fn required_string(slug: &str, field: &'static str, value: Option<String>) -> Result<String> {
    let value = value.unwrap_or_default();
    if value.trim().is_empty() {
        return Err(ContentError::MissingRequiredMetadata {
            slug: slug.to_string(),
            field,
        });
    }

    Ok(value)
}

fn parse_status(slug: &str, value: Option<String>) -> Result<ProjectStatus> {
    let value = required_string(slug, "status", value)?;
    ProjectStatus::parse(&value).ok_or_else(|| ContentError::InvalidStatus {
        slug: slug.to_string(),
        value,
    })
}

fn markdown_to_html(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = Parser::new_ext(markdown, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

fn parse_front_matter(slug: &str, markdown: &str) -> Result<(FrontMatter, String)> {
    let Some(after_open) = markdown.strip_prefix("---\n") else {
        return Err(ContentError::MissingFrontMatter {
            slug: slug.to_string(),
        });
    };

    let Some((raw_front_matter, body)) = after_open.split_once("\n---\n") else {
        return Err(ContentError::MissingFrontMatter {
            slug: slug.to_string(),
        });
    };

    let front_matter = serde_yaml::from_str::<FrontMatter>(raw_front_matter).map_err(|source| {
        ContentError::FrontMatterParse {
            slug: slug.to_string(),
            source,
        }
    })?;

    Ok((front_matter, body.trim().to_string()))
}

#[derive(Debug, Deserialize)]
struct FrontMatter {
    title: Option<String>,
    date: Option<String>,
    tags: Option<Vec<String>>,
    slug: Option<String>,
    summary: Option<String>,
    status: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_post_from_merged_project_document() {
        let documents = vec![ProjectDocument {
            slug: "diy-keyboard".to_string(),
            markdown: r#"---
title: "DIY Keyboard"
date: "2026-05-01"
tags: ["iot", "rust"]
summary: "A keyboard build log"
status: "ongoing"
---
# Hello

World"#
                .to_string(),
        }];

        let posts = build_posts_from_documents(documents).expect("posts to be built");

        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].metadata.slug, "diy-keyboard");
        assert_eq!(posts[0].metadata.title, "DIY Keyboard");
        assert_eq!(posts[0].metadata.date, "2026-05-01");
        assert_eq!(posts[0].metadata.tags, vec!["iot", "rust"]);
        assert_eq!(posts[0].metadata.status, ProjectStatus::Ongoing);
        assert!(posts[0].body_html.contains("<h1"));
    }

    #[test]
    fn sorts_posts_by_date_descending() {
        let documents = vec![
            ProjectDocument {
                slug: "older".to_string(),
                markdown: r#"---
title: "Older"
date: "2026-01-01"
tags: ["a"]
summary: "older"
status: "done"
---
old"#
                    .to_string(),
            },
            ProjectDocument {
                slug: "newer".to_string(),
                markdown: r#"---
title: "Newer"
date: "2026-06-01"
tags: ["b"]
summary: "new"
status: "ongoing"
---
new"#
                    .to_string(),
            },
        ];

        let posts = build_posts_from_documents(documents).expect("posts to be built");

        let slugs = posts.iter().map(|post| post.metadata.slug.as_str()).collect::<Vec<_>>();
        assert_eq!(slugs, vec!["newer", "older"]);
    }
}
