use monoxus_site::stories::{
    accordion_story::{
        AccordionHiddenUntilFoundStoryState, AccordionMultipleStoryState, AccordionStoryState,
    },
    button_story::{ButtonAsyncStoryState, ButtonStoryState},
    collapsible_story::CollapsibleStoryState,
    combobox_story::{
        ComboboxAsyncMultipleStoryState, ComboboxAsyncSingleStoryState,
        ComboboxCreateItemsStoryState, ComboboxGroupedStoryState, ComboboxMultipleStoryState,
        ComboboxStoryState, ComboboxVirtualizedStoryState,
    },
    scroll_area_story::{
        ScrollAreaBothStoryState, ScrollAreaScrollFadeStoryState, ScrollAreaStoryState,
    },
    select_story::{
        SelectGroupedStoryState, SelectMultipleStoryState, SelectObjectValuesStoryState,
        SelectStoryState,
    },
    tabs_story::{TabsAnimatedPanelsStoryState, TabsStoryState},
    toolbar_story::ToolbarStoryState,
};
use storybooxus::storycore::{StoryControls, ThemeMode};
use storybooxus::{StoryContext, StoryRenderCtx};

use crate::story;

pub(super) fn verify() {
    // combobox
    let ctx = StoryContext::headless(story("combobox").instantiate());
    StoryRenderCtx::<ComboboxStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_value = String::from("apple");
            st.live_input_value = String::from("Apple");
            st.open_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("value".into(), "apple".into()),
            ("input_value".into(), "Apple".into()),
            ("open_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("value".into(), "none".into()),
            ("input_value".into(), "none".into()),
            ("open_count".into(), "0".into()),
        ]
    );

    // combobox-create-items
    let ctx = StoryContext::headless(story("combobox-create-items").instantiate());
    StoryRenderCtx::<ComboboxCreateItemsStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_value = String::from("mango");
            st.live_input_value = String::from("Mango");
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("value".into(), "mango".into()),
            ("input_value".into(), "Mango".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("value".into(), "banana".into()),
            ("input_value".into(), "Banana".into()),
        ]
    );

    // combobox-grouped
    let ctx = StoryContext::headless(story("combobox-grouped").instantiate());
    StoryRenderCtx::<ComboboxGroupedStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_value = String::from("fruit-mango");
            st.live_input_value = String::from("Mango");
        },
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("value".into(), "none".into()),
            ("input_value".into(), "none".into()),
        ]
    );

    // combobox-multiple
    let ctx = StoryContext::headless(story("combobox-multiple").instantiate());
    StoryRenderCtx::<ComboboxMultipleStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.live_values = vec![String::from("ts"), String::from("rust")];
            st.live_input_value = String::from("ru");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("values".into(), "ts, rust".into()),
            ("input_value".into(), "ru".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("values".into(), "none".into()),
            ("input_value".into(), "none".into()),
        ]
    );

    // combobox-async-single
    let ctx = StoryContext::headless(story("combobox-async-single").instantiate());
    StoryRenderCtx::<ComboboxAsyncSingleStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_value = String::from("michael-foster");
            st.live_input_value = String::from("Michael");
            st.live_pending = true;
            st.live_error = String::from("err");
        });
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("value".into(), "none".into()),
            ("input_value".into(), "none".into()),
            ("pending".into(), "false".into()),
            ("error".into(), "none".into()),
        ]
    );

    // combobox-async-multiple
    let ctx = StoryContext::headless(story("combobox-async-multiple").instantiate());
    StoryRenderCtx::<ComboboxAsyncMultipleStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_values = vec![String::from("michael-foster")];
            st.live_input_value = String::from("Michael");
            st.live_pending = true;
            st.live_error = String::from("err");
        });
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("values".into(), "none".into()),
            ("input_value".into(), "none".into()),
            ("pending".into(), "false".into()),
            ("error".into(), "none".into()),
        ]
    );

    // combobox-virtualized
    let ctx = StoryContext::headless(story("combobox-virtualized").instantiate());
    StoryRenderCtx::<ComboboxVirtualizedStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_open = true;
            st.live_value = String::from("42");
            st.live_input_value = String::from("Item 0042");
            st.live_highlighted = String::from("42");
        });
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("value".into(), "none".into()),
            ("input_value".into(), "none".into()),
            ("highlighted".into(), "none".into()),
        ]
    );

    // accordion
    let ctx = StoryContext::headless(story("accordion").instantiate());
    StoryRenderCtx::<AccordionStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.active_value = String::from("item-1");
            st.open_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "item-1".into()),
            ("open_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "none".into()),
            ("open_count".into(), "0".into()),
        ]
    );

    // accordion-multiple
    let ctx = StoryContext::headless(story("accordion-multiple").instantiate());
    StoryRenderCtx::<AccordionMultipleStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.open_values = String::from("item-1, item-2");
            st.change_count = 2;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open_values".into(), "item-1, item-2".into()),
            ("change_count".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open_values".into(), "none".into()),
            ("change_count".into(), "0".into()),
        ]
    );

    // accordion-hidden-until-found
    let ctx = StoryContext::headless(story("accordion-hidden-until-found").instantiate());
    StoryRenderCtx::<AccordionHiddenUntilFoundStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.active_value = String::from("shipping");
            st.open_count = 1;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "shipping".into()),
            ("open_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "none".into()),
            ("open_count".into(), "0".into()),
        ]
    );

    // collapsible
    let ctx = StoryContext::headless(story("collapsible").instantiate());
    StoryRenderCtx::<CollapsibleStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_open = true;
            st.open_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("open_count".into(), "1".into()),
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


    // button
    let mut state = ButtonStoryState {
        label: String::from("Submit"),
        disabled: true,
        pending: true,
        focusable_when_disabled: true,
        clicks: 7,
    };
    state.reset_controls();
    assert_eq!(
        state,
        ButtonStoryState {
            clicks: 7,
            ..ButtonStoryState::default()
        }
    );

    let ctx = StoryContext::headless(story("button").instantiate());
    StoryRenderCtx::<ButtonStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.clicks = 3);
    assert_eq!(ctx.inspect_state(), vec![("clicks".into(), "3".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("clicks".into(), "0".into())]);

    // button-async
    let ctx = StoryContext::headless(story("button-async").instantiate());
    StoryRenderCtx::<ButtonAsyncStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| st.completed = 2);
    assert_eq!(ctx.inspect_state(), vec![("completed".into(), "2".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("completed".into(), "0".into())]);


    // tabs
    let ctx = StoryContext::headless(story("tabs").instantiate());
    StoryRenderCtx::<TabsStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.value = String::from("projects");
        st.change_count = 2;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "projects".into()),
            ("change_count".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "overview".into()),
            ("change_count".into(), "0".into()),
        ]
    );

    // toolbar
    let ctx = StoryContext::headless(story("toolbar").instantiate());
    StoryRenderCtx::<ToolbarStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.alignment = String::from("align-right");
            st.font = String::from("Arial");
            st.last_action = String::from("currency");
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("alignment".into(), "align-right".into()),
            ("font".into(), "Arial".into()),
            ("last_action".into(), "currency".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("alignment".into(), "none".into()),
            ("font".into(), "Helvetica".into()),
            ("last_action".into(), "none".into()),
        ]
    );

    // tabs-animated-panels
    let ctx = StoryContext::headless(story("tabs-animated-panels").instantiate());
    StoryRenderCtx::<TabsAnimatedPanelsStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.value = String::from("account");
            st.change_count = 3;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "account".into()),
            ("change_count".into(), "3".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "overview".into()),
            ("change_count".into(), "0".into()),
        ]
    );


    // select
    let ctx = StoryContext::headless(story("select").instantiate());
    StoryRenderCtx::<SelectStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_value = String::from("honeycrisp");
        st.live_open = true;
        st.live_highlighted = String::from("fuji");
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "honeycrisp".into()),
            ("open".into(), "true".into()),
            ("highlighted".into(), "fuji".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "none".into()),
            ("open".into(), "false".into()),
            ("highlighted".into(), "none".into()),
        ]
    );

    // select-grouped
    let ctx = StoryContext::headless(story("select-grouped").instantiate());
    StoryRenderCtx::<SelectGroupedStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("mango");
            st.live_open = true;
        },
    );
    assert_eq!(ctx.inspect_state()[0].1, "mango");
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state()[0].1, "none");

    // select-multiple
    let ctx = StoryContext::headless(story("select-multiple").instantiate());
    StoryRenderCtx::<SelectMultipleStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_values = vec![String::from("rust"), String::from("go")];
            st.live_open = true;
        },
    );
    assert_eq!(ctx.inspect_state()[0].1, "rust, go");
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state()[0].1, "javascript, typescript");

    // select-object-values
    let ctx = StoryContext::headless(story("select-object-values").instantiate());
    StoryRenderCtx::<SelectObjectValuesStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_value = String::from("overnight");
            st.live_open = true;
        });
    assert_eq!(ctx.inspect_state()[0].1, "overnight");
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state()[0].1, "standard");


    // scroll-area
    let ctx = StoryContext::headless(story("scroll-area").instantiate());
    StoryRenderCtx::<ScrollAreaStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.scroll_count = 3;
        },
    );
    assert_eq!(ctx.inspect_state(), vec![("scroll_count".into(), "3".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("scroll_count".into(), "0".into())]);

    // scroll-area-both
    let ctx = StoryContext::headless(story("scroll-area-both").instantiate());
    StoryRenderCtx::<ScrollAreaBothStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.scroll_count = 5;
        },
    );
    assert_eq!(ctx.inspect_state(), vec![("scroll_count".into(), "5".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("scroll_count".into(), "0".into())]);

    // scroll-area-scroll-fade
    let ctx = StoryContext::headless(story("scroll-area-scroll-fade").instantiate());
    StoryRenderCtx::<ScrollAreaScrollFadeStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.scroll_count = 2;
        });
    assert_eq!(ctx.inspect_state(), vec![("scroll_count".into(), "2".into())]);
    ctx.sync_runtime_after_remount();
    assert_eq!(ctx.inspect_state(), vec![("scroll_count".into(), "0".into())]);

}
