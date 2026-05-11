use crate::domain::Post;

const APP_STYLES: &str = include_str!("styles.generated.css");

#[derive(Debug, Clone, Default)]
pub struct UiState {
    pub theme: Theme,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[must_use]
pub fn render_landing_page() -> String {
    render_page(
        "Narbuto",
        r#"
        <section class="hero">
          <p class="eyebrow">Welcome</p>
          <h1>life is under construction</h1>
          <p class="lead">
            Building in public. Shipping slowly. Learning constantly.
          </p>
        </section>
        "#,
    )
}

#[must_use]
pub fn render_journal_list_page(
    all_posts: &[Post],
    posts: &[Post],
    selected_tag: Option<&str>,
) -> String {
    if all_posts.is_empty() {
        return render_page(
            "Journal",
            r#"
            <section class="hero">
              <p class="eyebrow">Journal</p>
              <h1>Posts are coming soon</h1>
              <p class="lead">
                Content sync is still warming up. Please check back in a moment.
              </p>
            </section>
            "#,
        );
    }

    let tags = collect_filter_tags(all_posts);
    let filters = render_filter_links(&tags, selected_tag);

    let entries = if posts.is_empty() {
        let selected = escape_html(selected_tag.unwrap_or(""));
        format!(
            r#"<article class="post-card">
  <h2>No posts for this filter</h2>
  <p class="lead">Filtering by tag <code>{selected}</code> returned no results.</p>
  <div class="tags"><a class="tag active" href="/journal">Clear filter</a></div>
</article>"#,
        )
    } else {
        let mut entries = String::new();
        for post in posts {
            let title = escape_html(&post.metadata.title);
            let summary = escape_html(&post.metadata.summary);
            let date = escape_html(&post.metadata.date);
            let slug = escape_html(&post.metadata.slug);
            let status = post.metadata.status.as_str();
            let tags = post
                .metadata
                .tags
                .iter()
                .map(|tag| format!("<span class=\"tag\">{}</span>", escape_html(tag)))
                .collect::<Vec<_>>()
                .join(" ");

            entries.push_str(&format!(
                r#"<article class="post-card">
  <p class="eyebrow">{date}</p>
  <h2><a href="/journal/{slug}">{title}</a></h2>
  <p class="lead">{summary}</p>
  <div class="tags"><span class="tag status status-{status}">{status}</span> {tags}</div>
</article>"#
            ));
        }
        entries
    };

    let filter_message = selected_tag
        .map(|tag| {
            format!(
                r#"<p class="eyebrow">Filtering by tag: <code>{}</code></p>"#,
                escape_html(tag)
            )
        })
        .unwrap_or_default();

    render_page(
        "Journal",
        &format!(
            r#"
            <section class="hero">
              <p class="eyebrow">Journal</p>
              <h1>Project notes</h1>
              <p class="lead">Build logs pulled from GitHub project markdown.</p>
              {filter_message}
            </section>
            <nav class="filters">{filters}</nav>
            <section class="posts">{entries}</section>
            "#
        ),
    )
}

#[must_use]
pub fn render_journal_post_page(post: Option<&Post>, slug: &str) -> String {
    match post {
        Some(post) => {
            let title = escape_html(&post.metadata.title);
            let date = escape_html(&post.metadata.date);
            let summary = escape_html(&post.metadata.summary);
            let status = post.metadata.status.as_str();
            let tags = post
                .metadata
                .tags
                .iter()
                .map(|tag| format!("<span class=\"tag\">{}</span>", escape_html(tag)))
                .collect::<Vec<_>>()
                .join(" ");

            render_page(
                &format!("Journal · {title}"),
                &format!(
                    r#"
            <section class="hero">
              <p class="eyebrow">{date}</p>
              <h1>{title}</h1>
              <p class="lead">{summary}</p>
              <div class="tags"><span class="tag status status-{status}">{status}</span> {tags}</div>
            </section>
            <article class="post-body">{}</article>
            "#,
                    post.body_html
                ),
            )
        }
        None => {
            let safe_slug = escape_html(slug);
            render_page(
                "Journal · Not found",
                &format!(
                    r#"
            <section class="hero">
              <p class="eyebrow">Journal</p>
              <h1>Post not found</h1>
              <p class="lead">No post exists for slug <code>{safe_slug}</code>.</p>
            </section>
            "#
                ),
            )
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

fn render_filter_links(tags: &[String], selected_tag: Option<&str>) -> String {
    let mut links = String::new();

    let all_class = if selected_tag.is_none() {
        "tag active"
    } else {
        "tag"
    };
    links.push_str(&format!(
        "<a class=\"{all_class}\" href=\"/journal\">all</a>"
    ));

    for tag in tags {
        let class = if selected_tag == Some(tag.as_str()) {
            "tag active"
        } else {
            "tag"
        };
        links.push_str(&format!(
            "<a class=\"{class}\" href=\"/journal?tag={tag}\">{tag}</a>",
            tag = escape_html(tag)
        ));
    }

    links
}

fn render_page(title: &str, content: &str) -> String {
    let app_styles = APP_STYLES;
    format!(
        r#"<!doctype html>
<html lang="en" data-theme="light">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>{title}</title>
    <style>{app_styles}</style>
    <style>
      :root {{
        color-scheme: light dark;
        --bg: #f6f7fb;
        --fg: #1b1f2a;
        --muted: #5a6375;
        --card: #ffffff;
        --border: #dfe3ee;
        --accent: #4f7cff;
      }}

      html[data-theme="dark"] {{
        --bg: #0f1116;
        --fg: #e9ecf4;
        --muted: #a8b0c0;
        --card: #171b24;
        --border: #2a3140;
        --accent: #84a8ff;
      }}

      html[data-theme="light"] {{
        --bg: #f6f7fb;
        --fg: #1b1f2a;
        --muted: #5a6375;
        --card: #ffffff;
        --border: #dfe3ee;
        --accent: #4f7cff;
      }}

      * {{ box-sizing: border-box; }}

      body {{
        margin: 0;
        font-family: Inter, ui-sans-serif, system-ui, -apple-system, Segoe UI, Roboto, Helvetica, Arial, sans-serif;
        background: var(--bg);
        color: var(--fg);
      }}

      .topbar {{
        position: sticky;
        top: 0;
        z-index: 1;
        background: color-mix(in srgb, var(--bg) 90%, transparent);
        backdrop-filter: blur(6px);
        border-bottom: 1px solid var(--border);
      }}

      .topbar-inner {{
        max-width: 960px;
        margin: 0 auto;
        padding: 0.75rem 1rem;
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 0.75rem;
      }}

      .brand {{
        font-weight: 700;
        text-decoration: none;
        color: var(--fg);
      }}

      .actions {{
        display: flex;
        align-items: center;
        gap: 0.5rem;
      }}

      .link,
      .theme-toggle {{
        border: 1px solid var(--border);
        background: var(--card);
        color: var(--fg);
        border-radius: 999px;
        padding: 0.45rem 0.8rem;
        font-size: 0.92rem;
        text-decoration: none;
      }}

      .theme-toggle {{ cursor: pointer; }}

      .container {{
        max-width: 960px;
        margin: 0 auto;
        padding: 1.25rem 1rem 2rem;
      }}

      .hero {{
        margin-top: 4vh;
        background: var(--card);
        border: 1px solid var(--border);
        border-radius: 16px;
        padding: clamp(1.1rem, 3vw, 2rem);
      }}

      .eyebrow {{
        margin: 0 0 0.5rem;
        color: var(--muted);
      }}

      h1 {{
        margin: 0;
        line-height: 1.1;
        font-size: clamp(1.7rem, 7vw, 3.2rem);
      }}

      h2 {{
        margin: 0;
        line-height: 1.2;
      }}

      h2 a {{
        color: var(--fg);
      }}

      .lead {{
        margin: 0.9rem 0 0;
        color: var(--muted);
        max-width: 60ch;
      }}

      .filters {{
        margin-top: 1rem;
        display: flex;
        flex-wrap: wrap;
        gap: 0.35rem;
      }}

      .posts {{
        margin-top: 1rem;
        display: grid;
        gap: 0.85rem;
      }}

      .post-card {{
        background: var(--card);
        border: 1px solid var(--border);
        border-radius: 14px;
        padding: 1rem;
      }}

      .post-body {{
        margin-top: 1rem;
        background: var(--card);
        border: 1px solid var(--border);
        border-radius: 14px;
        padding: 1rem;
        overflow-wrap: anywhere;
      }}

      .tags {{
        margin-top: 0.65rem;
        display: flex;
        flex-wrap: wrap;
        gap: 0.35rem;
      }}

      .tag {{
        border: 1px solid var(--border);
        background: var(--bg);
        border-radius: 999px;
        padding: 0.1rem 0.5rem;
        font-size: 0.82rem;
        color: var(--muted);
        text-decoration: none;
      }}

      .tag.active {{
        border-color: var(--accent);
        color: var(--accent);
      }}

      .status-backlog {{ border-color: #c6a700; color: #8a7200; }}
      .status-ongoing {{ border-color: #2e6bff; color: #2e6bff; }}
      .status-done {{ border-color: #238a3b; color: #238a3b; }}
    </style>
  </head>
  <body>
    <header class="topbar">
      <div class="topbar-inner">
        <a class="brand" href="/">Narbuto</a>
        <nav class="actions">
          <a class="link btn btn-ghost btn-sm" href="/journal">Journal</a>
          <button class="theme-toggle btn btn-sm" type="button" id="theme-toggle">Theme: System</button>
        </nav>
      </div>
    </header>

    <main class="container">
      {content}
    </main>

    <script>
      (() => {{
        const key = "narbuto.theme";
        const root = document.documentElement;
        const btn = document.getElementById("theme-toggle");
        const labels = {{ system: "System", light: "Light", dark: "Dark" }};
        const cycle = {{ system: "light", light: "dark", dark: "system" }};

        function readStoredTheme() {{
          try {{
            const value = localStorage.getItem(key);
            if (value === "light" || value === "dark" || value === "system") {{
              return value;
            }}
          }} catch (_) {{}}
          return "system";
        }}

        function persistTheme(theme) {{
          try {{
            localStorage.setItem(key, theme);
          }} catch (_) {{}}
        }}

        function apply(theme) {{
          const resolved = theme === "system"
            ? (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light")
            : theme;
          root.setAttribute("data-theme", resolved);
          if (btn) {{
            btn.textContent = "Theme: " + labels[theme];
          }}
        }}

        apply(readStoredTheme());

        if (btn) {{
          btn.addEventListener("click", () => {{
            const current = root.getAttribute("data-theme") || "system";
            const next = cycle[current] || "system";
            persistTheme(next);
            apply(next);
          }});
        }}
      }})();
    </script>
  </body>
</html>"#
    )
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_theme_persistence_script() {
        let html = render_landing_page();
        assert!(html.contains("narbuto.theme"));
        assert!(html.contains("localStorage.getItem"));
        assert!(html.contains("localStorage.setItem"));
    }
}
