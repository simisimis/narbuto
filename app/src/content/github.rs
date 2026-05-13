use std::cmp::Ordering;

use reqwest::{
    Client,
    header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderValue, USER_AGENT},
};
use serde::Deserialize;

use crate::config::{ContentSourceConfig, SectionHeaderLevel};

use super::error::{ContentError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMarkdownFile {
    pub name: String,
    pub path: String,
    pub download_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDirectory {
    pub slug: String,
    pub files: Vec<ProjectMarkdownFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDocument {
    pub slug: String,
    pub markdown: String,
}

#[derive(Debug, Clone)]
pub struct GitHubContentClient {
    http: Client,
    config: ContentSourceConfig,
}

impl GitHubContentClient {
    pub fn new(config: ContentSourceConfig) -> Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str("narbuto/0.1")
                .map_err(|source| ContentError::InvalidHeaderValue { source })?,
        );
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/vnd.github+json"),
        );

        if let Some(token) = config.github_token.as_deref() {
            let value = HeaderValue::from_str(&format!("Bearer {token}"))
                .map_err(|source| ContentError::InvalidHeaderValue { source })?;
            headers.insert(AUTHORIZATION, value);
        }

        let http = Client::builder()
            .default_headers(headers)
            .build()
            .map_err(|source| ContentError::HttpClient { source })?;

        Ok(Self { http, config })
    }

    pub async fn list_projects(&self) -> Result<Vec<ProjectDirectory>> {
        let root_entries = self.list_contents(&self.config.path).await?;

        let mut projects = Vec::new();
        for entry in root_entries.into_iter().filter(|entry| entry.kind == "dir") {
            let child_entries = self.list_contents(&entry.path).await?;
            let files = child_entries
                .into_iter()
                .filter(|child| {
                    child.kind == "file" && child.name.to_ascii_lowercase().ends_with(".md")
                })
                .filter_map(|child| {
                    child.download_url.map(|download_url| ProjectMarkdownFile {
                        name: child.name,
                        path: child.path,
                        download_url,
                    })
                })
                .collect::<Vec<_>>();

            projects.push(ProjectDirectory {
                slug: entry.name,
                files,
            });
        }

        projects.sort_by(|left, right| {
            left.slug
                .to_ascii_lowercase()
                .cmp(&right.slug.to_ascii_lowercase())
        });
        Ok(projects)
    }

    pub async fn fetch_project_documents(&self) -> Result<Vec<ProjectDocument>> {
        let projects = self.list_projects().await?;
        let mut documents = Vec::with_capacity(projects.len());

        for project in projects {
            let mut files = project.files;
            files.sort_by(compare_project_file_names);

            let mut merged_markdown = String::new();
            for file in files.iter() {
                let markdown = self.fetch_markdown(file).await?;
                let section_markdown = render_section_markdown(
                    &file.name,
                    &markdown,
                    self.config.section_header_level,
                );
                append_section_markdown(&mut merged_markdown, &section_markdown);
            }

            documents.push(ProjectDocument {
                slug: project.slug,
                markdown: merged_markdown,
            });
        }

        Ok(documents)
    }

    async fn fetch_markdown(&self, file: &ProjectMarkdownFile) -> Result<String> {
        self.http
            .get(&file.download_url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|source| ContentError::GitHubRawRequest {
                url: file.download_url.clone(),
                source,
            })?
            .text()
            .await
            .map_err(|source| ContentError::GitHubRawRequest {
                url: file.download_url.clone(),
                source,
            })
    }

    async fn list_contents(&self, path: &str) -> Result<Vec<GitHubContentEntry>> {
        let url = format!(
            "https://api.github.com/repos/{repo}/contents/{path}?ref={branch}",
            repo = self.config.repository,
            path = path,
            branch = self.config.branch,
        );

        self.http
            .get(url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|source| ContentError::GitHubRequest {
                path: path.to_string(),
                source,
            })?
            .json::<Vec<GitHubContentEntry>>()
            .await
            .map_err(|source| ContentError::GitHubRequest {
                path: path.to_string(),
                source,
            })
    }
}

pub(crate) fn compare_project_file_names(
    left: &ProjectMarkdownFile,
    right: &ProjectMarkdownFile,
) -> Ordering {
    let left_index = numeric_prefix(&left.name);
    let right_index = numeric_prefix(&right.name);

    match (left_index, right_index) {
        (Some(left_n), Some(right_n)) => left_n.cmp(&right_n).then_with(|| {
            left.name
                .to_ascii_lowercase()
                .cmp(&right.name.to_ascii_lowercase())
        }),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left
            .name
            .to_ascii_lowercase()
            .cmp(&right.name.to_ascii_lowercase()),
    }
}

fn numeric_prefix(name: &str) -> Option<u32> {
    let prefix = name.split_once('-')?.0;
    if prefix.is_empty() {
        return None;
    }

    prefix.parse::<u32>().ok()
}

fn render_section_markdown(file_name: &str, markdown: &str, level: SectionHeaderLevel) -> String {
    let title = escape_html(&section_title_from_file_name(file_name));
    let (section_header, heading_shift) = match level {
        SectionHeaderLevel::H1 => (format!("<h1>{title}</h1>"), 1),
        SectionHeaderLevel::H2 => (format!("<h2>{title}</h2>"), 2),
    };

    let divider = "<hr>";

    if let Some(after_open) = markdown.strip_prefix("---\n")
        && let Some((front_matter, body)) = after_open.split_once("\n---\n")
    {
        let shifted_body = shift_markdown_headings(body, heading_shift);
        return format!(
            "---\n{front_matter}\n---\n\n{divider}\n\n{section_header}\n\n{divider}\n\n{shifted_body}"
        );
    }

    let shifted_markdown = shift_markdown_headings(markdown, heading_shift);
    format!("{divider}\n\n{section_header}\n\n{divider}\n\n{shifted_markdown}")
}

fn append_section_markdown(merged_markdown: &mut String, section_markdown: &str) {
    if !merged_markdown.is_empty() {
        merged_markdown.push_str("\n\n");
    }
    merged_markdown.push_str(section_markdown);
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn shift_markdown_headings(markdown: &str, shift: usize) -> String {
    let mut shifted = Vec::new();
    let mut in_fence = false;

    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            shifted.push(line.to_string());
            continue;
        }

        if !in_fence {
            let indent_len = line.len() - trimmed.len();
            let level = trimmed.chars().take_while(|ch| *ch == '#').count();
            let next_is_space = trimmed.as_bytes().get(level) == Some(&b' ');
            if (1..=6).contains(&level) && next_is_space {
                let new_level = (level + shift).min(6);
                let content = &trimmed[level + 1..];
                shifted.push(format!(
                    "{}{} {}",
                    " ".repeat(indent_len),
                    "#".repeat(new_level),
                    content
                ));
                continue;
            }
        }

        shifted.push(line.to_string());
    }

    let mut result = shifted.join("\n");
    if markdown.ends_with('\n') {
        result.push('\n');
    }
    result
}

fn section_title_from_file_name(file_name: &str) -> String {
    let lower_name = file_name.to_ascii_lowercase();
    let stem = if lower_name.ends_with(".md") {
        &file_name[..file_name.len() - 3]
    } else {
        file_name
    };

    if let Some((prefix, title)) = stem.split_once('-')
        && !prefix.is_empty()
        && prefix.chars().all(|ch| ch.is_ascii_digit())
        && !title.is_empty()
    {
        return title.to_string();
    }

    stem.to_string()
}

#[derive(Debug, Deserialize)]
struct GitHubContentEntry {
    name: String,
    path: String,
    #[serde(rename = "type")]
    kind: String,
    download_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_project_files_by_numeric_prefix_then_name() {
        let mut files = [
            ProjectMarkdownFile {
                name: "appendix.md".to_string(),
                path: String::new(),
                download_url: String::new(),
            },
            ProjectMarkdownFile {
                name: "10-final.md".to_string(),
                path: String::new(),
                download_url: String::new(),
            },
            ProjectMarkdownFile {
                name: "2-implementation.md".to_string(),
                path: String::new(),
                download_url: String::new(),
            },
            ProjectMarkdownFile {
                name: "1-vision.md".to_string(),
                path: String::new(),
                download_url: String::new(),
            },
        ];

        files.sort_by(compare_project_file_names);

        let names = files
            .iter()
            .map(|file| file.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            vec![
                "1-vision.md",
                "2-implementation.md",
                "10-final.md",
                "appendix.md"
            ]
        );
    }

    #[test]
    fn sorts_non_prefixed_files_lexicographically_case_insensitive() {
        let mut files = [
            ProjectMarkdownFile {
                name: "beta.md".to_string(),
                path: String::new(),
                download_url: String::new(),
            },
            ProjectMarkdownFile {
                name: "Alpha.md".to_string(),
                path: String::new(),
                download_url: String::new(),
            },
            ProjectMarkdownFile {
                name: "zeta.md".to_string(),
                path: String::new(),
                download_url: String::new(),
            },
        ];

        files.sort_by(compare_project_file_names);

        let names = files
            .iter()
            .map(|file| file.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["Alpha.md", "beta.md", "zeta.md"]);
    }

    #[test]
    fn extracts_section_title_from_numbered_markdown_filename() {
        assert_eq!(section_title_from_file_name("1-vision.md"), "vision");
        assert_eq!(section_title_from_file_name("10-deep-dive.md"), "deep-dive");
    }

    #[test]
    fn renders_h1_section_header_after_front_matter() {
        let markdown = "---\ntitle: \"Post\"\n---\n# Body";

        let rendered = render_section_markdown("1-vision.md", markdown, SectionHeaderLevel::H1);

        assert!(
            rendered
                .starts_with("---\ntitle: \"Post\"\n---\n\n<hr>\n\n<h1>vision</h1>\n\n<hr>\n\n")
        );
        assert!(rendered.ends_with("## Body"));
    }

    #[test]
    fn renders_h2_section_header_and_shifts_body_headings() {
        let rendered = render_section_markdown(
            "2-implementation.md",
            "# Intro\n## Details\nSome content",
            SectionHeaderLevel::H2,
        );

        assert_eq!(
            rendered,
            "<hr>\n\n<h2>implementation</h2>\n\n<hr>\n\n### Intro\n#### Details\nSome content"
        );
    }

    #[test]
    fn does_not_shift_headings_inside_fenced_code_blocks() {
        let rendered = shift_markdown_headings("```md\n# code\n```\n# real", 2);

        assert_eq!(rendered, "```md\n# code\n```\n### real");
    }

    #[test]
    fn separates_sections_without_extra_join_markup() {
        let mut merged = String::new();

        append_section_markdown(&mut merged, "<hr>\n\n<h2>one</h2>\n\n<hr>\n\nA");
        append_section_markdown(&mut merged, "<hr>\n\n<h2>two</h2>\n\n<hr>\n\nB");

        assert_eq!(merged.matches("<hr>").count(), 4);
        assert!(merged.contains("A\n\n<hr>\n\n<h2>two</h2>"));
    }
}
