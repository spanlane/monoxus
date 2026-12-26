use monoxus_site::stories::{
    context_menu_story::{ContextMenuStoryState, ContextMenuSubmenuStoryState},
    menu_story::{
        MenuAnimatingStoryState, MenuArrowStoryState, MenuCheckboxItemsStoryState,
        MenuControlledMultiStoryState, MenuDetachedTriggersStoryState, MenuGroupLabelsStoryState,
        MenuNestedStoryState, MenuOpenOnHoverStoryState, MenuRadioItemsStoryState, MenuStoryState,
    },
    menubar_story::MenubarStoryState,
    navigation_menu_story::{
        NavigationMenuNestedInlineStoryState, NavigationMenuNestedStoryState,
        NavigationMenuStoryState,
    },
};
use storybooxus::storycore::ThemeMode;
use storybooxus::{StoryContext, StoryRenderCtx};

use crate::story;

pub(super) fn verify() {
    // context-menu
    let ctx = StoryContext::headless(story("context-menu").instantiate());
    StoryRenderCtx::<ContextMenuStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.last_action = String::from("Play Next");
            st.highlighted_item = String::from("item-1");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("last_action".into(), "Play Next".into()),
            ("highlighted_item".into(), "item-1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("last_action".into(), "none".into()),
            ("highlighted_item".into(), "none".into()),
        ]
    );

    // context-menu-submenu
    let ctx = StoryContext::headless(story("context-menu-submenu").instantiate());
    StoryRenderCtx::<ContextMenuSubmenuStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_submenu_open = true;
            st.last_action = String::from("Night Beats");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("submenu_open".into(), "true".into()),
            ("last_action".into(), "Night Beats".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("submenu_open".into(), "false".into()),
            ("last_action".into(), "none".into()),
        ]
    );

    // menubar
    let ctx = StoryContext::headless(story("menubar").instantiate());
    StoryRenderCtx::<MenubarStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.active_menu = String::from("file");
            st.has_submenu_open = true;
            st.last_action = String::from("PDF");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_menu".into(), "file".into()),
            ("has_submenu_open".into(), "true".into()),
            ("last_action".into(), "PDF".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_menu".into(), "none".into()),
            ("has_submenu_open".into(), "false".into()),
            ("last_action".into(), "none".into()),
        ]
    );

    // navigation-menu
    let ctx = StoryContext::headless(story("navigation-menu").instantiate());
    StoryRenderCtx::<NavigationMenuStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.active_value = String::from("overview");
            st.open = true;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "overview".into()),
            ("open".into(), "true".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "none".into()),
            ("open".into(), "false".into()),
        ]
    );

    // navigation-menu-nested
    let ctx = StoryContext::headless(story("navigation-menu-nested").instantiate());
    StoryRenderCtx::<NavigationMenuNestedStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.active_value = String::from("overview");
            st.nested_value = String::from("handbook");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "overview".into()),
            ("nested_value".into(), "handbook".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "none".into()),
            ("nested_value".into(), "none".into()),
        ]
    );

    // navigation-menu-nested-inline
    let ctx = StoryContext::headless(story("navigation-menu-nested-inline").instantiate());
    StoryRenderCtx::<NavigationMenuNestedInlineStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.active_value = String::from("product");
            st.audience_value = String::from("systems");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "product".into()),
            ("audience_value".into(), "systems".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "none".into()),
            ("audience_value".into(), "developers".into()),
        ]
    );


    // menu
    let ctx = StoryContext::headless(story("menu").instantiate());
    StoryRenderCtx::<MenuStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_open = true;
        st.open_count = 2;
        st.last_action = String::from("Share");
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("open_count".into(), "2".into()),
            ("last_action".into(), "Share".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("open_count".into(), "0".into()),
            ("last_action".into(), "none".into()),
        ]
    );

    // menu-open-on-hover
    let ctx = StoryContext::headless(story("menu-open-on-hover").instantiate());
    StoryRenderCtx::<MenuOpenOnHoverStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // menu-checkbox-items
    let ctx = StoryContext::headless(story("menu-checkbox-items").instantiate());
    StoryRenderCtx::<MenuCheckboxItemsStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.show_minimap = false;
            st.show_sidebar = true;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("minimap".into(), "false".into()),
            ("search".into(), "true".into()),
            ("sidebar".into(), "true".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("minimap".into(), "true".into()),
            ("search".into(), "true".into()),
            ("sidebar".into(), "false".into()),
        ]
    );

    // menu-radio-items
    let ctx = StoryContext::headless(story("menu-radio-items").instantiate());
    StoryRenderCtx::<MenuRadioItemsStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_value = String::from("name"));
    assert_eq!(ctx.inspect_state(), vec![("sort".into(), "name".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("sort".into(), "date".into())]);

    // menu-group-labels
    let ctx = StoryContext::headless(story("menu-group-labels").instantiate());
    StoryRenderCtx::<MenuGroupLabelsStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.sort_value = String::from("type");
            st.show_sidebar = true;
        });
    assert_eq!(ctx.inspect_state()[0].1, "type");
    assert_eq!(ctx.inspect_state()[3].1, "true");
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state()[0].1, "date");
    assert_eq!(ctx.inspect_state()[3].1, "false");

    // menu-nested
    let ctx = StoryContext::headless(story("menu-nested").instantiate());
    StoryRenderCtx::<MenuNestedStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_submenu_open = true;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("submenu_open".into(), "true".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("submenu_open".into(), "false".into()),
        ]
    );

    // menu-detached-triggers
    let ctx = StoryContext::headless(story("menu-detached-triggers").instantiate());
    StoryRenderCtx::<MenuDetachedTriggersStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // menu-controlled-multiple-triggers
    let ctx = StoryContext::headless(story("menu-controlled-multiple-triggers").instantiate());
    StoryRenderCtx::<MenuControlledMultiStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_trigger_id = String::from("menu-trigger-2");
            st.live_payload = String::from("playback");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_trigger_id".into(), "menu-trigger-2".into()),
            ("active_payload".into(), "playback".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("active_trigger_id".into(), "none".into()),
            ("active_payload".into(), "none".into()),
        ]
    );

    // menu-arrow
    let ctx = StoryContext::headless(story("menu-arrow").instantiate());
    StoryRenderCtx::<MenuArrowStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // menu-animating
    let ctx = StoryContext::headless(story("menu-animating").instantiate());
    StoryRenderCtx::<MenuAnimatingStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_panel = String::from("share");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_panel".into(), "share".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("active_panel".into(), "none".into()),
        ]
    );

}
