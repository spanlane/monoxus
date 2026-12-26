use std::collections::HashSet;

use dioxus::prelude::*;
use iconoxus::lucide::ChevronDown;
use monoxus::Collapsible;

pub use crate::api_schema::{format_collapsed_type, format_expanded_type};
use crate::api_schema::{
    CssVarDoc, DataAttrDoc, KeyboardDoc, PropDoc, is_fragment_part, lookup_type_definition,
};
use crate::highlight::highlight_rust;

#[derive(Props, Clone, PartialEq)]
pub struct PropsTableProps {
    pub part_name: &'static str,
    pub props: &'static [PropDoc],
}

#[cfg(target_arch = "wasm32")]
fn has_non_collapsed_selection() -> bool {
    web_sys::window()
        .and_then(|w| w.get_selection().ok().flatten())
        .is_some_and(|sel| !sel.is_collapsed())
}

fn format_prop_aria_label(prop: &PropDoc, collapsed_type: &str) -> String {
    let mut label = format!("Prop: {}", prop.name);
    if prop.required {
        label.push_str(", required");
    }
    label.push_str(&format!(", type: {collapsed_type}"));
    if !prop.required
        && let Some(default_val) = prop.default
    {
        label.push_str(&format!(" (default: {default_val})"));
    }
    label
}

/// Scannable 3-column collapsible Props reference (`Prop` | `Type` | `Default`)
/// dogfooding lazy-mounted `monoxus::Collapsible` rows with `#Part-prop` hash
/// auto-open and an expanded `<dl>` detail panel.
#[component]
pub fn PropsTable(props: PropsTableProps) -> Element {
    let part_name = props.part_name;
    let all_props = props.props;
    let is_fragment = is_fragment_part(part_name);

    let mut last_part_name = use_signal(|| part_name);
    let mut open_rows = use_signal(HashSet::<&'static str>::new);
    if *last_part_name.peek() != part_name {
        last_part_name.set(part_name);
        open_rows.write().clear();
    }

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;

        let mut hash_listener: Signal<Option<Closure<dyn FnMut(web_sys::Event)>>> =
            use_signal(|| None);

        use_effect(move || {
            let Some(window) = web_sys::window() else {
                return;
            };
            let current_part = *last_part_name.read();
            let mut sync_from_hash = move || {
                let Some(win) = web_sys::window() else {
                    return;
                };
                let Ok(raw_hash) = win.location().hash() else {
                    return;
                };
                let target = raw_hash.trim_start_matches('#');
                if target.is_empty() {
                    return;
                }
                let prefix = format!("{current_part}-");
                if let Some(prop_name) = target.strip_prefix(&prefix) {
                    if let Some(found) = all_props.iter().find(|p| p.name == prop_name) {
                        open_rows.write().insert(found.name);
                    }
                }
            };
            sync_from_hash();

            let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |_evt: web_sys::Event| {
                sync_from_hash();
            });
            let _ = window.add_event_listener_with_callback(
                "hashchange",
                closure.as_ref().unchecked_ref(),
            );
            if let Some(prev) = hash_listener.write().replace(closure) {
                let _ = window.remove_event_listener_with_callback(
                    "hashchange",
                    prev.as_ref().unchecked_ref(),
                );
            }
        });

        use_drop(move || {
            if let Some(prev) = hash_listener.write().take() {
                if let Some(window) = web_sys::window() {
                    let _ = window.remove_event_listener_with_callback(
                        "hashchange",
                        prev.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    rsx! {
        if !all_props.is_empty() {
            section {
                aria_label: "{part_name} props",
                class: "my-4 overflow-hidden rounded-card-sm border border-border-card text-left text-sm",
                // Header row (visual grid alignment; triggers carry accessible labels)
                div {
                    "aria-hidden": "true",
                    class: "grid grid-cols-[minmax(0,1fr)_2.5rem] border-b border-border-card bg-muted/50 sm:grid-cols-[14rem_minmax(0,1fr)_2.5rem] md:grid-cols-[5fr_7fr_4.5fr_2.5rem]",
                    div {
                        class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase",
                        "Prop"
                    }
                    div {
                        class: "hidden px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase sm:block",
                        "Type"
                    }
                    div {
                        class: "hidden px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase md:block",
                        "Default"
                    }
                    div { class: "px-2 py-2.5" }
                }

                // Collapsible prop rows
                for prop in all_props.iter() {
                    {
                        let prop_name = prop.name;
                        let row_id = format!("{part_name}-{prop_name}");
                        let root_id = format!("{row_id}-root");
                        let panel_id = format!("{row_id}-panel");
                        let is_open = open_rows.read().contains(prop_name);
                        let collapsed_type = format_collapsed_type(prop.type_simple);
                        let trigger_aria_label = format_prop_aria_label(prop, &collapsed_type);

                        let highlighted_type_full =
                            is_open.then(|| highlight_rust(&format_expanded_type(prop.type_full)));
                        let highlighted_type_def = is_open
                            .then(|| lookup_type_definition(prop.type_simple, prop.type_full))
                            .flatten()
                            .map(highlight_rust);
                        let highlighted_default = is_open
                            .then_some(prop.default)
                            .flatten()
                            .map(highlight_rust);

                        rsx! {
                            Collapsible {
                                key: "{prop_name}",
                                id: root_id,
                                open: is_open,
                                on_open_change: move |next: bool| {
                                    #[cfg(target_arch = "wasm32")]
                                    if has_non_collapsed_selection() {
                                        return;
                                    }
                                    let mut set = open_rows.write();
                                    if next {
                                        set.insert(prop_name);
                                    } else {
                                        set.remove(prop_name);
                                    }
                                },
                                class: "border-t border-border-card first:border-t-0",
                                Collapsible::Trigger {
                                    id: row_id.clone(),
                                    "aria-label": "{trigger_aria_label}",
                                    "data-monoxus-collapsible-trigger": "",
                                    class: "group grid w-full scroll-mt-24 cursor-pointer grid-cols-[minmax(0,1fr)_2.5rem] items-start text-left transition-colors hover:bg-muted/25 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-foreground sm:grid-cols-[14rem_minmax(0,1fr)_2.5rem] md:grid-cols-[5fr_7fr_4.5fr_2.5rem]",
                                    span {
                                        class: "min-w-0 overflow-x-auto px-4 py-3 whitespace-nowrap no-scrollbar",
                                        code {
                                            class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs font-semibold text-foreground",
                                            "{prop.name}"
                                            if prop.required {
                                                sup { class: "ml-0.5 text-destructive", "*" }
                                            }
                                        }
                                    }
                                    span {
                                        class: "hidden min-w-0 px-4 py-3 sm:block",
                                        code {
                                            class: "inline-block max-w-full whitespace-normal break-words rounded border border-border-card bg-background-alt px-1.5 py-0.5 font-mono text-xs leading-relaxed text-foreground-alt",
                                            "{collapsed_type}"
                                        }
                                    }
                                    span {
                                        class: "hidden min-w-0 px-4 py-3 md:block",
                                        if prop.required || prop.default.is_none() {
                                            span {
                                                class: "font-mono text-xs text-muted-foreground",
                                                "—"
                                            }
                                        } else if let Some(default_val) = prop.default {
                                            code {
                                                class: "inline-block max-w-full whitespace-normal break-words rounded bg-muted/60 px-1.5 py-0.5 font-mono text-xs leading-relaxed text-foreground-alt",
                                                "{default_val}"
                                            }
                                        }
                                    }
                                    span {
                                        class: "flex items-center justify-center px-2 py-3.5 text-muted-foreground",
                                        "aria-hidden": "true",
                                        ChevronDown {
                                            class: "h-3.5 w-3.5 transition-transform duration-150 group-data-[panel-open]:rotate-180",
                                            "aria-hidden": "true",
                                        }
                                    }
                                }
                                Collapsible::Panel {
                                    id: panel_id,
                                    class: "border-t border-border-card/60 bg-muted/20",
                                    dl {
                                        class: "grid grid-cols-1 gap-y-2 px-4 py-3.5 text-xs md:grid-cols-[5fr_11.5fr_2.5rem] md:gap-y-3 md:px-0",
                                        // Name
                                        dt {
                                            class: "font-medium text-muted-foreground md:px-4 md:py-0.5",
                                            "Name"
                                        }
                                        dd {
                                            class: "flex min-w-0 flex-wrap items-center gap-2 md:px-4 md:py-0.5",
                                            a {
                                                href: "#{row_id}",
                                                class: "rounded font-mono text-xs font-semibold text-foreground underline decoration-dark-40 underline-offset-4 hover:decoration-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-foreground",
                                                code { "{prop.name}" }
                                            }
                                            if prop.required {
                                                span {
                                                    class: "inline-flex items-center rounded bg-destructive/10 px-1.5 py-0.5 font-mono text-[11px] font-medium text-destructive",
                                                    "Required"
                                                }
                                            }
                                        }
                                        div { class: "hidden md:block", "aria-hidden": "true" }

                                        // Description
                                        dt {
                                            class: "font-medium text-muted-foreground md:px-4 md:py-0.5",
                                            "Description"
                                        }
                                        dd {
                                            class: "min-w-0 leading-relaxed text-foreground-alt md:px-4 md:py-0.5",
                                            "{prop.description}"
                                        }
                                        div { class: "hidden md:block", "aria-hidden": "true" }

                                        // Type
                                        dt {
                                            class: "font-medium text-muted-foreground md:px-4 md:py-0.5",
                                            "Type"
                                        }
                                        dd {
                                            class: "min-w-0 space-y-2 md:px-4 md:py-0.5",
                                            if let Some(ref hl_full) = highlighted_type_full {
                                                pre {
                                                    class: "whitespace-pre-wrap break-words rounded border border-border-card bg-background-alt px-2.5 py-1.5 font-mono text-[11px] leading-relaxed text-foreground",
                                                    code {
                                                        dangerous_inner_html: "{hl_full}",
                                                    }
                                                }
                                            }
                                            if let Some(ref hl_def) = highlighted_type_def {
                                                pre {
                                                    class: "code-block-scroll overflow-x-auto overscroll-x-contain rounded border border-border-card bg-muted/60 px-2.5 py-2 font-mono text-[11px] leading-relaxed text-foreground-alt",
                                                    code {
                                                        dangerous_inner_html: "{hl_def}",
                                                    }
                                                }
                                            }
                                        }
                                        div { class: "hidden md:block", "aria-hidden": "true" }

                                        // Default (when present)
                                        if let Some(ref hl_default) = highlighted_default {
                                            dt {
                                                class: "font-medium text-muted-foreground md:px-4 md:py-0.5",
                                                "Default"
                                            }
                                            dd {
                                                class: "min-w-0 md:px-4 md:py-0.5",
                                                pre {
                                                    class: "whitespace-pre-wrap break-words rounded border border-border-card bg-background-alt px-2.5 py-1.5 font-mono text-[11px] leading-relaxed text-foreground",
                                                    code {
                                                        dangerous_inner_html: "{hl_default}",
                                                    }
                                                }
                                            }
                                            div { class: "hidden md:block", "aria-hidden": "true" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if is_fragment {
            p {
                class: "my-2.5 text-xs leading-relaxed text-muted-foreground",
                "Non-DOM context provider. Also accepts "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "id" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "agent" }
                ", and "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "children" }
                "."
            }
        } else {
            p {
                class: "my-2.5 text-xs leading-relaxed text-muted-foreground",
                "Also accepts "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "id" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "class" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "style" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "child" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "on_mounted" }
                ", "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "agent" }
                ", and standard HTML/ARIA attributes via "
                code { class: "rounded bg-muted px-1 py-0.5 font-mono text-[11px] text-foreground-alt", "GlobalAttributes" }
                " — see "
                a {
                    href: "/docs/guides/composition#common-props",
                    class: "font-medium text-foreground underline underline-offset-4 hover:text-foreground/80",
                    "Common Props"
                }
                "."
            }
        }
    }
}

/// Data attributes exposed on rendered DOM elements for styling hooks.
#[component]
pub fn DataAttributesTable(attrs: &'static [DataAttrDoc]) -> Element {
    if attrs.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "my-4 overflow-x-auto overscroll-x-contain rounded-card-sm border border-border-card",
            table {
                class: "w-full border-collapse text-left text-sm",
                thead {
                    class: "border-b border-border-card bg-muted/50",
                    tr {
                        th { class: "w-[34%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase md:w-[30.3%]", "Data attribute" }
                        th { class: "w-[26%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Values" }
                        th { class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Description" }
                    }
                }
                tbody {
                    for item in attrs.iter() {
                        tr {
                            key: "{item.name}",
                            class: "border-t border-border-card transition-colors hover:bg-muted/25",
                            td {
                                class: "px-4 py-2.5 align-top font-mono text-xs font-medium text-foreground",
                                "{item.name}"
                            }
                            td {
                                class: "px-4 py-2.5 align-top",
                                code {
                                    class: "rounded bg-muted px-1.5 py-0.5 font-mono text-xs text-foreground-alt",
                                    "{item.values}"
                                }
                            }
                            td {
                                class: "px-4 py-2.5 align-top text-xs leading-relaxed text-foreground-alt",
                                "{item.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// CSS custom properties dynamically populated by a component part.
#[component]
pub fn CssVariablesTable(vars: &'static [CssVarDoc]) -> Element {
    if vars.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "my-4 overflow-x-auto overscroll-x-contain rounded-card-sm border border-border-card",
            table {
                class: "w-full border-collapse text-left text-sm",
                thead {
                    class: "border-b border-border-card bg-muted/50",
                    tr {
                        th { class: "w-[42%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase md:w-[30.3%]", "CSS Variable" }
                        th { class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Description" }
                    }
                }
                tbody {
                    for var in vars.iter() {
                        tr {
                            key: "{var.name}",
                            class: "border-t border-border-card transition-colors hover:bg-muted/25",
                            td {
                                class: "px-4 py-2.5 align-top font-mono text-xs font-medium text-foreground",
                                "{var.name}"
                            }
                            td {
                                class: "px-4 py-2.5 align-top text-xs leading-relaxed text-foreground-alt",
                                "{var.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// WAI-ARIA keyboard interactions table with `<kbd>` key chips.
#[component]
pub fn KeyboardTable(keys: &'static [KeyboardDoc]) -> Element {
    if keys.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "my-4 overflow-x-auto overscroll-x-contain rounded-card-sm border border-border-card",
            table {
                class: "w-full border-collapse text-left text-sm",
                thead {
                    class: "border-b border-border-card bg-muted/50",
                    tr {
                        th { class: "w-[32%] px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase md:w-[30.3%]", "Key" }
                        th { class: "px-4 py-2.5 text-xs font-semibold tracking-wide text-foreground uppercase", "Description" }
                    }
                }
                tbody {
                    for item in keys.iter() {
                        tr {
                            key: "{item.key}",
                            class: "border-t border-border-card transition-colors hover:bg-muted/25",
                            td {
                                class: "px-4 py-2.5 align-top",
                                kbd {
                                    class: "inline-flex items-center rounded border border-border-input bg-muted/70 px-2 py-0.5 font-mono text-xs font-medium text-foreground shadow-kbd",
                                    "{item.key}"
                                }
                            }
                            td {
                                class: "px-4 py-2.5 align-top text-xs leading-relaxed text-foreground-alt",
                                "{item.description}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{format_collapsed_type, format_expanded_type};

    #[test]
    fn format_collapsed_type_leaves_non_closure_values_unchanged() {
        assert_eq!(format_collapsed_type("f64"), "f64");
        assert_eq!(format_collapsed_type("Option<String>"), "Option<String>");
        assert_eq!(format_collapsed_type("Popover::Side"), "Popover::Side");
        assert_eq!(format_collapsed_type("OtpField::Pattern"), "OtpField::Pattern");
    }

    #[test]
    fn format_collapsed_and_expanded_event_handlers() {
        assert_eq!(format_collapsed_type("EventHandler<bool>"), "FnMut(bool)");
        assert_eq!(
            format_expanded_type("Option<EventHandler<bool>>"),
            "FnMut(bool)"
        );

        assert_eq!(format_collapsed_type("EventHandler<()>"), "FnMut(())");
        assert_eq!(
            format_expanded_type("Option<EventHandler<()>>"),
            "FnMut(())"
        );

        assert_eq!(
            format_collapsed_type("EventHandler<(Option<String>, Combobox::HighlightDetails)>"),
            "FnMut((Option<String>, Combobox::HighlightDetails))"
        );
        assert_eq!(
            format_expanded_type(
                "Option<EventHandler<(Option<String>, Combobox::HighlightDetails)>>"
            ),
            "FnMut((Option<String>, Combobox::HighlightDetails))"
        );

        assert_eq!(
            format_collapsed_type("EventHandler<Carousel::Api>"),
            "FnMut(Carousel::Api)"
        );
        assert_eq!(
            format_expanded_type("Option<EventHandler<monoxus::Carousel::Api>>"),
            "FnMut(monoxus::Carousel::Api)"
        );
    }

    #[test]
    fn format_collapsed_and_expanded_callbacks() {
        // Unit return and single-arg Callback
        assert_eq!(format_collapsed_type("Callback<String, ()>"), "FnMut(String)");
        assert_eq!(
            format_expanded_type("Option<Callback<String, ()>>"),
            "FnMut(String)"
        );
        assert_eq!(format_collapsed_type("Callback<String>"), "FnMut(String)");
        assert_eq!(
            format_expanded_type("Option<Callback<String>>"),
            "FnMut(String)"
        );

        // Non-unit return and tuple args
        assert_eq!(
            format_collapsed_type("Callback<(f64, f64), String>"),
            "FnMut((f64, f64)) -> String"
        );
        assert_eq!(
            format_expanded_type("Option<Callback<(f64, f64), String>>"),
            "FnMut((f64, f64)) -> String"
        );

        // Nested generics inside tuple args
        assert_eq!(
            format_collapsed_type("Callback<(Option<String>, Option<f64>), Element>"),
            "FnMut((Option<String>, Option<f64>)) -> Element"
        );
        assert_eq!(
            format_expanded_type("Option<Callback<(Option<String>, Option<f64>), Element>>"),
            "FnMut((Option<String>, Option<f64>)) -> Element"
        );

        // Required non-Option Callback (FieldValidity.render)
        assert_eq!(
            format_collapsed_type("Callback<Field::ValidityData, Element>"),
            "FnMut(Field::ValidityData) -> Element"
        );
        assert_eq!(
            format_expanded_type("Callback<monoxus::Field::ValidityData, Element>"),
            "FnMut(monoxus::Field::ValidityData) -> Element"
        );
    }

    #[test]
    fn format_collapsed_and_expanded_special_closure_aliases() {
        assert_eq!(
            format_collapsed_type("Button::AsyncAction"),
            "FnMut(MouseEvent) -> Future | FnMut() -> Future"
        );
        assert_eq!(
            format_expanded_type("Option<monoxus::Button::AsyncAction>"),
            "FnMut(MouseEvent) -> impl Future<Output = ()> | FnMut() -> impl Future<Output = ()>"
        );

        assert_eq!(
            format_collapsed_type("Command::FilterCallback"),
            "FnMut((String, String, Vec<String>)) -> f64"
        );
        assert_eq!(
            format_expanded_type("Option<Callback<(String, String, Vec<String>), f64>>"),
            "FnMut((String, String, Vec<String>)) -> f64"
        );
    }

    #[test]
    fn format_expanded_type_leaves_plain_and_non_option_wrapper_unchanged() {
        assert_eq!(format_expanded_type("f64"), "f64");
        assert_eq!(
            format_expanded_type("monoxus::Popover::ModalProp (bool | Popover::ModalMode)"),
            "monoxus::Popover::ModalProp (bool | Popover::ModalMode)"
        );
    }

    #[test]
    fn format_expanded_type_expands_simple_option() {
        assert_eq!(format_expanded_type("Option<f64>"), "f64 | Option<f64>");
    }

    #[test]
    fn format_expanded_type_preserves_trailing_variant_list_once() {
        assert_eq!(
            format_expanded_type(
                "Option<monoxus::Slider::ThumbCollisionBehavior> (Push | Swap | None)"
            ),
            "monoxus::Slider::ThumbCollisionBehavior | Option<monoxus::Slider::ThumbCollisionBehavior> (Push | Swap | None)"
        );
    }

    #[test]
    fn format_expanded_type_handles_nested_option() {
        assert_eq!(
            format_expanded_type("Option<Option<String>>"),
            "Option<String> | Option<Option<String>>"
        );
    }

    #[test]
    fn format_expanded_type_falls_back_on_unbalanced_angle_brackets() {
        assert_eq!(format_expanded_type("Option<Broken"), "Option<Broken");
    }
}
