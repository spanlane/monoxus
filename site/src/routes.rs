#[cfg(debug_assertions)]
use std::str::FromStr;

use dioxus::prelude::*;

use crate::components::DocsLayout;
use crate::pages::{ComponentDocPage, GuideDoc, Home, NotFound, OverviewDoc, Preview, Storybooxus};
#[cfg(debug_assertions)]
use crate::theme::use_theme;
#[cfg(any(feature = "server", test))]
use crate::api_schema::all_component_docs;
#[cfg(any(feature = "server", test))]
use crate::docs_data::all_markdown_docs;
#[cfg(any(feature = "server", test))]
use crate::stories::all_stories;

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[layout(RootShell)]
        #[route("/")]
        Home {},
        #[route("/docs")]
        DocsIndex {},
        #[layout(DocsLayout)]
            #[route("/docs/overview/:slug")]
            OverviewDoc { slug: String },
            #[route("/docs/guides/:slug")]
            GuideDoc { slug: String },
            #[route("/docs/components/:slug")]
            ComponentDocPage { slug: String },
        #[end_layout]
        #[route("/storybooxus")]
        StorybooxusIndex {},
        #[route("/storybooxus/:slug?:..query")]
        Storybooxus { slug: String, query: String },
        #[route("/preview/:slug?:..query")]
        Preview { slug: String, query: String },
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

#[cfg(debug_assertions)]
#[component]
fn GuiDiffRouteJumper() -> Element {
    let navigator = use_navigator();
    let mut pending = use_signal(String::new);

    rsx! {
        input {
            r#type: "text",
            "data-gui-route-input": "",
            "aria-label": "GUI diff route jump",
            class: "sr-only",
            value: "{pending}",
            oninput: move |evt| {
                pending.set(evt.value());
            },
            onchange: move |evt| {
                let val = evt.value();
                pending.set(val.clone());
                if let Ok(route) = Route::from_str(val.trim()) {
                    navigator.push(route);
                }
            },
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Enter) {
                    let val = pending.read().clone();
                    if let Ok(route) = Route::from_str(val.trim()) {
                        navigator.push(route);
                    }
                }
            },
        }
    }
}

#[component]
fn RootShell() -> Element {
    #[cfg(debug_assertions)]
    let mut site_theme = use_theme();
    #[cfg(debug_assertions)]
    let is_dark = site_theme.is_dark();

    #[cfg(debug_assertions)]
    let gui_hooks = rsx! {
        GuiDiffRouteJumper {}
        button {
            r#type: "button",
            "data-gui-theme-toggle": "",
            "data-theme-mode": if is_dark { "dark" } else { "light" },
            class: "sr-only",
            onclick: move |_| site_theme.toggle(),
        }
    };
    #[cfg(not(debug_assertions))]
    let gui_hooks = rsx! {};

    rsx! {
        {gui_hooks}
        Outlet::<Route> {}
    }
}

/// Returns all canonical SSG routes (`/` + overview + guides + components + all
/// `/storybooxus/<slug>` workbench routes + `/404`), explicitly excluding `/docs` and
/// `/storybooxus` which are 308-redirected at the edge worker.
#[cfg(any(feature = "server", test))]
pub fn all_static_routes() -> Vec<String> {
    let stories = all_stories();
    let mut routes = Vec::with_capacity(55 + stories.len());
    routes.push("/".to_string());
    for doc in all_markdown_docs() {
        routes.push(format!("/docs/{}/{}", doc.section, doc.slug));
    }
    for comp in all_component_docs() {
        routes.push(format!("/docs/components/{}", comp.slug));
    }
    for story in stories {
        routes.push(format!("/storybooxus/{}", story.meta().slug));
    }
    routes.push("/404".to_string());
    routes
}

#[component]
pub fn DocsIndex() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        navigator.replace(Route::OverviewDoc {
            slug: "introduction".to_string(),
        });
    });

    rsx! {}
}

#[component]
pub fn StorybooxusIndex() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        navigator.replace(Route::Storybooxus {
            slug: String::from("button"),
            query: String::new(),
        });
    });

    rsx! {}
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::{Route, all_static_routes};

    #[test]
    fn storybooxus_and_preview_routes_parse_slug_and_query() {
        assert_eq!(
            Route::from_str("/storybooxus").ok(),
            Some(Route::StorybooxusIndex {})
        );
        assert_eq!(
            Route::from_str("/storybooxus/button").ok(),
            Some(Route::Storybooxus {
                slug: String::from("button"),
                query: String::new(),
            })
        );
        assert_eq!(
            Route::from_str("/storybooxus/select?preset=open&theme=dark").ok(),
            Some(Route::Storybooxus {
                slug: String::from("select"),
                query: String::from("preset=open&theme=dark"),
            })
        );
        assert_eq!(
            Route::from_str("/preview/button").ok(),
            Some(Route::Preview {
                slug: String::from("button"),
                query: String::new(),
            })
        );
        assert_eq!(
            Route::from_str("/preview/button?preset=disabled&theme=dark").ok(),
            Some(Route::Preview {
                slug: String::from("button"),
                query: String::from("preset=disabled&theme=dark"),
            })
        );
        assert_eq!(
            Route::from_str("/preview/select").ok(),
            Some(Route::Preview {
                slug: String::from("select"),
                query: String::new(),
            })
        );
        assert_eq!(
            Route::from_str("/preview/drawer").ok(),
            Some(Route::Preview {
                slug: String::from("drawer"),
                query: String::new(),
            })
        );
    }

    #[test]
    fn static_routes_covers_all_docs_and_storybooxus_routes_and_excludes_redirects() {
        let routes = all_static_routes();
        assert_eq!(routes.len(), 55 + crate::stories::all_stories().len());
        assert_eq!(routes.first().map(String::as_str), Some("/"));
        assert_eq!(routes.last().map(String::as_str), Some("/404"));
        assert!(!routes.iter().any(|r| r == "/docs"));
        assert!(!routes.iter().any(|r| r == "/storybooxus"));
        assert!(routes.iter().any(|r| r == "/docs/overview/introduction"));
        assert!(routes.iter().any(|r| r == "/docs/guides/styling"));
        assert!(routes.iter().any(|r| r == "/docs/components/popover"));
        assert!(routes.iter().any(|r| r == "/docs/components/drawer"));
        assert!(routes.iter().any(|r| r == "/docs/components/resizable"));
        assert!(routes.iter().any(|r| r == "/docs/components/carousel"));
        assert!(routes.iter().any(|r| r == "/storybooxus/button"));
        assert!(routes.iter().any(|r| r == "/storybooxus/dialog"));
        assert!(routes.iter().any(|r| r == "/storybooxus/select"));
        assert!(routes.iter().any(|r| r == "/storybooxus/drawer"));
    }
}
