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

    #[test]
    fn landing_page_marks_narbuto_as_active_and_shows_palette_selector() {
        let html = render_landing_page();
        assert!(html.contains("href=\"/\" aria-current=\"page\""));
        assert!(html.contains("href=\"/journal\" aria-current=\"false\""));
        assert!(html.contains("for=\"theme-select\" aria-hidden=\"true\">🎨</label>"));
        assert!(html.contains("aria-label=\"Theme selector\""));
    }

    #[test]
    fn journal_pages_mark_journal_as_active() {
        let html = render_journal_list_page(&[], &[], None);
        assert!(html.contains("href=\"/journal\" aria-current=\"page\""));
        assert!(html.contains("href=\"/\" aria-current=\"false\""));
    }
}
