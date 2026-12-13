use super::{ComponentDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const CAROUSEL_DOC: ComponentDoc = ComponentDoc {
    slug: "carousel",
    title: "Carousel",
    description: "Accessible slide region with previous/next controls, indicator tablist, pointer dragging, autoplay with hover/focus/visibility pause, and imperative CarouselApi.",
    keywords: "carousel slider slides autoplay gallery indicators previous next play-toggle embla",
    anatomy: "use monoxus::Carousel;\n\nrsx! {\n    Carousel::Root {\n        Carousel::Viewport {\n            Carousel::Content {\n                Carousel::Item { index: 0, \"Slide 1\" }\n                Carousel::Item { index: 1, \"Slide 2\" }\n            }\n        }\n        Carousel::Previous { \"Prev\" }\n        Carousel::Next { \"Next\" }\n        Carousel::PlayToggle { \"Autoplay\" }\n        Carousel::IndicatorGroup {\n            Carousel::Indicator { index: 0 }\n            Carousel::Indicator { index: 1 }\n        }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/carousel/mod.rs",
    aria_url: "https://www.w3.org/WAI/ARIA/apg/patterns/carousel/",
    aria_label: "WAI-ARIA Carousel Pattern",
    parts: &[
        PartDoc {
            name: "CarouselRoot",
            description: "Landmark region (`role=\"region\"`, `aria-roledescription=\"carousel\"`) coordinating slide selection, autoplay lifecycle, keyboard navigation, and CarouselApi context.",
            props: &[
                PropDoc { name: "opts", type_simple: "CarouselOptions", type_full: "Option<monoxus::carousel::CarouselOptions>", default: Some("CarouselOptions::default()"), required: false, description: "Full options struct (orientation, direction, align, slides_per_move, loop_slides, start_index, drag, autoplay, interval_ms, disabled)." },
                PropDoc { name: "orientation", type_simple: "CarouselOrientation", type_full: "Option<monoxus::carousel::CarouselOrientation> (Horizontal | Vertical)", default: Some("CarouselOrientation::Horizontal"), required: false, description: "Slide axis override." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<monoxus::foundation::shared::Direction> (Ltr | Rtl)", default: Some("Direction::Ltr"), required: false, description: "Reading direction override; falls back to DirectionProvider context." },
                PropDoc { name: "loop_slides", type_simple: "bool", type_full: "Option<bool>", default: Some("false"), required: false, description: "Wraps around seamlessly from the last slide to the first when true." },
                PropDoc { name: "disabled", type_simple: "bool", type_full: "Option<bool>", default: Some("false"), required: false, description: "Disables slide navigation, dragging, and autoplay." },
                PropDoc { name: "slide_count", type_simple: "usize", type_full: "Option<usize>", default: None, required: false, description: "Optional explicit slide count override when slides are virtualized." },
                PropDoc { name: "set_api", type_simple: "EventHandler<CarouselApi>", type_full: "Option<EventHandler<monoxus::carousel::CarouselApi>>", default: None, required: false, description: "Callback invoked once on mount with the imperative CarouselApi handle." },
                PropDoc { name: "on_select", type_simple: "EventHandler<usize>", type_full: "Option<EventHandler<usize>>", default: None, required: false, description: "Callback invoked whenever the active slide/snap index changes." },
                PropDoc { name: "on_key_down", type_simple: "EventHandler<KeyboardEvent>", type_full: "Option<EventHandler<KeyboardEvent>>", default: None, required: false, description: "Keydown handler chained on the carousel root." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Carousel track orientation." },
                DataAttrDoc { name: "data-playing", values: "\"\"", description: "Present while autoplay is enabled." },
                DataAttrDoc { name: "data-paused", values: "\"\"", description: "Present while autoplay is temporarily paused (hover, focus, hidden, or offscreen)." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled is true." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselViewport",
            description: "Overflow-clipped viewport capturing pointer drag gestures; automatically synthesized by Carousel::Content if omitted.",
            props: &[],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Carousel track orientation." },
                DataAttrDoc { name: "data-dragging", values: "\"\"", description: "Present while a pointer drag gesture is active." },
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when the carousel is disabled." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselContent",
            description: "Flex track that translates smoothly along the active orientation axis and sets aria-live based on autoplay state.",
            props: &[
                PropDoc { name: "viewport_class", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Class applied to the auto-synthesized viewport wrapper when Carousel::Viewport is omitted." },
                PropDoc { name: "viewport_style", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "Inline style applied to the auto-synthesized viewport wrapper when Carousel::Viewport is omitted." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Carousel track orientation." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselItem",
            description: "Individual slide container (`role=\"group\"`, `aria-roledescription=\"slide\"`) that automatically sets `inert` and `aria-hidden` when out of view.",
            props: &[
                PropDoc { name: "index", type_simple: "usize", type_full: "Option<usize>", default: None, required: false, description: "Optional explicit 0-based slide index; auto-assigned by registration order when omitted." },
                PropDoc { name: "in_view", type_simple: "bool", type_full: "Option<bool>", default: None, required: false, description: "Optional override for whether the slide is currently visible in the viewport." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Carousel track orientation." },
                DataAttrDoc { name: "data-active", values: "\"\"", description: "Present when this slide is the active slide." },
                DataAttrDoc { name: "data-in-view", values: "\"\"", description: "Present when this slide is currently visible in the viewport." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselPrevious",
            description: "Button that scrolls to the previous slide and reflects boundary disabled state when `loop_slides` is false.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables the previous button regardless of slide position." },
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before scrolling previous." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled or at the first slide without looping." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselNext",
            description: "Button that scrolls to the next slide and reflects boundary disabled state when `loop_slides` is false.",
            props: &[
                PropDoc { name: "disabled", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Disables the next button regardless of slide position." },
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before scrolling next." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-disabled", values: "\"\"", description: "Present when disabled or at the last slide without looping." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselPlayToggle",
            description: "Button that toggles autoplay playing/stopped state without being paused by its own focus.",
            props: &[
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before toggling autoplay." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-playing", values: "\"\"", description: "Present while autoplay is enabled." },
                DataAttrDoc { name: "data-paused", values: "\"\"", description: "Present while autoplay is temporarily paused." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselIndicatorGroup",
            description: "Tablist container (`role=\"tablist\"`) coordinating roving arrow-key navigation across Carousel::Indicator buttons.",
            props: &[
                PropDoc { name: "on_key_down", type_simple: "EventHandler<KeyboardEvent>", type_full: "Option<EventHandler<KeyboardEvent>>", default: None, required: false, description: "Keydown handler chained on the indicator group." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Carousel track orientation." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "CarouselIndicator",
            description: "Tab button (`role=\"tab\"`) targeting a specific snap index with roving tabindex and `aria-selected`.",
            props: &[
                PropDoc { name: "index", type_simple: "usize", type_full: "usize", default: None, required: true, description: "0-based snap index activated by this indicator." },
                PropDoc { name: "jump", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Jumps immediately without slide transition when true." },
                PropDoc { name: "on_click", type_simple: "EventHandler<MouseEvent>", type_full: "Option<EventHandler<MouseEvent>>", default: None, required: false, description: "Click handler chained before scrolling to index." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-selected", values: "\"\"", description: "Present when this indicator corresponds to the active snap index." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[
        KeyboardDoc { key: "ArrowLeft / ArrowRight (Horizontal)", description: "Moves to the previous or next slide (respects RTL direction; yields to focused form/composite controls)." },
        KeyboardDoc { key: "ArrowUp / ArrowDown (Vertical)", description: "Moves to the previous or next slide in vertical carousels." },
        KeyboardDoc { key: "Home / End", description: "Jumps to the first or last slide." },
        KeyboardDoc { key: "Arrow Keys (in IndicatorGroup)", description: "Moves roving focus and selection across slide indicators." },
    ],
};
