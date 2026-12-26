pub use monoxus_site::api_schema;
pub use monoxus_site::docs_data;
pub use monoxus_site::highlight;
pub use monoxus_site::stories;
mod components;
mod pages;
mod routes;
mod theme;

use dioxus::prelude::*;
use monoxus::Tooltip;

use crate::routes::Route;
#[cfg(feature = "server")]
use crate::routes::all_static_routes;

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#[component]
fn NativeHostedApp() -> Element {
    oxidase::launch::ensure_document_context();

    let window = dioxus_native::use_window();
    use_hook(|| {
        let w = window.clone();
        std::rc::Rc::new(oxidase::launch::bind_host_redraw_requester(move || {
            w.request_redraw();
        }))
    });

    dioxus_native::use_window_event(move |event, _target| match event {
        dioxus_native::winit::event::WindowEvent::RedrawRequested => {
            oxidase::launch::step_hosted_frame();
        }
        dioxus_native::winit::event::WindowEvent::Occluded(occluded) => {
            oxidase::dom::document().set_document_hidden(*occluded);
        }
        dioxus_native::winit::event::WindowEvent::Focused(true) => {
            oxidase::dom::document().dispatch_window_focus();
        }
        dioxus_native::winit::event::WindowEvent::Focused(false) => {
            oxidase::dom::document().dispatch_window_blur();
        }
        dioxus_native::winit::event::WindowEvent::SurfaceResized(_) => {
            oxidase::dom::document().dispatch_window_resize();
        }
        _ => {}
    });

    rsx! {
        style { {include_str!("../assets/tailwind.css")} }
        oxidase::launch::HostedRootWrapper {
            blitz_host::BlitzHost {
                App {}
            }
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#[component]
fn NativeStyleShell(children: Element) -> Element {
    let theme = crate::theme::use_theme();
    let root_class = if theme.is_dark() {
        "dark bg-background text-foreground font-sans antialiased min-h-screen"
    } else {
        "bg-background text-foreground font-sans antialiased min-h-screen"
    };

    rsx! {
        div {
            class: "{root_class}",
            {children}
        }
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
fn main() {
    blitz_host::init_if_debug("monoxus-site", env!("CARGO_PKG_VERSION"));
    let mut window_attributes = dioxus_native::WindowAttributes::default()
        .with_title("Monoxus Site (Blitz Native)")
        .with_surface_size(dioxus_native::winit::dpi::LogicalSize::new(1440.0, 900.0));
    let hidden = std::env::var("BLITZ_HOST_HIDDEN").as_deref() == Ok("1")
        || std::env::var("BLITZ_HEADLESS").as_deref() == Ok("1");
    if hidden {
        window_attributes = window_attributes.with_visible(false).with_active(false);
    } else if std::env::var("BLITZ_HOST_NO_ACTIVATE").as_deref() == Ok("1") {
        window_attributes = window_attributes.with_active(false);
    }
    let config = dioxus_native::Config::default().with_window_attributes(window_attributes);
    dioxus_native::launch_cfg(NativeHostedApp, vec![], vec![Box::new(config)]);
}

#[cfg(not(any(feature = "server", feature = "native")))]
fn main() {
    dioxus::launch(App);
}

#[cfg(feature = "server")]
fn main() {
    dioxus::server::serve(|| async move {
        use std::sync::Arc;

        use dioxus::server::{
            DioxusRouterExt, IncrementalRendererConfig, ServeConfig,
            axum::{
                Router,
                extract::Request,
                middleware::{self, Next},
                response::Response,
            },
        };

        let config = ServeConfig::builder().incremental(
            IncrementalRendererConfig::new()
                .static_dir(static_dir())
                .clear_cache(true),
        );

        // Serialize SSR route renders (1 permit) to avoid a dioxus-core 0.8.0-alpha.3
        // thread-local Runtime race when SsrRendererPool multiplexes multiple VirtualDoms
        // on the same LocalSet thread during concurrent `dx build --ssg` pre-rendering.
        let gate = Arc::new(tokio::sync::Semaphore::new(1));
        let router = Router::new()
            .serve_dioxus_application(config, App)
            .layer(middleware::from_fn(move |req: Request, next: Next| {
                let gate = gate.clone();
                async move {
                    let _permit = gate.acquire_owned().await.expect("ssr gate open");
                    let res: Response = next.run(req).await;
                    res
                }
            }));

        Ok(router)
    });
}

#[cfg(feature = "server")]
fn static_dir() -> std::path::PathBuf {
    std::env::current_exe()
        .expect("current_exe")
        .parent()
        .expect("current_exe parent")
        .join("public")
}

#[server(endpoint = "static_routes")]
async fn static_routes() -> ServerFnResult<Vec<String>> {
    Ok(all_static_routes())
}

#[component]
fn App() -> Element {
    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
    let routed_content = rsx! {
        NativeStyleShell {
            Router::<Route> {}
        }
    };

    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
    let routed_content = rsx! {
        Router::<Route> {}
    };

    rsx! {
        if cfg!(not(feature = "native")) {
            document::Link {
                rel: "icon",
                href: asset!("/assets/favicon.svg"),
            }
            document::Stylesheet {
                href: asset!("/assets/tailwind.css"),
            }
        }
        Tooltip::Provider {
            delay_duration: 250,
            skip_delay_duration: 150,
            crate::theme::ThemeProvider {
                {routed_content}
            }
        }
    }
}
