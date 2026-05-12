use dioxus::prelude::*;

use super::theme::{configured_theme_names, default_theme_name, theme_names_json};

const APP_STYLES: &str = include_str!("styles.generated.css");
const JOURNAL_CONTENT_STYLES: &str = include_str!("journal-content.css");

pub fn render_document(title: &str, content: &str) -> String {
    let safe_title = escape_html(title);
    let app_styles = APP_STYLES;
    let journal_content_styles = JOURNAL_CONTENT_STYLES;
    let available_themes = configured_theme_names();
    let theme_names = theme_names_json(&available_themes);
    let default_theme = default_theme_name(&available_themes);
    let theme_script = theme_script(&theme_names, &default_theme);

    let body = dioxus_ssr::render_element(rsx! {
        body { class: "min-h-screen bg-base-200",
            Header {}
            main {
                class: "mx-auto w-full max-w-5xl px-4 py-6",
                dangerous_inner_html: "{content}"
            }
            script { dangerous_inner_html: "{theme_script}" }
        }
    });

    format!(
        "<!doctype html><html lang=\"en\" data-theme=\"light\"><head><meta charset=\"utf-8\" /><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" /><title>{safe_title}</title><style>{app_styles}</style><style>{journal_content_styles}</style></head>{body}</html>"
    )
}

#[component]
fn Header() -> Element {
    rsx! {
        header { class: "sticky top-0 z-10 border-b border-base-300 bg-base-100/90 backdrop-blur",
            div { class: "navbar mx-auto max-w-5xl px-4",
                div { class: "flex-1",
                    a { class: "btn btn-ghost px-0 text-xl normal-case", href: "/", "Narbuto" }
                }
                nav { class: "flex-none items-center gap-2",
                    a { class: "btn btn-ghost btn-sm", href: "/journal", "Journal" }
                    ThemeSelector {}
                }
            }
        }
    }
}

#[component]
fn ThemeSelector() -> Element {
    rsx! {
        select {
            class: "select select-bordered select-sm w-44",
            id: "theme-select",
            "aria-label": "Theme selector",
        }
    }
}

#[component]
pub fn StatusBadge(status: String) -> Element {
    let class = status_badge_class(&status);

    rsx! {
        span { class: "badge {class}", "{status}" }
    }
}

#[component]
pub fn FilterLinks(tags: Vec<String>, selected_tag: Option<String>) -> Element {
    rsx! {
        nav { class: "mt-4 flex flex-wrap gap-2",
            a {
                class: if selected_tag.is_none() { "btn btn-sm btn-primary" } else { "btn btn-sm btn-outline" },
                href: "/journal",
                "all"
            }
            for tag in tags {
                a {
                    class: if selected_tag.as_deref() == Some(tag.as_str()) { "btn btn-sm btn-primary" } else { "btn btn-sm btn-outline" },
                    href: format!("/journal?tag={tag}"),
                    "{tag}"
                }
            }
        }
    }
}

pub fn status_badge_class(status: &str) -> &'static str {
    match status {
        "backlog" => "badge-warning",
        "ongoing" => "badge-info",
        "done" => "badge-success",
        _ => "badge-neutral",
    }
}

pub fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn theme_script(theme_names: &str, default_theme: &str) -> String {
    format!(
        r#"(() => {{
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
}})();"#
    )
}
