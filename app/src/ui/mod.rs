use crate::domain::Post;

const APP_STYLES: &str = include_str!("styles.generated.css");
const DEFAULT_THEMES: &[&str] = &["light", "dark"];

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
        <section class="hero min-h-[40vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm">
          <div class="max-w-2xl space-y-4">
            <p class="badge badge-outline">Welcome</p>
            <h1 class="text-4xl font-bold tracking-tight md:text-6xl">life is under construction</h1>
            <p>
              Building in public. Shipping slowly. Learning constantly.
            </p>
          </div>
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
            <section class="hero min-h-[30vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm">
              <div class="max-w-2xl space-y-4">
                <p class="badge badge-outline">Journal</p>
                <h1 class="text-4xl font-bold tracking-tight">Posts are coming soon</h1>
                <p>
                  Content sync is still warming up. Please check back in a moment.
                </p>
              </div>
            </section>
            "#,
        );
    }

    let tags = collect_filter_tags(all_posts);
    let filters = render_filter_links(&tags, selected_tag);

    let entries = if posts.is_empty() {
        let selected = escape_html(selected_tag.unwrap_or(""));
        format!(
            r#"<article class="card border border-base-300 bg-base-100 shadow-sm">
  <div class="card-body gap-3">
    <h2 class="card-title">No posts for this filter</h2>
    <p>Filtering by tag <code>{selected}</code> returned no results.</p>
    <div class="card-actions"><a class="btn btn-sm btn-primary" href="/journal">Clear filter</a></div>
  </div>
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
                .map(|tag| {
                    format!(
                        "<span class=\"badge badge-outline\">{}</span>",
                        escape_html(tag)
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");

            entries.push_str(&format!(
                r#"<article class="card border border-base-300 bg-base-100 shadow-sm">
  <div class="card-body gap-3">
    <p class="text-sm">{date}</p>
    <h2 class="card-title text-2xl"><a class="link link-hover" href="/journal/{slug}">{title}</a></h2>
    <p>{summary}</p>
    <div class="flex flex-wrap items-center gap-2"><span class="badge {status_class}">{status}</span> {tags}</div>
  </div>
</article>"#,
                status_class = status_badge_class(status)
            ));
        }
        entries
    };

    let filter_message = selected_tag
        .map(|tag| {
            format!(
                r#"<p class="text-sm">Filtering by tag: <code>{}</code></p>"#,
                escape_html(tag)
            )
        })
        .unwrap_or_default();

    render_page(
        "Journal",
        &format!(
            r#"
            <section class="hero min-h-[26vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm">
              <div class="max-w-2xl space-y-4">
                <p class="badge badge-outline">Journal</p>
                <h1 class="text-4xl font-bold tracking-tight">Project notes</h1>
                <p>Build logs pulled from GitHub project markdown.</p>
                {filter_message}
              </div>
            </section>
            <nav class="mt-4 flex flex-wrap gap-2">{filters}</nav>
            <section class="mt-4 grid gap-4">{entries}</section>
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
                .map(|tag| {
                    format!(
                        "<span class=\"badge badge-outline\">{}</span>",
                        escape_html(tag)
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");

            render_page(
                &format!("Journal · {title}"),
                &format!(
                    r#"
            <section class="hero min-h-[24vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm">
              <div class="max-w-2xl space-y-4">
                <p class="text-sm">{date}</p>
                <h1 class="text-4xl font-bold tracking-tight">{title}</h1>
                <p>{summary}</p>
                <div class="flex flex-wrap items-center gap-2"><span class="badge {status_class}">{status}</span> {tags}</div>
              </div>
            </section>
            <article class="card mt-4 border border-base-300 bg-base-100 shadow-sm"><div class="card-body">{}</div></article>
            "#,
                    post.body_html,
                    status_class = status_badge_class(status)
                ),
            )
        }
        None => {
            let safe_slug = escape_html(slug);
            render_page(
                "Journal · Not found",
                &format!(
                    r#"
            <section class="hero min-h-[24vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm">
              <div class="max-w-2xl space-y-4">
                <p class="badge badge-outline">Journal</p>
                <h1 class="text-4xl font-bold tracking-tight">Post not found</h1>
                <p>No post exists for slug <code>{safe_slug}</code>.</p>
              </div>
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
        "btn btn-sm btn-primary"
    } else {
        "btn btn-sm btn-outline"
    };
    links.push_str(&format!(
        "<a class=\"{all_class}\" href=\"/journal\">all</a>"
    ));

    for tag in tags {
        let class = if selected_tag == Some(tag.as_str()) {
            "btn btn-sm btn-primary"
        } else {
            "btn btn-sm btn-outline"
        };
        links.push_str(&format!(
            "<a class=\"{class}\" href=\"/journal?tag={tag}\">{tag}</a>",
            tag = escape_html(tag)
        ));
    }

    links
}

fn status_badge_class(status: &str) -> &'static str {
    match status {
        "backlog" => "badge-warning",
        "ongoing" => "badge-info",
        "done" => "badge-success",
        _ => "badge-neutral",
    }
}

fn render_page(title: &str, content: &str) -> String {
    let app_styles = APP_STYLES;
    let available_themes = configured_theme_names();
    let theme_names = theme_names_json(&available_themes);
    let default_theme = default_theme_name(&available_themes);

    format!(
        r#"<!doctype html>
<html lang="en" data-theme="light">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>{title}</title>
    <style>{app_styles}</style>
  </head>
  <body class="min-h-screen bg-base-200">
    <header class="sticky top-0 z-10 border-b border-base-300 bg-base-100/90 backdrop-blur">
      <div class="navbar mx-auto max-w-5xl px-4">
        <div class="flex-1">
          <a class="btn btn-ghost px-0 text-xl normal-case" href="/">Narbuto</a>
        </div>
        <nav class="flex-none items-center gap-2">
          <a class="btn btn-ghost btn-sm" href="/journal">Journal</a>
          <select class="select select-bordered select-sm w-44" id="theme-select" aria-label="Theme selector"></select>
        </nav>
      </div>
    </header>

    <main class="mx-auto w-full max-w-5xl px-4 py-6">
      {content}
    </main>

    <script>
      (() => {{
        const key = "narbuto.theme";
        const root = document.documentElement;
        const select = document.getElementById("theme-select");
        const availableThemes = {theme_names};
        const defaultTheme = "{default_theme}";
        const labels = Object.fromEntries(availableThemes.map((theme) => [
          theme,
          theme.charAt(0).toUpperCase() + theme.slice(1),
        ]));
        labels.system = "System";

        function readStoredTheme() {{
          try {{
            const value = localStorage.getItem(key);
            if (value === "system" || availableThemes.includes(value)) {{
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

        function resolveTheme(theme) {{
          if (theme === "system") {{
            const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
            return prefersDark && availableThemes.includes("dark") ? "dark" : defaultTheme;
          }}

          return availableThemes.includes(theme) ? theme : defaultTheme;
        }}

        function apply(themePreference) {{
          const resolvedTheme = resolveTheme(themePreference);
          root.setAttribute("data-theme", resolvedTheme);
          root.dataset.themePreference = themePreference;

          if (select) {{
            select.value = themePreference;
          }}
        }}

        if (select) {{
          const options = ["system", ...availableThemes];
          select.innerHTML = options
            .map((theme) => `<option value="${{theme}}">${{labels[theme] || theme}}</option>`)
            .join("");

          select.addEventListener("change", () => {{
            const nextTheme = select.value || "system";
            persistTheme(nextTheme);
            apply(nextTheme);
          }});
        }}

        apply(readStoredTheme());
      }})();
    </script>
  </body>
</html>"#
    )
}

fn configured_theme_names() -> Vec<String> {
    let mut themes = DEFAULT_THEMES
        .iter()
        .map(|theme| (*theme).to_string())
        .collect::<Vec<_>>();

    if let Ok(configured) = std::env::var("NARBUTO_THEMES") {
        for item in configured.split(',') {
            let theme = item.trim().to_ascii_lowercase();
            if is_valid_theme_name(&theme) && !themes.contains(&theme) {
                themes.push(theme);
            }
        }
    }

    themes
}

fn is_valid_theme_name(theme: &str) -> bool {
    !theme.is_empty()
        && theme
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn default_theme_name(themes: &[String]) -> String {
    if themes.iter().any(|theme| theme == "light") {
        "light".to_string()
    } else {
        themes
            .first()
            .cloned()
            .unwrap_or_else(|| "light".to_string())
    }
}

fn theme_names_json(themes: &[String]) -> String {
    let names = themes
        .iter()
        .map(|theme| format!("\"{}\"", theme))
        .collect::<Vec<_>>()
        .join(",");

    format!("[{names}]")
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
        assert!(html.contains("theme-select"));
    }
}
