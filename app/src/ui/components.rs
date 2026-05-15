use dioxus::prelude::*;

use super::theme::{configured_theme_names, default_theme_name, theme_names_json};

const APP_STYLES: &str = include_str!("styles.generated.css");
const JOURNAL_CONTENT_STYLES: &str = include_str!("journal-content.css");
const HEADER_LAYOUT_STYLES: &str = include_str!("header-layout.css");

const FOOTER_OWNER_TEXT: &str = "© Simonas Narbutas 2026";
// Credit policy (feature 009): keep footer minimal by default.
// Dioxus/Tailwind/DaisyUI do not require in-app UI attribution for this app context,
// so we only render framework credits if policy is explicitly switched on.
const FOOTER_SHOW_FRAMEWORK_CREDITS: bool = false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderSection {
    Home,
    Journal,
}

pub fn render_document(title: &str, content: &str, active_section: HeaderSection) -> String {
    let safe_title = escape_html(title);
    let app_styles = APP_STYLES;
    let journal_content_styles = JOURNAL_CONTENT_STYLES;
    let header_layout_styles = HEADER_LAYOUT_STYLES;
    let available_themes = configured_theme_names();
    let theme_names = theme_names_json(&available_themes);
    let default_theme = default_theme_name(&available_themes);
    let theme_script = theme_script(&theme_names, &default_theme);

    let body = dioxus_ssr::render_element(rsx! {
        body { class: "min-h-screen bg-base-200",
            Header { active_section }
            main {
                class: "mx-auto w-full max-w-5xl px-4 py-6",
                dangerous_inner_html: "{content}"
            }
            footer { class: "border-t border-base-300 bg-base-100/80",
                div { class: "mx-auto w-full max-w-5xl px-4 py-4 text-center text-sm text-base-content/70",
                    p { "{FOOTER_OWNER_TEXT}" }
                    if FOOTER_SHOW_FRAMEWORK_CREDITS {
                        p { class: "mt-1", "Built with Dioxus, Tailwind CSS, and DaisyUI" }
                    }
                }
            }
            script { dangerous_inner_html: "{theme_script}" }
        }
    });

    format!(
        "<!doctype html><html lang=\"en\" data-theme=\"light\"><head><meta charset=\"utf-8\" /><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" /><title>{safe_title}</title><style>{app_styles}</style><style>{journal_content_styles}</style><style>{header_layout_styles}</style></head>{body}</html>"
    )
}

#[component]
fn Header(active_section: HeaderSection) -> Element {
    let home_active = active_section == HeaderSection::Home;
    let journal_active = active_section == HeaderSection::Journal;

    rsx! {
        header { class: "sticky top-0 z-10 border-b border-base-300 bg-base-100/90 backdrop-blur",
            div { class: "narbuto-header-shell",
                div { class: "narbuto-header-left",
                    a {
                        class: header_link_class(home_active),
                        href: "/",
                        "aria-current": if home_active { "page" } else { "false" },
                        "Simonas Narbutas"
                    }
                }
                nav { class: "narbuto-header-right", "aria-label": "Primary",
                    a {
                        class: "narbuto-header-link",
                        href: "/#about",
                        "aria-current": "false",
                        "About"
                    }
                    a {
                        class: "narbuto-header-link",
                        href: "/#contact",
                        "aria-current": "false",
                        "Contact"
                    }
                    a {
                        class: header_link_class(journal_active),
                        href: "/journal",
                        "aria-current": if journal_active { "page" } else { "false" },
                        "Journal"
                    }
                    ThemeSelector {}
                }
            }
        }
    }
}

#[component]
fn ThemeSelector() -> Element {
    rsx! {
        div { class: "narbuto-theme-selector",
            label { class: "narbuto-theme-label", "for": "theme-select", "aria-hidden": "true", "🎨" }
            select {
                class: "select select-bordered select-sm w-44",
                id: "theme-select",
                "aria-label": "Theme selector",
            }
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

fn header_link_class(active: bool) -> &'static str {
    if active {
        "narbuto-header-link is-active"
    } else {
        "narbuto-header-link"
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
