pub const DEFAULT_THEMES: &[&str] = &["light", "dark"];

pub fn configured_theme_names() -> Vec<String> {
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

pub fn default_theme_name(themes: &[String]) -> String {
    if themes.iter().any(|theme| theme == "light") {
        "light".to_string()
    } else {
        themes
            .first()
            .cloned()
            .unwrap_or_else(|| "light".to_string())
    }
}

pub fn theme_names_json(themes: &[String]) -> String {
    let names = themes
        .iter()
        .map(|theme| format!("\"{}\"", theme))
        .collect::<Vec<_>>()
        .join(",");

    format!("[{names}]")
}

fn is_valid_theme_name(theme: &str) -> bool {
    !theme.is_empty()
        && theme
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}
