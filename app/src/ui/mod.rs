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
        assert!(html.contains("requestAnimationFrame"));
        assert!(html.contains("prefers-reduced-motion"));
        assert!(html.contains("visibilitychange"));
        assert!(html.contains("drawFloor"));
        assert!(html.contains("pendingDispatches"));
        assert!(html.contains("piece.settled = true"));
        assert!(html.contains("piece.y += 1"));
    }

    #[test]
    fn landing_page_marks_home_as_active_and_shows_anchor_links() {
        let html = render_landing_page();
        assert!(html.contains("Simonas Narbutas"));
        assert!(html.contains("href=\"/\" aria-current=\"page\""));
        assert!(html.contains("href=\"/#about\" aria-current=\"false\""));
        assert!(html.contains("href=\"/#contact\" aria-current=\"false\""));
        assert!(html.contains("href=\"/journal\" aria-current=\"false\""));
        assert!(html.contains("id=\"about\""));
        assert!(html.contains("id=\"contact\""));
        assert!(html.contains("I build infrastructure, observability, and CI/CD systems across cloud and bare-metal environments."));
        assert!(html.contains("class=\"btn btn-primary\" href=\"/#contact\">Contact</a>"));
        assert!(html.contains("scroll-behavior:smooth"));
        assert!(!html.contains(">Portfolio<"));
        assert!(html.contains("id=\"landing-background-stage\""));
        assert!(html.contains("snap-y snap-mandatory"));
        assert!(html.contains("id=\"landing-headline-shell\""));
        assert!(html.contains("id=\"landing-canvas-mount\""));
        assert!(html.contains("src=\"/static/images/profile.jpg\""));
        assert!(html.contains("Profile photo of Simonas Narbutas"));
        assert!(html.contains("for=\"theme-select\" aria-hidden=\"true\">🎨</label>"));
        assert!(html.contains("aria-label=\"Theme selector\""));
        assert!(html.contains("© Simonas Narbutas 2026"));
        assert!(html.contains("text-center text-sm text-base-content/70"));
        assert!(!html.contains("Built with Dioxus, Tailwind CSS, and DaisyUI"));
    }

    #[test]
    fn journal_pages_mark_journal_as_active() {
        let html = render_journal_list_page(&[], &[], "simisimis/project-blog", None);
        assert!(html.contains("href=\"/journal\" aria-current=\"page\""));
        assert!(html.contains("href=\"/\" aria-current=\"false\""));
        assert!(html.contains("href=\"/#about\" aria-current=\"false\""));
        assert!(html.contains("href=\"/#contact\" aria-current=\"false\""));
    }
}
