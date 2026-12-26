use monoxus::Drawer;
use monoxus_site::stories::{
    alert_dialog_story::{
        AlertDialogControlledMultiStoryState, AlertDialogDetachedStoryState,
        AlertDialogOpenFromMenuStoryState, AlertDialogStoryState,
    },
    dialog_story::{
        DialogControlledMultipleTriggersStoryState, DialogDetachedTriggersStoryState,
        DialogFocusManagementStoryState, DialogInsideScrollStoryState, DialogNestedStoryState,
        DialogOpenFromMenuStoryState, DialogOutsideScrollStoryState, DialogStoryState,
        DialogUncontainedStoryState,
    },
    drawer_story::{
        DrawerDetachedStoryState, DrawerIndentStoryState, DrawerNestedStoryState,
        DrawerNonModalStoryState, DrawerSnapStoryState, DrawerStoryState,
        DrawerSwipeAreaStoryState, DrawerVirtualKeyboardStoryState,
    },
    popover_story::{
        PopoverAnimatingStoryState, PopoverControlledMultiStoryState,
        PopoverDetachedTriggersStoryState, PopoverOpenOnHoverStoryState, PopoverStoryState,
    },
    preview_card_story::{
        PreviewCardAnimatingStoryState, PreviewCardControlledMultiStoryState,
        PreviewCardDetachedTriggersStoryState, PreviewCardStoryState,
    },
    toast_story::{ToastStoryState, ToastUndoStoryState},
    tooltip_story::{
        TooltipAnimatingStoryState, TooltipControlledMultiStoryState,
        TooltipDetachedTriggersStoryState, TooltipStoryState,
    },
};
use storybooxus::storycore::ThemeMode;
use storybooxus::{StoryContext, StoryRenderCtx};

use crate::story;

pub(super) fn verify() {
    // alert-dialog
    let ctx = StoryContext::headless(story("alert-dialog").instantiate());
    StoryRenderCtx::<AlertDialogStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.open_count = 2;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("open_count".into(), "2".into())
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("open_count".into(), "0".into())
        ]
    );

    // alert-dialog-detached-triggers
    let ctx = StoryContext::headless(story("alert-dialog-detached-triggers").instantiate());
    StoryRenderCtx::<AlertDialogDetachedStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // alert-dialog-controlled-multiple-triggers
    let ctx =
        StoryContext::headless(story("alert-dialog-controlled-multiple-triggers").instantiate());
    StoryRenderCtx::<AlertDialogControlledMultiStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_trigger_id = String::from("alert-trigger-1");
            st.live_payload = String::from("Discard draft?");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_trigger_id".into(), "alert-trigger-1".into()),
            ("active_payload".into(), "Discard draft?".into()),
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

    // alert-dialog-open-from-menu
    let ctx = StoryContext::headless(story("alert-dialog-open-from-menu").instantiate());
    StoryRenderCtx::<AlertDialogOpenFromMenuStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // dialog
    let ctx = StoryContext::headless(story("dialog").instantiate());
    StoryRenderCtx::<DialogStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_open = true;
        st.live_open_count = 3;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("open_count".into(), "3".into())
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("open_count".into(), "0".into())
        ]
    );

    // dialog-nested
    let ctx = StoryContext::headless(story("dialog-nested").instantiate());
    StoryRenderCtx::<DialogNestedStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_nested_open = true;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("nested_open".into(), "true".into())
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("nested_open".into(), "false".into())
        ]
    );

    // dialog-focus-management
    let ctx = StoryContext::headless(story("dialog-focus-management").instantiate());
    StoryRenderCtx::<DialogFocusManagementStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // dialog-outside-scroll
    let ctx = StoryContext::headless(story("dialog-outside-scroll").instantiate());
    StoryRenderCtx::<DialogOutsideScrollStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // dialog-inside-scroll
    let ctx = StoryContext::headless(story("dialog-inside-scroll").instantiate());
    StoryRenderCtx::<DialogInsideScrollStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // dialog-uncontained
    let ctx = StoryContext::headless(story("dialog-uncontained").instantiate());
    StoryRenderCtx::<DialogUncontainedStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // dialog-detached-triggers
    let ctx = StoryContext::headless(story("dialog-detached-triggers").instantiate());
    StoryRenderCtx::<DialogDetachedTriggersStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // dialog-controlled-multiple-triggers
    let ctx = StoryContext::headless(story("dialog-controlled-multiple-triggers").instantiate());
    StoryRenderCtx::<DialogControlledMultipleTriggersStoryState>::new(
        ctx.clone(),
        ThemeMode::Light,
    )
    .update_state(|st, _| {
        st.live_open = true;
        st.live_trigger_id = String::from("dialog-trigger-2");
        st.live_payload = String::from("2");
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_trigger_id".into(), "dialog-trigger-2".into()),
            ("active_payload".into(), "2".into()),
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

    // dialog-open-from-menu
    let ctx = StoryContext::headless(story("dialog-open-from-menu").instantiate());
    StoryRenderCtx::<DialogOpenFromMenuStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);


    // drawer
    let ctx = StoryContext::headless(story("drawer").instantiate());
    StoryRenderCtx::<DrawerStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // drawer-indent
    let ctx = StoryContext::headless(story("drawer-indent").instantiate());
    StoryRenderCtx::<DrawerIndentStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // drawer-non-modal
    let ctx = StoryContext::headless(story("drawer-non-modal").instantiate());
    StoryRenderCtx::<DrawerNonModalStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.background_clicks = 3;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("background_clicks".into(), "3".into())
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("background_clicks".into(), "0".into())
        ]
    );

    // drawer-snap-points
    let ctx = StoryContext::headless(story("drawer-snap-points").instantiate());
    StoryRenderCtx::<DrawerSnapStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_snap = Drawer::SnapPoint::Fraction(1.0);
        },
    );
    assert_eq!(ctx.inspect_state()[0].1, "true");
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state()[0].1, "false");
    assert_eq!(
        ctx.inspect_state()[1].1,
        Drawer::SnapPoint::Rem(31.0).id()
    );

    // drawer-virtual-keyboard
    let ctx = StoryContext::headless(story("drawer-virtual-keyboard").instantiate());
    StoryRenderCtx::<DrawerVirtualKeyboardStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // drawer-nested
    let ctx = StoryContext::headless(story("drawer-nested").instantiate());
    StoryRenderCtx::<DrawerNestedStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_nested_open = true;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("nested_open".into(), "true".into())
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("nested_open".into(), "false".into())
        ]
    );

    // drawer-swipe-area
    let ctx = StoryContext::headless(story("drawer-swipe-area").instantiate());
    StoryRenderCtx::<DrawerSwipeAreaStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // drawer-detached
    let ctx = StoryContext::headless(story("drawer-detached").instantiate());
    StoryRenderCtx::<DrawerDetachedStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_payload = String::from("Billing");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_payload".into(), "Billing".into())
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("active_payload".into(), "none".into())
        ]
    );


    // popover
    let ctx = StoryContext::headless(story("popover").instantiate());
    StoryRenderCtx::<PopoverStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_open = true;
        st.open_count = 2;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("open_count".into(), "2".into())
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("open_count".into(), "0".into())
        ]
    );

    // popover-open-on-hover
    let ctx = StoryContext::headless(story("popover-open-on-hover").instantiate());
    StoryRenderCtx::<PopoverOpenOnHoverStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // popover-detached-triggers
    let ctx = StoryContext::headless(story("popover-detached-triggers").instantiate());
    StoryRenderCtx::<PopoverDetachedTriggersStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // popover-controlled-multiple-triggers
    let ctx = StoryContext::headless(story("popover-controlled-multiple-triggers").instantiate());
    StoryRenderCtx::<PopoverControlledMultiStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_trigger_id = String::from("popover-trigger-2");
            st.live_payload = String::from("Express 2-day delivery is available at checkout.");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_trigger_id".into(), "popover-trigger-2".into()),
            (
                "active_payload".into(),
                "Express 2-day delivery is available at checkout.".into(),
            ),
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

    // popover-animating
    let ctx = StoryContext::headless(story("popover-animating").instantiate());
    StoryRenderCtx::<PopoverAnimatingStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_panel = String::from("profile");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_panel".into(), "profile".into()),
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

    // preview-card
    let ctx = StoryContext::headless(story("preview-card").instantiate());
    StoryRenderCtx::<PreviewCardStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.open_count = 2;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("open_count".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("open_count".into(), "0".into()),
        ]
    );

    // preview-card-detached-triggers
    let ctx = StoryContext::headless(story("preview-card-detached-triggers").instantiate());
    StoryRenderCtx::<PreviewCardDetachedTriggersStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // preview-card-controlled-multiple-triggers
    let ctx =
        StoryContext::headless(story("preview-card-controlled-multiple-triggers").instantiate());
    StoryRenderCtx::<PreviewCardControlledMultiStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_trigger_id = String::from("trigger-2");
            st.live_payload = String::from("design");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_trigger_id".into(), "trigger-2".into()),
            ("active_payload".into(), "design".into()),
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

    // preview-card-animating
    let ctx = StoryContext::headless(story("preview-card-animating").instantiate());
    StoryRenderCtx::<PreviewCardAnimatingStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_topic = String::from("art");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_topic".into(), "art".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("active_topic".into(), "none".into()),
        ]
    );

    // tooltip
    let ctx = StoryContext::headless(story("tooltip").instantiate());
    StoryRenderCtx::<TooltipStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
        },
    );
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // tooltip-detached-triggers
    let ctx = StoryContext::headless(story("tooltip-detached-triggers").instantiate());
    StoryRenderCtx::<TooltipDetachedTriggersStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.live_open = true);
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "true".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("open".into(), "false".into())]);

    // tooltip-controlled-multiple-triggers
    let ctx =
        StoryContext::headless(story("tooltip-controlled-multiple-triggers").instantiate());
    StoryRenderCtx::<TooltipControlledMultiStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_trigger_id = String::from("trigger-2");
            st.live_payload = String::from("Italic");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_trigger_id".into(), "trigger-2".into()),
            ("active_payload".into(), "Italic".into()),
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

    // tooltip-animating
    let ctx = StoryContext::headless(story("tooltip-animating").instantiate());
    StoryRenderCtx::<TooltipAnimatingStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_payload = String::from("Set a timer");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("active_payload".into(), "Set a timer".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("active_payload".into(), "none".into()),
        ]
    );


    // toast (Default — Hero)
    let ctx = StoryContext::headless(story("toast").instantiate());
    StoryRenderCtx::<ToastStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_toast_count = 2;
        st.live_created_count = 4;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("toast_count".into(), "2".into()),
            ("created_count".into(), "4".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("toast_count".into(), "0".into()),
            ("created_count".into(), "0".into()),
        ]
    );

    // toast-undo
    let ctx = StoryContext::headless(story("toast-undo").instantiate());
    StoryRenderCtx::<ToastUndoStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_undone_count = 3;
        },
    );
    assert_eq!(ctx.inspect_state(), vec![("undone_count".into(), "3".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("undone_count".into(), "0".into())]);
}
