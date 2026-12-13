use super::{ComponentDoc, CssVarDoc, DataAttrDoc, KeyboardDoc, PartDoc, PropDoc};

pub(super) const SCROLL_AREA_DOC: ComponentDoc = ComponentDoc {
    slug: "scroll-area",
    title: "Scroll Area",
    description: "Augments native scroll containers with custom, cross-browser styled scrollbars, proportional thumb dragging, wheel forwarding, ResizeObserver metrics, and RTL corner coordination.",
    keywords: "scroll area scrollbar thumb viewport overflow custom scrollbars corner",
    anatomy: "use monoxus::foundation::shared::Orientation;\nuse monoxus::ScrollArea;\nuse monoxus::scroll_area::ScrollAreaType;\n\nrsx! {\n    ScrollArea::Root {\n        r#type: ScrollAreaType::Hover,\n        ScrollArea::Viewport {\n            div { \"Scrollable content\" }\n        }\n        ScrollArea::Scrollbar {\n            orientation: Orientation::Vertical,\n            ScrollArea::Thumb {}\n        }\n        ScrollArea::Corner {}\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/scroll_area/mod.rs",
    aria_url: "https://w3c.github.io/aria/#scrollbar",
    aria_label: "WAI-ARIA Scrollbar Role Specification",
    parts: &[
        PartDoc {
            name: "ScrollAreaRoot",
            description: "Outer relative container coordinating scrollbar visibility mode, direction, hide delay timers, and corner CSS custom properties.",
            props: &[
                PropDoc { name: "r#type", type_simple: "ScrollAreaType", type_full: "monoxus::scroll_area::ScrollAreaType (Hover | Scroll | Auto | Always)", default: Some("ScrollAreaType::Hover"), required: false, description: "Controls when custom scrollbars are visible." },
                PropDoc { name: "dir", type_simple: "Direction", type_full: "Option<monoxus::foundation::shared::Direction> (Ltr | Rtl)", default: Some("Direction::Ltr"), required: false, description: "Reading direction override; mirrors vertical scrollbar and corner placement in RTL." },
                PropDoc { name: "scroll_hide_delay", type_simple: "u64", type_full: "u64", default: Some("600"), required: false, description: "Delay in milliseconds before hiding scrollbars in Hover or Scroll mode." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-monoxus-scroll-area-root", values: "\"\"", description: "Identifies the scroll area root element." },
            ],
            css_vars: &[
                CssVarDoc { name: "--monoxus-scroll-area-corner-width", description: "Measured width of the horizontal/vertical scrollbar intersection corner." },
                CssVarDoc { name: "--monoxus-scroll-area-corner-height", description: "Measured height of the horizontal/vertical scrollbar intersection corner." },
            ],
        },
        PartDoc {
            name: "ScrollAreaViewport",
            description: "Native scrollable viewport with hidden browser scrollbars, ResizeObserver syncing, and an implicit ScrollAreaContent wrapper.",
            props: &[
                PropDoc { name: "nonce", type_simple: "String", type_full: "Option<String>", default: None, required: false, description: "CSP nonce applied to the injected <style> tag hiding native scrollbars." },
                PropDoc { name: "disable_implicit_content_element", type_simple: "bool", type_full: "Option<bool>", default: Some("false"), required: false, description: "Disables automatic wrapping of children inside ScrollAreaContent so you can mount ScrollAreaContent explicitly." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-monoxus-scroll-area-viewport", values: "\"\"", description: "Identifies the scroll area viewport element." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ScrollAreaContent",
            description: "Inner content wrapper (`role=\"presentation\"`) observed for content size changes so scrollbar thumbs stay in sync when dynamic content resizes.",
            props: &[],
            data_attrs: &[
                DataAttrDoc { name: "data-monoxus-scroll-area-content", values: "\"\"", description: "Identifies the scroll area content wrapper." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ScrollAreaScrollbar",
            description: "Custom scrollbar track (`role=\"scrollbar\"`) supporting track clicks, pointer-capture dragging, wheel forwarding, and presence transitions.",
            props: &[
                PropDoc { name: "orientation", type_simple: "Orientation", type_full: "monoxus::foundation::shared::Orientation (Horizontal | Vertical)", default: None, required: true, description: "Axis controlled by this scrollbar." },
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the scrollbar mounted in the DOM even when hidden." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-orientation", values: "\"horizontal\" | \"vertical\"", description: "Scrollbar axis orientation." },
                DataAttrDoc { name: "data-state", values: "\"visible\" | \"hidden\"", description: "Current scrollbar visibility state." },
                DataAttrDoc { name: "data-monoxus-scroll-area-scrollbar", values: "\"\"", description: "Identifies a scroll area scrollbar track." },
            ],
            css_vars: &[
                CssVarDoc { name: "--monoxus-scroll-area-thumb-width", description: "Computed thumb width in pixels for horizontal scrollbars." },
                CssVarDoc { name: "--monoxus-scroll-area-thumb-height", description: "Computed thumb height in pixels for vertical scrollbars." },
            ],
        },
        PartDoc {
            name: "ScrollAreaThumb",
            description: "Draggable proportional thumb translated along its parent ScrollAreaScrollbar track.",
            props: &[
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the thumb mounted even when content does not overflow." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"visible\" | \"hidden\"", description: "Whether the thumb is active for overflowing content." },
                DataAttrDoc { name: "data-monoxus-scroll-area-thumb", values: "\"\"", description: "Identifies the scroll area thumb element." },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "ScrollAreaCorner",
            description: "Intersection element rendered where both horizontal and vertical scrollbars meet.",
            props: &[
                PropDoc { name: "force_mount", type_simple: "bool", type_full: "bool", default: Some("false"), required: false, description: "Keeps the corner mounted even when fewer than two scrollbars are visible." },
            ],
            data_attrs: &[
                DataAttrDoc { name: "data-state", values: "\"visible\" | \"hidden\"", description: "Current corner visibility state." },
                DataAttrDoc { name: "data-monoxus-scroll-area-corner", values: "\"\"", description: "Identifies the scroll area corner element." },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[KeyboardDoc {
        key: "Arrow keys / PageUp / PageDown / Home / End",
        description: "Scrolls the viewport content when focused.",
    }],
};
