use std::{
    cmp::Ordering,
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use regex::{Captures, Regex};
use reqwest::{
    Client, Url,
    header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderValue, USER_AGENT},
};
use serde::Deserialize;
use tracing::warn;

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

const JOURNAL_ASSET_PUBLIC_PREFIX: &str = "/static/journal-assets";
const JOURNAL_ASSET_DIR: &str = "static/journal-assets";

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
                let rewritten_markdown = self
                    .rewrite_and_cache_markdown_images(&project.slug, file, &markdown)
                    .await?;
                let section_markdown = render_section_markdown(
                    &file.name,
                    &rewritten_markdown,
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

    async fn rewrite_and_cache_markdown_images(
        &self,
        project_slug: &str,
        file: &ProjectMarkdownFile,
        markdown: &str,
    ) -> Result<String> {
        let asset_refs = extract_markdown_asset_refs(markdown);
        if asset_refs.is_empty() {
            return Ok(markdown.to_string());
        }

        let mut replacements = HashMap::new();

        for asset_ref in asset_refs {
            if replacements.contains_key(&asset_ref) || !is_relative_asset_reference(&asset_ref) {
                continue;
            }

            let Some(source_url) = resolve_asset_source_url(&file.download_url, &asset_ref) else {
                continue;
            };
            let Some(asset_relative_path) = resolve_project_asset_relative_path(
                &self.config.path,
                project_slug,
                &file.path,
                &asset_ref,
            ) else {
                continue;
            };

            let local_asset_path = journal_asset_local_path(project_slug, &asset_relative_path);
            if let Err(error) = self.download_asset_to_path(&source_url, &local_asset_path).await {
                warn!(
                    slug = project_slug,
                    markdown_file = %file.path,
                    reference = %asset_ref,
                    local_path = %local_asset_path.display(),
                    ?error,
                    "referenced asset download failed; keeping original link"
                );
                continue;
            }

            let public_asset_url = journal_asset_public_url(project_slug, &asset_relative_path);
            replacements.insert(asset_ref, public_asset_url);
        }

        Ok(rewrite_markdown_asset_destinations(markdown, &replacements))
    }

    async fn download_asset_to_path(&self, source_url: &str, path: &Path) -> Result<()> {
        let bytes = self
            .http
            .get(source_url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|source| ContentError::GitHubRawRequest {
                url: source_url.to_string(),
                source,
            })?
            .bytes()
            .await
            .map_err(|source| ContentError::GitHubRawRequest {
                url: source_url.to_string(),
                source,
            })?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| ContentError::AssetCacheIo {
                path: parent.display().to_string(),
                source,
            })?;
        }

        fs::write(path, bytes).map_err(|source| ContentError::AssetCacheIo {
            path: path.display().to_string(),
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

fn extract_markdown_asset_refs(markdown: &str) -> Vec<String> {
    let pattern = Regex::new(r#"!?\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)"#)
        .expect("valid markdown link regex");
    pattern
        .captures_iter(markdown)
        .filter_map(|captures| captures.get(1).map(|capture| capture.as_str().to_string()))
        .collect()
}

fn is_relative_asset_reference(reference: &str) -> bool {
    let lower = reference.to_ascii_lowercase();
    !lower.starts_with("http://")
        && !lower.starts_with("https://")
        && !lower.starts_with("data:")
        && !lower.starts_with("mailto:")
        && !lower.starts_with('#')
        && !lower.starts_with('/')
}

fn resolve_asset_source_url(markdown_download_url: &str, reference: &str) -> Option<String> {
    let base_url = Url::parse(markdown_download_url).ok()?;
    base_url.join(reference).ok().map(|url| url.to_string())
}

fn resolve_project_asset_relative_path(
    content_root: &str,
    project_slug: &str,
    markdown_path: &str,
    reference: &str,
) -> Option<PathBuf> {
    let project_root = Path::new(content_root).join(project_slug);
    let markdown_parent = Path::new(markdown_path).parent()?;
    let raw_asset_path = markdown_parent.join(reference);
    let normalized_asset_path = normalize_relative_path(&raw_asset_path)?;

    if !normalized_asset_path.starts_with(&project_root) {
        return None;
    }

    let relative_path = normalized_asset_path.strip_prefix(&project_root).ok()?.to_path_buf();
    if !relative_path.starts_with("assets") {
        return None;
    }

    Some(relative_path)
}

fn normalize_relative_path(path: &Path) -> Option<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Normal(segment) => normalized.push(segment),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !normalized.pop() {
                    return None;
                }
            }
            std::path::Component::RootDir | std::path::Component::Prefix(_) => return None,
        }
    }
    Some(normalized)
}

fn journal_asset_local_path(project_slug: &str, relative_path: &Path) -> PathBuf {
    Path::new(JOURNAL_ASSET_DIR)
        .join(project_slug)
        .join(relative_path)
}

fn journal_asset_public_url(project_slug: &str, relative_path: &Path) -> String {
    let relative = relative_path
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    format!("{JOURNAL_ASSET_PUBLIC_PREFIX}/{project_slug}/{relative}")
}

fn rewrite_markdown_asset_destinations(
    markdown: &str,
    replacements: &HashMap<String, String>,
) -> String {
    if replacements.is_empty() {
        return markdown.to_string();
    }

    let pattern = Regex::new(r#"!?\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)"#)
        .expect("valid markdown link regex");

    pattern
        .replace_all(markdown, |captures: &Captures<'_>| {
            let full = captures.get(0).map_or("", |m| m.as_str());
            let Some(original_dest) = captures.get(1).map(|m| m.as_str()) else {
                return full.to_string();
            };

            let Some(new_dest) = replacements.get(original_dest) else {
                return full.to_string();
            };

            full.replacen(original_dest, new_dest, 1)
        })
        .to_string()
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

    #[test]
    fn rewrites_relative_markdown_asset_links_to_local_public_urls() {
        let markdown = "img ![Cardboard prototype layout](./assets/prototype.jpg) and [spec](./assets/spec.pdf)";
        let mut replacements = HashMap::new();
        replacements.insert(
            "./assets/prototype.jpg".to_string(),
            "/static/journal-assets/demo/assets/prototype.jpg".to_string(),
        );
        replacements.insert(
            "./assets/spec.pdf".to_string(),
            "/static/journal-assets/demo/assets/spec.pdf".to_string(),
        );

        let rewritten = rewrite_markdown_asset_destinations(markdown, &replacements);

        assert!(rewritten.contains("/static/journal-assets/demo/assets/prototype.jpg"));
        assert!(rewritten.contains("/static/journal-assets/demo/assets/spec.pdf"));
    }

    #[test]
    fn leaves_external_and_non_asset_links_unchanged() {
        let markdown = "[external](https://example.com/spec.pdf) [local](./files/spec.pdf)";
        let replacements = HashMap::new();

        let rewritten = rewrite_markdown_asset_destinations(markdown, &replacements);

        assert_eq!(rewritten, markdown);
    }

    #[test]
    fn resolves_project_relative_asset_path() {
        let resolved = resolve_project_asset_relative_path(
            "projects",
            "demo",
            "projects/demo/01-post.md",
            "./assets/photo.png",
        )
        .expect("asset path to resolve");

        assert_eq!(resolved, PathBuf::from("assets/photo.png"));
    }

    #[test]
    fn rejects_asset_path_escaping_project_directory() {
        let resolved = resolve_project_asset_relative_path(
            "projects",
            "demo",
            "projects/demo/01-post.md",
            "../../other/secret.png",
        );

        assert!(resolved.is_none());
    }

    #[test]
    fn rejects_non_assets_relative_path() {
        let resolved = resolve_project_asset_relative_path(
            "projects",
            "demo",
            "projects/demo/01-post.md",
            "./files/spec.pdf",
        );

        assert!(resolved.is_none());
    }
}
