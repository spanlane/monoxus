use super::{ComponentDoc, DataAttrDoc, PartDoc, PropDoc};

pub(super) const AVATAR_DOC: ComponentDoc = ComponentDoc {
    slug: "avatar",
    title: "Avatar",
    description: "Image element with an automatic fallback for representing a user or entity.",
    keywords: "avatar image fallback user profile initials loading status",
    anatomy: "use monoxus::Avatar;\n\nrsx! {\n    Avatar {\n        Avatar::Image {}\n        Avatar::Fallback {}\n    }\n}",
    source_path: "crates/monoxus-dom-navigation/src/avatar/mod.rs",
    parts: &[
        PartDoc {
            name: "AvatarRoot",
            description: "Container coordinating image loading status between Avatar::Image and Avatar::Fallback.",
            props: &[PropDoc {
                name: "loading_status",
                type_simple: "Avatar::ImageLoadingStatus",
                type_full: "Option<monoxus::Avatar::ImageLoadingStatus>",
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
            description: "The avatar `<img>` element, rendered only after the image finishes loading.",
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
                    type_simple: "EventHandler<Avatar::ImageLoadingStatus>",
                    type_full: "Option<EventHandler<Avatar::ImageLoadingStatus>>",
                    default: None,
                    required: false,
                    description: "Invoked whenever the image loading status transitions.",
                },
                PropDoc {
                    name: "keep_mounted",
                    type_simple: "bool",
                    type_full: "bool",
                    default: Some("false"),
                    required: false,
                    description: "Keeps the <img> element mounted while loading or errored instead of waiting for load completion.",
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
                    values: "\"idle\" | \"loading\" | \"loaded\" | \"error\"",
                    description: "Loading status of the rendered image.",
                },
                DataAttrDoc {
                    name: "data-loading",
                    values: "\"\"",
                    description: "Present while loading when keep_mounted is true.",
                },
                DataAttrDoc {
                    name: "data-error",
                    values: "\"\"",
                    description: "Present when image loading fails while keep_mounted is true.",
                },
            ],
            css_vars: &[],
        },
        PartDoc {
            name: "AvatarFallback",
            description: "Fallback element displayed when the image has not loaded or fails to load.",
            props: &[
                PropDoc {
                    name: "delay_ms",
                    type_simple: "u64",
                    type_full: "Option<u64>",
                    default: None,
                    required: false,
                    description: "Delay in milliseconds before rendering the fallback to avoid flashing on fast loads.",
                },
                PropDoc {
                    name: "delay",
                    type_simple: "u64",
                    type_full: "Option<u64>",
                    default: None,
                    required: false,
                    description: "Alias for delay_ms specifying milliseconds to wait before showing the fallback.",
                },
            ],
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
