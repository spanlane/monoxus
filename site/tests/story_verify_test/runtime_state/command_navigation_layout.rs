use monoxus_site::stories::{
    carousel_story::{
        CarouselAutoplayStoryState, CarouselStoryState, CarouselVerticalStoryState,
    },
    command_story::{CommandDialogStoryState, CommandStoryState},
    pagination_story::{PaginationSiblingsStoryState, PaginationStoryState},
    rating_group_story::{RatingGroupHalfStarsStoryState, RatingGroupStoryState},
    resizable_story::ResizableStoryState,
};
use storybooxus::storycore::ThemeMode;
use storybooxus::{StoryContext, StoryRenderCtx};

use super::render_stage;
use crate::story;

pub(super) fn verify() {
    // 1. accessible-icon (SSR contract)
    let ai_html = render_stage(&story("accessible-icon"));
    assert!(ai_html.contains("data-visually-hidden-root"), "{ai_html}");
    assert!(ai_html.contains("aria-hidden=\"true\""), "{ai_html}");
    assert!(ai_html.contains(">Search<"), "{ai_html}");

    // 2. aspect-ratio & aspect-ratio-square (SSR contract)
    let ar_html = render_stage(&story("aspect-ratio"));
    assert!(ar_html.contains("data-aspect-ratio-wrapper"), "{ar_html}");
    assert!(ar_html.contains("data-aspect-ratio-root"), "{ar_html}");
    assert!(ar_html.contains(">16:9<"), "{ar_html}");

    let ar_sq_html = render_stage(&story("aspect-ratio-square"));
    assert!(
        ar_sq_html.contains("data-aspect-ratio-wrapper"),
        "{ar_sq_html}"
    );
    assert!(ar_sq_html.contains(">1:1<"), "{ar_sq_html}");

    // 3. visually-hidden (SSR contract)
    let vh_html = render_stage(&story("visually-hidden"));
    assert!(vh_html.contains("data-visually-hidden-root"), "{vh_html}");
    assert!(vh_html.contains(">Add to bookmarks<"), "{vh_html}");

    // 4. command
    let ctx = StoryContext::headless(story("command").instantiate());
    StoryRenderCtx::<CommandStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.active_value = String::from("Calendar");
            st.last_selected = String::from("Calendar");
            st.select_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "Calendar".into()),
            ("last_selected".into(), "Calendar".into()),
            ("select_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_value".into(), "none".into()),
            ("last_selected".into(), "none".into()),
            ("select_count".into(), "0".into()),
        ]
    );
    let cmd_html = render_stage(&story("command"));
    assert!(cmd_html.contains("data-command-root"), "{cmd_html}");
    assert!(cmd_html.contains("data-command-input"), "{cmd_html}");
    assert!(cmd_html.contains("Calendar"), "{cmd_html}");

    // 5. command-dialog
    let ctx = StoryContext::headless(story("command-dialog").instantiate());
    StoryRenderCtx::<CommandDialogStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.open = true;
            st.last_selected = String::from("Profile");
            st.select_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "true".into()),
            ("last_selected".into(), "Profile".into()),
            ("select_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("open".into(), "false".into()),
            ("last_selected".into(), "none".into()),
            ("select_count".into(), "0".into()),
        ]
    );
    let cmd_dlg_html = render_stage(&story("command-dialog"));
    assert!(
        cmd_dlg_html.contains("Open Command Menu"),
        "{cmd_dlg_html}"
    );

    // 6. carousel, carousel-vertical, carousel-autoplay
    let ctx = StoryContext::headless(story("carousel").instantiate());
    StoryRenderCtx::<CarouselStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.active_slide = 2;
            st.select_count = 2;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_slide".into(), "2".into()),
            ("select_count".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_slide".into(), "0".into()),
            ("select_count".into(), "0".into()),
        ]
    );
    let car_html = render_stage(&story("carousel"));
    assert!(car_html.contains("aria-roledescription=\"carousel\""), "{car_html}");
    assert!(car_html.contains("Composable Parts"), "{car_html}");

    let ctx = StoryContext::headless(story("carousel-vertical").instantiate());
    StoryRenderCtx::<CarouselVerticalStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.active_slide = 1;
            st.select_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_slide".into(), "1".into()),
            ("select_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_slide".into(), "0".into()),
            ("select_count".into(), "0".into()),
        ]
    );
    let car_v_html = render_stage(&story("carousel-vertical"));
    assert!(
        car_v_html.contains("data-orientation=\"vertical\""),
        "{car_v_html}"
    );

    let ctx = StoryContext::headless(story("carousel-autoplay").instantiate());
    StoryRenderCtx::<CarouselAutoplayStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.active_slide = 1;
            st.select_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_slide".into(), "1".into()),
            ("select_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("active_slide".into(), "0".into()),
            ("select_count".into(), "0".into()),
        ]
    );
    let car_a_html = render_stage(&story("carousel-autoplay"));
    assert!(car_a_html.contains("Autoplay"), "{car_a_html}");

    // 7. pagination & pagination-siblings
    let ctx = StoryContext::headless(story("pagination").instantiate());
    StoryRenderCtx::<PaginationStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.current_page = 5;
            st.change_count = 2;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("current_page".into(), "5".into()),
            ("change_count".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("current_page".into(), "3".into()),
            ("change_count".into(), "0".into()),
        ]
    );
    let pag_html = render_stage(&story("pagination"));
    assert!(
        pag_html.contains("data-monoxus-pagination-root"),
        "{pag_html}"
    );
    assert!(pag_html.contains("aria-current=\"page\""), "{pag_html}");

    let ctx = StoryContext::headless(story("pagination-siblings").instantiate());
    StoryRenderCtx::<PaginationSiblingsStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.current_page = 9;
            st.change_count = 1;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("current_page".into(), "9".into()),
            ("change_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("current_page".into(), "7".into()),
            ("change_count".into(), "0".into()),
        ]
    );

    // 8. rating-group & rating-group-half-stars
    let ctx = StoryContext::headless(story("rating-group").instantiate());
    StoryRenderCtx::<RatingGroupStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = 4.0;
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("live_value".into(), "4.0".into()),
            ("change_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("live_value".into(), "3.0".into()),
            ("change_count".into(), "0".into()),
        ]
    );
    let rg_html = render_stage(&story("rating-group"));
    assert!(rg_html.contains("data-rating-group-root"), "{rg_html}");
    assert!(rg_html.contains("data-rating-group-item"), "{rg_html}");

    let ctx = StoryContext::headless(story("rating-group-half-stars").instantiate());
    StoryRenderCtx::<RatingGroupHalfStarsStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_value = 4.5;
            st.change_count = 1;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("live_value".into(), "4.5".into()),
            ("change_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("live_value".into(), "3.5".into()),
            ("change_count".into(), "0".into()),
        ]
    );

    // 9. resizable
    let ctx = StoryContext::headless(story("resizable").instantiate());
    StoryRenderCtx::<ResizableStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.layout = String::from("40% / 60%");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("layout".into(), "40% / 60%".into()),
            ("change_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("layout".into(), "35% / 65%".into()),
            ("change_count".into(), "0".into()),
        ]
    );
    let res_html = render_stage(&story("resizable"));
    assert!(
        res_html.contains("data-panel-group-direction=\"horizontal\""),
        "{res_html}"
    );
    assert!(res_html.contains("role=\"separator\""), "{res_html}");
}
