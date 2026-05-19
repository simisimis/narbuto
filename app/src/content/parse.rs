use std::collections::{HashMap, HashSet};

use ammonia::Builder;
use pulldown_cmark::{Options, Parser, html};
use serde::Deserialize;
use tracing::warn;

use crate::domain::{Post, PostMetadata, ProjectStatus};

use super::{
    error::{ContentError, Result},
    github::ProjectDocument,
};

pub fn build_posts_from_documents(documents: Vec<ProjectDocument>) -> Result<Vec<Post>> {
    let mut posts = Vec::with_capacity(documents.len());
    let mut first_error: Option<ContentError> = None;

    for document in documents {
        match build_post_from_document(document.clone()) {
            Ok(post) => posts.push(post),
            Err(error) => {
                warn!(slug = %document.slug, ?error, "skipping invalid project document");
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }

    if posts.is_empty()
        && let Some(error) = first_error
    {
        return Err(error);
    }

    posts.sort_by(|left, right| right.metadata.date.cmp(&left.metadata.date));
    Ok(posts)
}

fn build_post_from_document(document: ProjectDocument) -> Result<Post> {
    let project_slug = document.slug.clone();
    let (front_matter, body_markdown) = parse_front_matter(&project_slug, &document.markdown)?;

    let slug = validate_slug(
        &project_slug,
        front_matter.slug.unwrap_or(project_slug.clone()),
    )?;

    let metadata = PostMetadata {
        title: required_string(&project_slug, "title", front_matter.title)?,
        slug,
        summary: required_string(&project_slug, "summary", front_matter.summary)?,
        date: validate_date(
            &project_slug,
            required_string(&project_slug, "date", front_matter.date)?,
        )?,
        tags: required_tags(&project_slug, front_matter.tags)?,
        status: parse_status(&project_slug, front_matter.status)?,
    };

    Ok(Post {
        metadata,
        body_html: markdown_to_html(&body_markdown),
    })
}

fn required_string(slug: &str, field: &'static str, value: Option<String>) -> Result<String> {
    let value = value.unwrap_or_default();
    let value = value.trim();
    if value.is_empty() {
        return Err(ContentError::MissingRequiredMetadata {
            slug: slug.to_string(),
            field,
        });
    }

    Ok(value.to_string())
}

fn required_tags(slug: &str, value: Option<Vec<String>>) -> Result<Vec<String>> {
    let tags = value.unwrap_or_default();
    if tags.is_empty() {
        return Err(ContentError::MissingRequiredMetadata {
            slug: slug.to_string(),
            field: "tags",
        });
    }

    let mut normalized = Vec::with_capacity(tags.len());
    for tag in tags {
        let cleaned = tag.trim().to_ascii_lowercase();
        if cleaned.is_empty() {
            return Err(ContentError::InvalidMetadataFormat {
                slug: slug.to_string(),
                field: "tags",
                reason: "tags must not contain empty values".to_string(),
            });
        }

        if !normalized.contains(&cleaned) {
            normalized.push(cleaned);
        }
    }

    Ok(normalized)
}

fn validate_slug(project_slug: &str, value: String) -> Result<String> {
    let slug = value.trim().to_ascii_lowercase();

    if slug.is_empty() {
        return Err(ContentError::MissingRequiredMetadata {
            slug: project_slug.to_string(),
            field: "slug",
        });
    }

    if !is_valid_slug(&slug) {
        return Err(ContentError::InvalidMetadataFormat {
            slug: project_slug.to_string(),
            field: "slug",
            reason: "slug must be lowercase letters, numbers, and single hyphens".to_string(),
        });
    }

    Ok(slug)
}

fn is_valid_slug(slug: &str) -> bool {
    if slug.starts_with('-') || slug.ends_with('-') || slug.contains("--") {
        return false;
    }

    slug.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn validate_date(slug: &str, value: String) -> Result<String> {
    if value.len() != 10 {
        return Err(ContentError::InvalidMetadataFormat {
            slug: slug.to_string(),
            field: "date",
            reason: "expected YYYY-MM-DD".to_string(),
        });
    }

    let mut parts = value.split('-');
    let year = parts.next().and_then(|it| it.parse::<u32>().ok());
    let month = parts.next().and_then(|it| it.parse::<u32>().ok());
    let day = parts.next().and_then(|it| it.parse::<u32>().ok());
    let extra = parts.next();

    let (year, month, day) = match (year, month, day, extra) {
        (Some(year), Some(month), Some(day), None) => (year, month, day),
        _ => {
            return Err(ContentError::InvalidMetadataFormat {
                slug: slug.to_string(),
                field: "date",
                reason: "expected YYYY-MM-DD".to_string(),
            });
        }
    };

    if !(1..=12).contains(&month) {
        return Err(ContentError::InvalidMetadataFormat {
            slug: slug.to_string(),
            field: "date",
            reason: "month must be between 01 and 12".to_string(),
        });
    }

    let max_day = days_in_month(year, month);
    if day == 0 || day > max_day {
        return Err(ContentError::InvalidMetadataFormat {
            slug: slug.to_string(),
            field: "date",
            reason: "day is out of range for month".to_string(),
        });
    }

    Ok(value)
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn parse_status(slug: &str, value: Option<String>) -> Result<ProjectStatus> {
    let value = required_string(slug, "status", value)?;
    ProjectStatus::parse(&value).ok_or_else(|| ContentError::InvalidStatus {
        slug: slug.to_string(),
        value,
    })
}

fn markdown_to_html(markdown: &str) -> String {
    let parser = Parser::new_ext(markdown, journal_markdown_options());
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    sanitize_journal_html(&html_output)
}

fn journal_markdown_options() -> Options {
    // CommonMark basics are supported by default parser behavior.
    Options::empty()
}

fn sanitize_journal_html(html_fragment: &str) -> String {
    let allowed_tags = HashSet::from([
        "p",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "ul",
        "ol",
        "li",
        "blockquote",
        "a",
        "img",
        "code",
        "pre",
        "hr",
        "em",
        "strong",
    ]);

    let mut allowed_attributes = HashMap::new();
    allowed_attributes.insert("a", HashSet::from(["href", "title"]));
    allowed_attributes.insert("img", HashSet::from(["src", "alt", "title"]));
    allowed_attributes.insert("code", HashSet::from(["class"]));

    let allowed_protocols = HashSet::from(["http", "https", "mailto"]);

    Builder::default()
        .tags(allowed_tags)
        .tag_attributes(allowed_attributes)
        .url_schemes(allowed_protocols)
        .clean(html_fragment)
        .to_string()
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

        let slugs = posts
            .iter()
            .map(|post| post.metadata.slug.as_str())
            .collect::<Vec<_>>();
        assert_eq!(slugs, vec!["newer", "older"]);
    }

    #[test]
    fn skips_invalid_documents_when_at_least_one_is_valid() {
        let documents = vec![
            ProjectDocument {
                slug: "invalid".to_string(),
                markdown: r#"---
title: "Invalid"
date: "2026-44-01"
tags: ["iot"]
summary: "bad date"
status: "ongoing"
---
body"#
                    .to_string(),
            },
            ProjectDocument {
                slug: "valid".to_string(),
                markdown: r#"---
title: "Valid"
date: "2026-04-01"
tags: ["iot"]
summary: "ok"
status: "done"
---
body"#
                    .to_string(),
            },
        ];

        let posts = build_posts_from_documents(documents).expect("one valid post should pass");
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].metadata.slug, "valid");
    }

    #[test]
    fn returns_error_when_all_documents_are_invalid() {
        let documents = vec![ProjectDocument {
            slug: "invalid".to_string(),
            markdown: r#"---
title: "Invalid"
date: "2026-13-01"
tags: ["iot"]
summary: "bad date"
status: "ongoing"
---
body"#
                .to_string(),
        }];

        let error = build_posts_from_documents(documents).expect_err("all invalid should fail");
        assert!(matches!(
            error,
            ContentError::InvalidMetadataFormat { field: "date", .. }
        ));
    }

    #[test]
    fn normalizes_and_deduplicates_tags() {
        let documents = vec![ProjectDocument {
            slug: "tags".to_string(),
            markdown: r#"---
title: "Tags"
date: "2026-05-01"
tags: ["IoT", "iot", " rust "]
summary: "tag cleanup"
status: "ongoing"
---
body"#
                .to_string(),
        }];

        let posts = build_posts_from_documents(documents).expect("valid tags");
        assert_eq!(posts[0].metadata.tags, vec!["iot", "rust"]);
    }

    #[test]
    fn rejects_invalid_slug_metadata() {
        let documents = vec![ProjectDocument {
            slug: "project".to_string(),
            markdown: r#"---
title: "Project"
slug: "Bad--Slug"
date: "2026-05-01"
tags: ["iot"]
summary: "bad slug"
status: "ongoing"
---
body"#
                .to_string(),
        }];

        let error = build_posts_from_documents(documents).expect_err("invalid slug must fail");
        assert!(matches!(
            error,
            ContentError::InvalidMetadataFormat { field: "slug", .. }
        ));
    }

    #[test]
    fn validates_leap_year_dates() {
        let leap_ok = vec![ProjectDocument {
            slug: "leap-ok".to_string(),
            markdown: r#"---
title: "Leap"
date: "2024-02-29"
tags: ["iot"]
summary: "ok"
status: "done"
---
body"#
                .to_string(),
        }];
        let leap_bad = vec![ProjectDocument {
            slug: "leap-bad".to_string(),
            markdown: r#"---
title: "Not Leap"
date: "2025-02-29"
tags: ["iot"]
summary: "bad"
status: "done"
---
body"#
                .to_string(),
        }];

        assert!(build_posts_from_documents(leap_ok).is_ok());
        let error = build_posts_from_documents(leap_bad).expect_err("non-leap year should fail");
        assert!(matches!(
            error,
            ContentError::InvalidMetadataFormat { field: "date", .. }
        ));
    }

    #[test]
    fn rejects_unknown_status() {
        let documents = vec![ProjectDocument {
            slug: "status".to_string(),
            markdown: r#"---
title: "Status"
date: "2026-05-01"
tags: ["iot"]
summary: "bad status"
status: "in-progress"
---
body"#
                .to_string(),
        }];

        let error = build_posts_from_documents(documents).expect_err("unknown status must fail");
        assert!(matches!(error, ContentError::InvalidStatus { .. }));
    }

    #[test]
    fn renders_commonmark_basics_for_journal_body() {
        let html = markdown_to_html(
            "# H1\n\n- a\n- b\n\n1. one\n2. two\n\n> quoted\n\n[link](https://example.com)\n\n**bold** *italic* `inline`\n\n```rs\nlet x = 1;\n```",
        );

        assert!(html.contains("<h1>H1</h1>"));
        assert!(html.contains("<ul>"));
        assert!(html.contains("<ol>"));
        assert!(html.contains("<blockquote>"));
        assert!(html.contains("<a href=\"https://example.com\""));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<em>italic</em>"));
        assert!(html.contains("<code>inline</code>"));
        assert!(html.contains("<pre><code class=\"language-rs\">"));
    }

    #[test]
    fn sanitizes_raw_html_from_markdown_body() {
        let html = markdown_to_html("ok <script>alert('xss')</script> <img src=x onerror=alert(1)>");

        assert!(!html.contains("<script"));
        assert!(!html.contains("onerror"));
        assert!(html.contains("<img src=\"x\""));
        assert!(html.contains("<p>ok"));
    }
}
