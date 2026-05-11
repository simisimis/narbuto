mod components;
mod pages;
mod theme;

pub use pages::{render_journal_list_page, render_journal_post_page, render_landing_page};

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
