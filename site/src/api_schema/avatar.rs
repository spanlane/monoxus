use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const AVATAR_DOC: ComponentDoc = ComponentDoc {
    slug: "avatar",
    title: "Avatar",
    description: "Image element with an automatic fallback for representing a user or entity.",
    keywords: "avatar image fallback user profile initials loading status",
    anatomy: "use monoxus::Avatar;\n\nrsx! {\n    Avatar::Root {\n        Avatar::Image { src: \"/avatar.png\", alt: \"User avatar\" }\n        Avatar::Fallback { delay_ms: 200, \"MX\" }\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/avatar/mod.rs",
    aria_url: "https://developer.mozilla.org/en-US/docs/Web/HTML/Element/img",
    aria_label: "MDN <img> Element",
    parts: &[
        PartDoc {
            name: "AvatarRoot",
            description: "Container coordinating image loading status between AvatarImage and AvatarFallback (also aliased as Avatar).",
            props: &[PropDoc {
                name: "loading_status",
                type_simple: "AvatarImageLoadingStatus",
                type_full: "Option<monoxus::avatar::AvatarImageLoadingStatus>",
                default: None,
                required: false,
                description: "Controlled image loading status (Idle | Loading | Loaded | Error).",
            }],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-avatar-root",
                    values: "\"\"",
                    description: "Present on the avatar root span.",
                },
                DataAttrDoc {
                    name: "data-status",
                    values: "\"idle\" | \"loading\" | \"loaded\" | \"error\"",
                    description: "Current image loading lifecycle status.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "AvatarImage",
            description: "The avatar `<img>` element, rendered only after the image finishes loading (also aliased as Image).",
            props: &[
                PropDoc {
                    name: "src",
                    type_simple: "String",
                    type_full: "Option<String>",
                    default: None,
                    required: false,
                    description: "Image URL to load.",
                },
                PropDoc {
                    name: "on_loading_status_change",
                    type_simple: "EventHandler<AvatarImageLoadingStatus>",
                    type_full: "Option<EventHandler<AvatarImageLoadingStatus>>",
                    default: None,
                    required: false,
                    description: "Invoked whenever the image loading status transitions.",
                },
            ],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-avatar-image",
                    values: "\"\"",
                    description: "Present on the rendered <img> element.",
                },
                DataAttrDoc {
                    name: "data-status",
                    values: "\"loaded\"",
                    description: "Loading status of the rendered image.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "AvatarFallback",
            description: "Fallback element displayed when the image has not loaded or fails to load (also aliased as Fallback).",
            props: &[PropDoc {
                name: "delay_ms",
                type_simple: "u64",
                type_full: "Option<u64>",
                default: None,
                required: false,
                description: "Delay in milliseconds before rendering the fallback to avoid flashing on fast loads.",
            }],
            data_attrs: &[
                DataAttrDoc {
                    name: "data-avatar-fallback",
                    values: "\"\"",
                    description: "Present on the rendered fallback span.",
                },
                DataAttrDoc {
                    name: "data-status",
                    values: "\"idle\" | \"loading\" | \"error\"",
                    description: "Current avatar loading status while fallback is shown.",
                },
            ],
            css_vars: &[],
        },
    ],
    keyboard: &[],
};
