use monoxus_site::stories::{
    checkbox_story::{
        CheckboxGroupStoryState, CheckboxNestedParentStoryState, CheckboxParentStoryState,
        CheckboxStoryState,
    },
    field_story::{FieldStoryState, FieldsetStoryState},
    label_story::LabelStoryState,
    radio_group_story::RadioGroupStoryState,
    switch_story::SwitchStoryState,
    toggle_group_story::{ToggleGroupMultipleStoryState, ToggleGroupStoryState},
    toggle_story::ToggleStoryState,
};
use storybooxus::storycore::ThemeMode;
use storybooxus::{StoryContext, StoryRenderCtx};

use crate::story;

pub(super) fn verify() {
    // checkbox
    let ctx = StoryContext::headless(story("checkbox").instantiate());
    StoryRenderCtx::<CheckboxStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_checked = String::from("unchecked");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("checked".into(), "unchecked".into()),
            ("changes".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("checked".into(), "checked".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // checkbox-group
    let ctx = StoryContext::headless(story("checkbox-group").instantiate());
    StoryRenderCtx::<CheckboxGroupStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_values = vec![String::from("fuji-apple"), String::from("gala-apple")];
            st.change_count = 2;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("values".into(), "fuji-apple, gala-apple".into()),
            ("changes".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("values".into(), "fuji-apple".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // checkbox-parent
    let ctx = StoryContext::headless(story("checkbox-parent").instantiate());
    StoryRenderCtx::<CheckboxParentStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_values = vec![String::from("fuji-apple")];
            st.parent_state = String::from("indeterminate");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("values".into(), "fuji-apple".into()),
            ("parent".into(), "indeterminate".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("values".into(), "none".into()),
            ("parent".into(), "unchecked".into()),
        ]
    );

    // checkbox-nested-parent
    let ctx = StoryContext::headless(story("checkbox-nested-parent").instantiate());
    StoryRenderCtx::<CheckboxNestedParentStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.main_values = vec![String::from("view-dashboard")];
            st.management_values = vec![String::from("create-user")];
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("main".into(), "view-dashboard".into()),
            ("management".into(), "create-user".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("main".into(), "none".into()),
            ("management".into(), "none".into()),
        ]
    );

    // field
    let ctx = StoryContext::headless(story("field").instantiate());
    StoryRenderCtx::<FieldStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_value = String::from("Ada");
        st.change_count = 3;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "Ada".into()),
            ("changes".into(), "3".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "empty".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // field-fieldset
    let ctx = StoryContext::headless(story("field-fieldset").instantiate());
    StoryRenderCtx::<FieldsetStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.company = String::from("Acme");
            st.tax_id = String::from("12-3456789");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("company".into(), "Acme".into()),
            ("tax_id".into(), "12-3456789".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("company".into(), "empty".into()),
            ("tax_id".into(), "empty".into()),
        ]
    );

    // label
    let ctx = StoryContext::headless(story("label").instantiate());
    StoryRenderCtx::<LabelStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.clicks = 2;
    });
    assert_eq!(ctx.inspect_state(), vec![("clicks".into(), "2".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("clicks".into(), "0".into())]);

    // radio-group
    let ctx = StoryContext::headless(story("radio-group").instantiate());
    StoryRenderCtx::<RadioGroupStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("gala-apple");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "gala-apple".into()),
            ("changes".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "fuji-apple".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // switch
    let ctx = StoryContext::headless(story("switch").instantiate());
    StoryRenderCtx::<SwitchStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_checked = false;
        st.change_count = 1;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("checked".into(), "false".into()),
            ("changes".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("checked".into(), "true".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // toggle
    let ctx = StoryContext::headless(story("toggle").instantiate());
    StoryRenderCtx::<ToggleStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.pressed = true;
        st.toggles = 1;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("pressed".into(), "true".into()),
            ("toggles".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("pressed".into(), "false".into()),
            ("toggles".into(), "0".into()),
        ]
    );

    // toggle-group
    let ctx = StoryContext::headless(story("toggle-group").instantiate());
    StoryRenderCtx::<ToggleGroupStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.value = String::from("center");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "center".into()),
            ("changes".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "left".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // toggle-group-multiple
    let ctx = StoryContext::headless(story("toggle-group-multiple").instantiate());
    StoryRenderCtx::<ToggleGroupMultipleStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.values = vec![String::from("underline")];
            st.change_count = 2;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("values".into(), "underline".into()),
            ("changes".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("values".into(), "bold, italic".into()),
            ("changes".into(), "0".into()),
        ]
    );
}
