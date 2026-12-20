//! Shared search-engine logic for Arelz.
//! Used by the Leptos UI (WebAssembly), the Tauri app, and the Android JNI bridge.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Engine {
    pub name: &'static str,
    /// True when the engine searches by image URL rather than by text.
    pub needs_image_url: bool,
    prefix: &'static str,
}

pub const ENGINES: &[Engine] = &[
    Engine { name: "Brave", needs_image_url: false, prefix: "https://search.brave.com/search?q=" },
    Engine { name: "Google", needs_image_url: false, prefix: "https://www.google.com/search?q=" },
    Engine { name: "Microsoft (Bing)", needs_image_url: false, prefix: "https://www.bing.com/search?q=" },
    Engine { name: "Ecosia", needs_image_url: false, prefix: "https://www.ecosia.org/search?q=" },
    Engine { name: "DuckDuckGo", needs_image_url: false, prefix: "https://duckduckgo.com/?q=" },
    Engine { name: "Yandex Images", needs_image_url: false, prefix: "https://yandex.com/images/search?text=" },
    Engine { name: "Google Lens", needs_image_url: true, prefix: "https://lens.google.com/uploadbyurl?url=" },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    UnknownEngine,
    EmptyQuery,
    ImageUrlRequired,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownEngine => write!(f, "unknown search engine"),
            Error::EmptyQuery => write!(f, "search text is empty"),
            Error::ImageUrlRequired => write!(f, "this engine needs a full image URL starting with https://"),
        }
    }
}

impl std::error::Error for Error {}

/// Turns the chosen engine and the typed text into a search URL.
pub fn build_url(index: usize, query: &str) -> Result<String, Error> {
    let engine = ENGINES.get(index).ok_or(Error::UnknownEngine)?;
    let q = query.trim();
    if q.is_empty() {
        return Err(Error::EmptyQuery);
    }
    if engine.needs_image_url && !(q.starts_with("https://") || q.starts_with("http://")) {
        return Err(Error::ImageUrlRequired);
    }
    let encoded: String = url::form_urlencoded::byte_serialize(q.as_bytes()).collect();
    Ok(format!("{}{}", engine.prefix, encoded))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_text_query() {
        assert_eq!(
            build_url(0, "rust lang").unwrap(),
            "https://search.brave.com/search?q=rust+lang"
        );
    }

    #[test]
    fn rejects_empty_query() {
        assert_eq!(build_url(0, "   "), Err(Error::EmptyQuery));
    }

    #[test]
    fn lens_requires_image_url() {
        assert_eq!(build_url(6, "cats"), Err(Error::ImageUrlRequired));
        assert!(build_url(6, "https://example.com/cat.jpg").is_ok());
    }

    #[test]
    fn unknown_engine_is_rejected() {
        assert_eq!(build_url(99, "x"), Err(Error::UnknownEngine));
    }
}
