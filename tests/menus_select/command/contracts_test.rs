use dioxus::prelude::*;
use monoxus_dom_menus::command::*;
use monoxus::foundation::compose::project_attrs_as_child;
use monoxus::foundation::{compose::Slottable, shared::ScopeHandle};


#[test]
fn test_command_parts_and_relationships_contract() {
    assert_eq!(
        COMMAND_PARTS
            .iter()
            .map(CommandPart::as_str)
            .collect::<Vec<_>>(),
        [
            "root",
            "input-label",
            "input",
            "list",
            "viewport",
            "empty",
            "loading",
            "group",
            "group-heading",
            "group-items",
            "item",
            "separator",
        ]
    );

    let scope = ScopeHandle::root("command").child("palette");
    let rels = CommandRelationships::new(scope.clone());
    assert_eq!(rels.root_id(), scope.token());
    assert_eq!(rels.input_id(), scope.qualify("input"));
    assert_eq!(rels.label_id(), scope.qualify("label"));
    assert_eq!(rels.list_id(), scope.qualify("list"));
    assert_eq!(rels.viewport_id(), scope.qualify("viewport"));
    assert_eq!(
        rels.group_id("suggestions"),
        scope.qualify("group-suggestions")
    );
    assert_eq!(
        rels.group_heading_id("suggestions"),
        scope.qualify("group-heading-suggestions")
    );
    assert_eq!(rels.item_id("calendar"), scope.qualify("item-calendar"));
}

#[test]
fn test_command_scoring_filtering_and_empty_group_hiding() {
    assert_eq!(compute_command_score("Calendar", "Calendar", &[]), 1.0);
    assert!(compute_command_score("Calendar", "cal", &[]) > 0.0);
    assert_eq!(compute_command_score("Calendar", "zzz", &[]), 0.0);
    assert!(
        compute_command_score("Calculator", "math", &["math".to_string()])
            > compute_command_score("Calculator", "math", &[])
    );

    let mut reg = CommandRegistry::new();
    reg.register_group(
        "suggestions".into(),
        "g-sugg".into(),
        Some("h-sugg".into()),
        false,
    );
    reg.register_group(
        "settings".into(),
        "g-sett".into(),
        Some("h-sett".into()),
        false,
    );
    reg.register_item(
        "Calendar".into(),
        "i-cal".into(),
        Some("suggestions".into()),
        false,
        false,
        vec!["date".into()],
    );
    reg.register_item(
        "Calculator".into(),
        "i-calc".into(),
        Some("suggestions".into()),
        false,
        false,
        vec!["math".into()],
    );
    reg.register_item(
        "Billing".into(),
        "i-bill".into(),
        Some("settings".into()),
        false,
        false,
        vec!["invoice".into()],
    );

    reg.recompute_filtered_default("math", true);
    assert_eq!(reg.filtered().count, 1);
    assert!(reg.is_group_visible("suggestions"));
    assert!(!reg.is_group_visible("settings"));
    assert_eq!(
        reg.valid_items("math", true)
            .into_iter()
            .map(|i| i.value.as_str())
            .collect::<Vec<_>>(),
        vec!["Calculator"]
    );

    // Non-matching query hides all groups and triggers empty state once settled
    reg.recompute_filtered_default("nonexistent", true);
    assert_eq!(reg.filtered().count, 0);
    assert!(!reg.is_group_visible("suggestions"));
    assert!(!reg.is_group_visible("settings"));
    assert!(should_render_empty(reg.filtered().count, true, false));
    assert!(!should_render_separator("nonexistent", false));
    assert!(should_render_separator("nonexistent", true));
}

#[test]
fn test_command_keyboard_navigation_1d_vim_group_jump_and_2d_grid() {
    let mut reg = CommandRegistry::new();
    reg.register_group("g1".into(), "g1".into(), None, false);
    reg.register_group("g2".into(), "g2".into(), None, false);
    reg.register_item(
        "one".into(),
        "i1".into(),
        Some("g1".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "two".into(),
        "i2".into(),
        Some("g1".into()),
        true,
        false,
        vec![],
    );
    reg.register_item(
        "three".into(),
        "i3".into(),
        Some("g1".into()),
        false,
        false,
        vec![],
    );
    reg.register_item(
        "four".into(),
        "i4".into(),
        Some("g2".into()),
        false,
        false,
        vec![],
    );
    reg.recompute_filtered_default("", true);

    let plain = CommandNavModifiers::default();
    let ctrl = CommandNavModifiers::new(false, false, true);
    let alt = CommandNavModifiers::new(false, true, false);

    // ArrowDown skips disabled "two"
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "one",
            CommandNavKey::ArrowDown,
            plain,
            None,
            false,
            true
        )
        .as_deref(),
        Some("three")
    );
    // Vim Ctrl+n / Ctrl+p
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "one",
            CommandNavKey::VimNext,
            ctrl,
            None,
            false,
            true
        )
        .as_deref(),
        Some("three")
    );
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "three",
            CommandNavKey::VimPrev,
            ctrl,
            None,
            false,
            true
        )
        .as_deref(),
        Some("one")
    );
    // Alt + ArrowDown jumps to next group
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "one",
            CommandNavKey::ArrowDown,
            alt,
            None,
            false,
            true
        )
        .as_deref(),
        Some("four")
    );
    // Home / End
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "four",
            CommandNavKey::Home,
            plain,
            None,
            false,
            true
        )
        .as_deref(),
        Some("one")
    );
    assert_eq!(
        resolve_command_navigation(
            &reg,
            "",
            true,
            "one",
            CommandNavKey::End,
            plain,
            None,
            false,
            true
        )
        .as_deref(),
        Some("four")
    );

    // 2D grid navigation (columns = 2)
    let mut grid_reg = CommandRegistry::new();
    for i in 1..=4 {
        grid_reg.register_item(
            format!("c{i}"),
            format!("id-{i}"),
            None,
            false,
            false,
            vec![],
        );
    }
    grid_reg.recompute_filtered_default("", true);
    assert_eq!(
        resolve_command_navigation(
            &grid_reg,
            "",
            true,
            "c1",
            CommandNavKey::ArrowRight,
            plain,
            Some(2),
            false,
            true
        )
        .as_deref(),
        Some("c2")
    );
    assert_eq!(
        resolve_command_navigation(
            &grid_reg,
            "",
            true,
            "c1",
            CommandNavKey::ArrowDown,
            plain,
            Some(2),
            false,
            true
        )
        .as_deref(),
        Some("c3")
    );
    assert_eq!(
        resolve_command_navigation(
            &grid_reg,
            "",
            true,
            "c3",
            CommandNavKey::ArrowUp,
            plain,
            Some(2),
            false,
            true
        )
        .as_deref(),
        Some("c1")
    );
}

#[test]
fn test_command_attrs_boolean_omission_and_as_child_projection() {
    let item_idle = CommandItemAttrs::new("it-1", "Calendar", Some("sugg".into()), false, false);
    assert_eq!(item_idle.role, "option");
    assert_eq!(item_idle.aria_disabled, "false");
    assert_eq!(item_idle.aria_selected, "false");
    assert_eq!(item_idle.data_disabled, None);
    assert_eq!(item_idle.data_selected, None);

    let item_active = CommandItemAttrs::new("it-2", "Billing", None, true, true);
    assert_eq!(item_active.aria_disabled, "true");
    assert_eq!(item_active.aria_selected, "true");
    assert_eq!(item_active.data_disabled, Some(""));
    assert_eq!(item_active.data_selected, Some(""));

    let loading = CommandLoadingAttrs::new("load-1", 42.0, None);
    assert_eq!(loading.role, "progressbar");
    assert_eq!(loading.aria_valuenow, 42.0);
    assert_eq!(loading.aria_valuemin, "0");
    assert_eq!(loading.aria_valuemax, "100");
    assert_eq!(loading.aria_label, "Loading...");

    let (_, projected, _) = project_attrs_as_child(&item_idle, "el", Slottable::new("ok"));
    assert_eq!(projected, item_idle);
}

#[component]
fn CommandAllPartsVdomApp() -> Element {
    rsx! {
        Command {
            id: "vdom-cmd",
            label: "Command Menu",
            CommandInput { id: "vdom-cmd-input", placeholder: "Search..." }
            CommandList { id: "vdom-cmd-list",
                CommandViewport { id: "vdom-cmd-viewport",
                    CommandEmpty { id: "vdom-cmd-empty", "No results." }
                    CommandLoading { id: "vdom-cmd-loading", progress: 50.0, "Loading..." }
                    CommandGroup { id: "vdom-cmd-g1", value: "Suggestions",
                        CommandGroupHeading { id: "vdom-cmd-h1", "Suggestions" }
                        CommandGroupItems { id: "vdom-cmd-gi1",
                            CommandItem { id: "vdom-cmd-cal", value: "Calendar", "Calendar" }
                            CommandItem { id: "vdom-cmd-dis", value: "Disabled", disabled: true, "Disabled" }
                            CommandLinkItem {
                                id: "vdom-cmd-link",
                                value: "Docs",
                                href: "https://example.com/docs",
                                "Docs"
                            }
                        }
                    }
                    CommandSeparator { id: "vdom-cmd-sep" }
                    CommandGroup { id: "vdom-cmd-g2", value: "Settings",
                        CommandGroupHeading { id: "vdom-cmd-h2", "Settings" }
                        CommandGroupItems { id: "vdom-cmd-gi2",
                            CommandItem { id: "vdom-cmd-prof", value: "Profile", "Profile" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CommandDialogVdomApp() -> Element {
    rsx! {
        CommandDialog {
            id: "vdom-cmd-dialog",
            default_open: true,
            CommandInput { id: "vdom-dlg-input", placeholder: "Type a command..." }
            CommandList {
                CommandViewport {
                    CommandItem { id: "vdom-dlg-item", value: "Run", "Run" }
                }
            }
        }
    }
}

#[test]
fn test_command_vdom_renders_all_parts_and_dialog_cleanly() {
    let mut dom = VirtualDom::new(CommandAllPartsVdomApp);
    dom.rebuild_in_place();

    let mut dlg_dom = VirtualDom::new(CommandDialogVdomApp);
    dlg_dom.rebuild_in_place();
}


#[test]
fn test_command_item_optional_handler_toggle_vdom() {
    #[component]
    fn ToggleHost(holder: std::rc::Rc<std::cell::RefCell<Option<Signal<u8>>>>) -> Element {
        let step = use_signal(|| 0u8);
        *holder.borrow_mut() = Some(step);
        let on_select: Option<EventHandler<()>> = match step() {
            0 => None,
            1 => Some(EventHandler::new(move |()| {})),
            _ => Some(EventHandler::new(move |()| {})),
        };
        rsx! {
            CommandRoot {
                id: "vdom-fm-api-4-cmd",
                CommandInput {}
                CommandList {
                    CommandViewport {
                        CommandItem {
                            value: "One",
                            on_select: on_select,
                            "One"
                        }
                    }
                }
            }
        }
    }

    let holder = std::rc::Rc::new(std::cell::RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        ToggleHost,
        ToggleHostProps {
            holder: holder.clone(),
        },
    );
    dom.rebuild_in_place();
    let mut step = holder.borrow().expect("step signal captured");
    dom.in_scope(ScopeId::APP, || step.set(1));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.in_scope(ScopeId::APP, || step.set(2));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
}
