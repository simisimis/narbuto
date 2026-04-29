use crate::{content::ContentStore, ui::UiState};

#[derive(Debug, Default)]
pub struct WebApp {
    pub content: ContentStore,
    pub ui: UiState,
}

impl WebApp {
    #[must_use]
    pub fn new(content: ContentStore, ui: UiState) -> Self {
        Self { content, ui }
    }
}
