use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
const THEME_STORAGE_KEY: &str = "monoxus-theme";

/// Visual color scheme mode for the documentation site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    #[cfg(any(target_arch = "wasm32", feature = "native"))]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Shared context holding the active theme signal.
///
/// Stored as `Option<ThemeMode>` so SSR and initial WASM hydration frame 0 both evaluate
/// identically (`None` -> `ThemeMode::Light`, `is_dark() == false`) before post-hydration
/// `use_effect` resolves the browser's `localStorage` / `prefers-color-scheme` preference.
#[derive(Clone, Copy)]
pub struct ThemeContext(pub Signal<Option<ThemeMode>>);

impl ThemeContext {
    pub fn mode(&self) -> ThemeMode {
        (self.0)().unwrap_or(ThemeMode::Light)
    }

    pub fn is_dark(&self) -> bool {
        self.mode().is_dark()
    }

    #[allow(dead_code)]
    pub fn set(&mut self, mode: ThemeMode) {
        self.0.set(Some(mode));
        apply_theme_class_to_dom(mode);
        persist_theme_to_storage(mode);
    }

    pub fn toggle(&mut self) {
        let current = (self.0)().unwrap_or_else(read_initial_theme);
        let next = current.toggle();
        self.set(next);
    }
}

/// Provides light/dark theme state synchronized with `localStorage` and `<html>` `.dark`.
#[component]
pub fn ThemeProvider(children: Element) -> Element {
    #[allow(unused_mut)]
    let mut theme_signal: Signal<Option<ThemeMode>> = use_signal(|| None);

    use_effect(move || {
        #[cfg(any(target_arch = "wasm32", feature = "native"))]
        {
            match theme_signal() {
                None => {
                    let initial = read_initial_theme();
                    theme_signal.set(Some(initial));
                }
                Some(mode) => {
                    apply_theme_class_to_dom(mode);
                }
            }
        }
    });

    use_context_provider(|| ThemeContext(theme_signal));

    rsx! {
        {children}
    }
}

/// Consumes the active [`ThemeContext`].
pub fn use_theme() -> ThemeContext {
    use_context::<ThemeContext>()
}

/// Copies `text` to the browser clipboard when running on `wasm32`.
pub fn copy_to_clipboard(text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            let _ = window.navigator().clipboard().write_text(text);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = text;
    }
}

fn read_initial_theme() -> ThemeMode {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(saved)) = storage.get_item(THEME_STORAGE_KEY) {
                    return match saved.as_str() {
                        "dark" => ThemeMode::Dark,
                        _ => ThemeMode::Light,
                    };
                }
            }
            if let Ok(Some(mql)) = window.match_media("(prefers-color-scheme: dark)") {
                if mql.matches() {
                    return ThemeMode::Dark;
                }
            }
        }
    }
    ThemeMode::Light
}

fn apply_theme_class_to_dom(mode: ThemeMode) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;

        if let Some(window) = web_sys::window() {
            if let Some(document) = window.document() {
                if let Some(root) = document.document_element() {
                    let class_list = root.class_list();
                    if mode.is_dark() {
                        let _ = class_list.add_1("dark");
                    } else {
                        let _ = class_list.remove_1("dark");
                    }
                    if let Ok(html) = root.dyn_into::<web_sys::HtmlElement>() {
                        let _ = html.style().set_property("color-scheme", mode.as_str());
                    }
                }
            }
        }
    }
    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    {
        if let Some(doc) = oxidase::dom::Document::current()
            && let Some(html) = doc.query_selector("html")
        {
            let existing = html.get_attribute("class").unwrap_or_default();
            let mut classes: Vec<&str> = existing
                .split_whitespace()
                .filter(|c| *c != "dark")
                .collect();
            if mode.is_dark() {
                classes.push("dark");
            }
            if classes.is_empty() {
                html.remove_attribute("class");
            } else {
                html.set_attribute("class", &classes.join(" "));
            }
            let _ = html.set_style_property("color-scheme", mode.as_str());
        }
    }
    #[cfg(not(any(target_arch = "wasm32", feature = "native")))]
    {
        let _ = mode;
    }
}

fn persist_theme_to_storage(mode: ThemeMode) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item(THEME_STORAGE_KEY, mode.as_str());
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mode;
    }
}
