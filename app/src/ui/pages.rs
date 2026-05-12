use dioxus::prelude::*;

use crate::domain::Post;

use super::components::{FilterLinks, HeaderSection, StatusBadge, render_document};

pub fn render_landing_page() -> String {
    let content = dioxus_ssr::render_element(rsx! {
        section { class: "hero min-h-[40vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
            div { class: "max-w-2xl space-y-4",
                p { class: "badge badge-outline", "Welcome" }
                h1 { class: "text-4xl font-bold tracking-tight md:text-6xl", "life is under construction" }
                p { "Building in public. Shipping slowly. Learning constantly." }
            }
        }
    });

    render_document("Narbuto", &content, HeaderSection::Home)
}

pub fn render_journal_list_page(all_posts: &[Post], posts: &[Post], selected_tag: Option<&str>) -> String {
    if all_posts.is_empty() {
        let content = dioxus_ssr::render_element(rsx! {
            section { class: "hero min-h-[30vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
                div { class: "max-w-2xl space-y-4",
                    p { class: "badge badge-outline", "Journal" }
                    h1 { class: "text-4xl font-bold tracking-tight", "Posts are coming soon" }
                    p { "Content sync is still warming up. Please check back in a moment." }
                }
            }
        });

        return render_document("Journal", &content, HeaderSection::Journal);
    }

    let tags = collect_filter_tags(all_posts);
    let selected_tag_owned = selected_tag.map(str::to_string);
    let selected_tag_for_empty = selected_tag.unwrap_or("").to_string();

    let content = dioxus_ssr::render_element(rsx! {
        section { class: "hero min-h-[26vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
            div { class: "max-w-2xl space-y-4",
                p { class: "badge badge-outline", "Journal" }
                h1 { class: "text-4xl font-bold tracking-tight", "Project notes" }
                p { "Build logs pulled from GitHub project markdown." }
                if let Some(tag) = selected_tag_owned.as_deref() {
                    p { class: "text-sm",
                        "Filtering by tag: "
                        code { "{tag}" }
                    }
                }
            }
        }

        FilterLinks { tags: tags.clone(), selected_tag: selected_tag_owned.clone() }

        section { class: "mt-4 grid gap-4",
            if posts.is_empty() {
                article { class: "card border border-base-300 bg-base-100 shadow-sm",
                    div { class: "card-body gap-3",
                        h2 { class: "card-title", "No posts for this filter" }
                        p {
                            "Filtering by tag "
                            code { "{selected_tag_for_empty}" }
                            " returned no results."
                        }
                        div { class: "card-actions",
                            a { class: "btn btn-sm btn-primary", href: "/journal", "Clear filter" }
                        }
                    }
                }
            } else {
                for post in posts {
                    article { class: "card border border-base-300 bg-base-100 shadow-sm",
                        div { class: "card-body gap-3",
                            p { class: "text-sm", "{post.metadata.date}" }
                            h2 { class: "card-title text-2xl",
                                a {
                                    class: "link link-hover",
                                    href: format!("/journal/{}", post.metadata.slug),
                                    "{post.metadata.title}"
                                }
                            }
                            p { "{post.metadata.summary}" }
                            div { class: "flex flex-wrap items-center gap-2",
                                StatusBadge { status: post.metadata.status.as_str().to_string() }
                                for tag in &post.metadata.tags {
                                    span { class: "badge badge-outline", "{tag}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    render_document("Journal", &content, HeaderSection::Journal)
}

pub fn render_journal_post_page(post: Option<&Post>, slug: &str) -> String {
    match post {
        Some(post) => {
            let content = dioxus_ssr::render_element(rsx! {
                section { class: "hero min-h-[24vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
                    div { class: "max-w-2xl space-y-4",
                        p { class: "text-sm", "{post.metadata.date}" }
                        h1 { class: "text-4xl font-bold tracking-tight", "{post.metadata.title}" }
                        p { "{post.metadata.summary}" }
                        div { class: "flex flex-wrap items-center gap-2",
                            StatusBadge { status: post.metadata.status.as_str().to_string() }
                            for tag in &post.metadata.tags {
                                span { class: "badge badge-outline", "{tag}" }
                            }
                        }
                    }
                }
                article { class: "card mt-4 border border-base-300 bg-base-100 shadow-sm",
                    div { class: "card-body journal-content", dangerous_inner_html: "{post.body_html}" }
                }
            });

            render_document(
                &format!("Journal · {}", post.metadata.title),
                &content,
                HeaderSection::Journal,
            )
        }
        None => {
            let content = dioxus_ssr::render_element(rsx! {
                section { class: "hero min-h-[24vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
                    div { class: "max-w-2xl space-y-4",
                        p { class: "badge badge-outline", "Journal" }
                        h1 { class: "text-4xl font-bold tracking-tight", "Post not found" }
                        p {
                            "No post exists for slug "
                            code { "{slug}" }
                            "."
                        }
                    }
                }
            });

            render_document("Journal · Not found", &content, HeaderSection::Journal)
        }
    }
}

fn collect_filter_tags(posts: &[Post]) -> Vec<String> {
    let mut tags = vec!["nix".to_string(), "k8s".to_string(), "iot".to_string()];

    for post in posts {
        for tag in &post.metadata.tags {
            let tag = tag.trim().to_ascii_lowercase();
            if !tag.is_empty() && !tags.contains(&tag) {
                tags.push(tag);
            }
        }
    }

    tags.sort();
    tags
}
