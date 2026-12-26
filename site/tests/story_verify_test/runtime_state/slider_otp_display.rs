use monoxus_site::stories::{
    avatar_story::AvatarStoryState,
    otp_field_story::{
        OtpFieldAlphanumericStoryState, OtpFieldCustomSanitizeStoryState,
        OtpFieldGroupedStoryState, OtpFieldPasswordStoryState, OtpFieldStoryState,
    },
    slider_story::{
        SliderEdgeAlignmentStoryState, SliderMarksStoryState, SliderRangeStoryState,
        SliderStepsStoryState, SliderStoryState, SliderVerticalStoryState,
    },
};
use storybooxus::storycore::ThemeMode;
use storybooxus::{StoryContext, StoryRenderCtx};

use super::render_stage;
use crate::story;

pub(super) fn verify() {
    // avatar (state inspector + SSR contract)
    let ctx = StoryContext::headless(story("avatar").instantiate());
    StoryRenderCtx::<AvatarStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_status = String::from("loaded");
        st.transition_count = 1;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("loading_status".into(), "loaded".into()),
            ("transitions".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("loading_status".into(), "idle".into()),
            ("transitions".into(), "0".into()),
        ]
    );
    let avatar_html = render_stage(&story("avatar"));
    assert!(avatar_html.contains("data-avatar-root"), "{avatar_html}");
    assert!(avatar_html.contains(">LT<"), "{avatar_html}");

    // meter (SSR contract)
    let meter_html = render_stage(&story("meter"));
    assert!(meter_html.contains("role=\"meter\""), "{meter_html}");
    assert!(meter_html.contains("Storage Used"), "{meter_html}");
    assert!(meter_html.contains("24%"), "{meter_html}");

    // progress (SSR contract — deterministic 20%)
    let progress_html = render_stage(&story("progress"));
    assert!(
        progress_html.contains("role=\"progressbar\""),
        "{progress_html}"
    );
    assert!(progress_html.contains("Export data"), "{progress_html}");
    assert!(progress_html.contains("20%"), "{progress_html}");

    // separator (SSR contract)
    let sep_html = render_stage(&story("separator"));
    assert!(sep_html.contains("role=\"separator\""), "{sep_html}");
    assert!(
        sep_html.contains("aria-orientation=\"vertical\""),
        "{sep_html}"
    );
    assert!(sep_html.contains(">Home<"), "{sep_html}");
    assert!(sep_html.contains(">Sign up<"), "{sep_html}");

    // otp-field
    let ctx = StoryContext::headless(story("otp-field").instantiate());
    StoryRenderCtx::<OtpFieldStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("123456");
            st.last_completed = String::from("123456");
            st.change_count = 6;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "123456".into()),
            ("completed".into(), "123456".into()),
            ("changes".into(), "6".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "empty".into()),
            ("completed".into(), "empty".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // otp-field-alphanumeric
    let ctx = StoryContext::headless(story("otp-field-alphanumeric").instantiate());
    StoryRenderCtx::<OtpFieldAlphanumericStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_value = String::from("A7C9XZ");
            st.change_count = 1;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "A7C9XZ".into()),
            ("changes".into(), "1".into()),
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

    // otp-field-grouped
    let ctx = StoryContext::headless(story("otp-field-grouped").instantiate());
    StoryRenderCtx::<OtpFieldGroupedStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("123");
            st.change_count = 3;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "123".into()), ("changes".into(), "3".into())]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "empty".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // otp-field-custom-sanitize
    let ctx = StoryContext::headless(story("otp-field-custom-sanitize").instantiate());
    StoryRenderCtx::<OtpFieldCustomSanitizeStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_value = String::from("AB12");
            st.last_invalid = String::from("!");
            st.invalid_count = 1;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "AB12".into()),
            ("last_invalid".into(), "!".into()),
            ("invalid_events".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "empty".into()),
            ("last_invalid".into(), "empty".into()),
            ("invalid_events".into(), "0".into()),
        ]
    );

    // otp-field-password
    let ctx = StoryContext::headless(story("otp-field-password").instantiate());
    StoryRenderCtx::<OtpFieldPasswordStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("998877");
            st.change_count = 2;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "998877".into()),
            ("changes".into(), "2".into()),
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

    // slider
    let ctx = StoryContext::headless(story("slider").instantiate());
    StoryRenderCtx::<SliderStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(|st, _| {
        st.live_value = String::from("60");
        st.committed_value = String::from("60");
        st.change_count = 2;
    });
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "60".into()),
            ("committed".into(), "60".into()),
            ("changes".into(), "2".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "25".into()),
            ("committed".into(), "25".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // slider-range-slider
    let ctx = StoryContext::headless(story("slider-range-slider").instantiate());
    StoryRenderCtx::<SliderRangeStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("30, 70");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "30, 70".into()),
            ("changes".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("value".into(), "25, 45".into()),
            ("changes".into(), "0".into()),
        ]
    );

    // slider-steps
    let ctx = StoryContext::headless(story("slider-steps").instantiate());
    StoryRenderCtx::<SliderStepsStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("700");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "700".into()), ("changes".into(), "1".into())]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "400".into()), ("changes".into(), "0".into())]
    );

    // slider-marks
    let marks_html = render_stage(&story("slider-marks"));
    assert!(marks_html.contains("data-monoxus-slider-mark=\"\""), "{marks_html}");
    assert!(marks_html.contains("aria-hidden=\"true\""), "{marks_html}");
    assert!(
        marks_html.contains("data-monoxus-slider-mark-label=\"\""),
        "{marks_html}"
    );
    let ctx = StoryContext::headless(story("slider-marks").instantiate());
    StoryRenderCtx::<SliderMarksStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("75");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "75".into()), ("changes".into(), "1".into())]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "40".into()), ("changes".into(), "0".into())]
    );

    // slider-edge-alignment
    let ctx = StoryContext::headless(story("slider-edge-alignment").instantiate());
    StoryRenderCtx::<SliderEdgeAlignmentStoryState>::new(ctx.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.live_value = String::from("100");
            st.change_count = 1;
        });
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "100".into()), ("changes".into(), "1".into())]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "25".into()), ("changes".into(), "0".into())]
    );

    // slider-vertical
    let ctx = StoryContext::headless(story("slider-vertical").instantiate());
    StoryRenderCtx::<SliderVerticalStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.live_value = String::from("80");
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "80".into()), ("changes".into(), "1".into())]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![("value".into(), "35".into()), ("changes".into(), "0".into())]
    );
}
