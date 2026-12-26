use monoxus_site::stories::{
    calendar_story::{
        CalendarMaxDaysStoryState, CalendarPresetsStoryState, CalendarSelectsStoryState,
        CalendarStoryState,
    },
    date_field_story::{DateFieldStoryState, DateFieldValidationStoryState},
    date_picker_story::DatePickerStoryState,
    date_range_field_story::DateRangeFieldStoryState,
    date_range_picker_story::DateRangePickerStoryState,
    range_calendar_story::{
        RangeCalendarExcludeDisabledStoryState, RangeCalendarMinMaxStoryState,
        RangeCalendarStoryState,
    },
    time_field_story::{TimeFieldStoryState, TimeFieldValidationStoryState},
    time_range_field_story::TimeRangeFieldStoryState,
};
use storybooxus::storycore::ThemeMode;
use storybooxus::{StoryContext, StoryRenderCtx};

use super::render_stage;
use crate::story;

pub(super) fn verify() {
    // 1. calendar (Default + variants)
    let ctx = StoryContext::headless(story("calendar").instantiate());
    StoryRenderCtx::<CalendarStoryState>::new(ctx.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.selected = "2026-05-20".into();
            st.placeholder = "2026-05-20".into();
            st.change_count = 1;
        },
    );
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("selected".into(), "2026-05-20".into()),
            ("placeholder".into(), "2026-05-20".into()),
            ("change_count".into(), "1".into()),
        ]
    );
    ctx.sync_runtime_after_remount();
    assert_eq!(
        ctx.inspect_state(),
        vec![
            ("selected".into(), "2026-05-14".into()),
            ("placeholder".into(), "2026-05-14".into()),
            ("change_count".into(), "0".into()),
        ]
    );
    let cal_html = render_stage(&story("calendar"));
    assert!(cal_html.contains("data-calendar-root"), "{cal_html}");
    assert!(cal_html.contains("May 2026"), "{cal_html}");
    assert!(cal_html.contains("data-value=\"2026-05-14\""), "{cal_html}");
    assert!(cal_html.contains("data-today"), "{cal_html}");

    let ctx_sel = StoryContext::headless(story("calendar-selects").instantiate());
    StoryRenderCtx::<CalendarSelectsStoryState>::new(ctx_sel.clone(), ThemeMode::Light)
        .update_state(|st, _| st.change_count = 2);
    ctx_sel.sync_runtime_after_remount();
    assert_eq!(ctx_sel.inspect_state()[2], ("change_count".into(), "0".into()));
    let cal_sel_html = render_stage(&story("calendar-selects"));
    assert!(cal_sel_html.contains("data-calendar-month-select"), "{cal_sel_html}");
    assert!(cal_sel_html.contains("data-calendar-year-select"), "{cal_sel_html}");

    let ctx_pre = StoryContext::headless(story("calendar-presets").instantiate());
    StoryRenderCtx::<CalendarPresetsStoryState>::new(ctx_pre.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.selected = "2026-05-21".into();
            st.change_count = 1;
        });
    ctx_pre.sync_runtime_after_remount();
    assert_eq!(ctx_pre.inspect_state()[0], ("selected".into(), "2026-05-14".into()));
    let cal_pre_html = render_stage(&story("calendar-presets"));
    assert!(cal_pre_html.contains(">Tomorrow<"), "{cal_pre_html}");

    let ctx_max = StoryContext::headless(story("calendar-max-days").instantiate());
    StoryRenderCtx::<CalendarMaxDaysStoryState>::new(ctx_max.clone(), ThemeMode::Light)
        .update_state(|st, _| st.selected_count = 3);
    ctx_max.sync_runtime_after_remount();
    assert_eq!(ctx_max.inspect_state()[0], ("selected_count".into(), "2".into()));

    // 2. range-calendar (Default + variants)
    let ctx_rc = StoryContext::headless(story("range-calendar").instantiate());
    StoryRenderCtx::<RangeCalendarStoryState>::new(ctx_rc.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.range_start = "2026-05-18".into();
            st.range_end = "2026-05-22".into();
            st.change_count = 1;
        },
    );
    ctx_rc.sync_runtime_after_remount();
    assert_eq!(ctx_rc.inspect_state()[0], ("start".into(), "2026-05-10".into()));
    assert_eq!(ctx_rc.inspect_state()[1], ("end".into(), "2026-05-16".into()));
    let rc_html = render_stage(&story("range-calendar"));
    assert!(rc_html.contains("data-range-calendar-root"), "{rc_html}");
    assert!(rc_html.contains("data-selection-start"), "{rc_html}");
    assert!(rc_html.contains("data-selection-end"), "{rc_html}");

    let ctx_rc_mm = StoryContext::headless(story("range-calendar-min-max").instantiate());
    StoryRenderCtx::<RangeCalendarMinMaxStoryState>::new(ctx_rc_mm.clone(), ThemeMode::Light)
        .update_state(|st, _| st.change_count = 1);
    ctx_rc_mm.sync_runtime_after_remount();
    assert_eq!(ctx_rc_mm.inspect_state()[2], ("change_count".into(), "0".into()));

    let ctx_rc_ex = StoryContext::headless(story("range-calendar-exclude-disabled").instantiate());
    StoryRenderCtx::<RangeCalendarExcludeDisabledStoryState>::new(
        ctx_rc_ex.clone(),
        ThemeMode::Light,
    )
    .update_state(|st, _| st.change_count = 1);
    ctx_rc_ex.sync_runtime_after_remount();
    assert_eq!(ctx_rc_ex.inspect_state()[0], ("start".into(), "2026-05-11".into()));

    // 3. date-field (Default + validation)
    let ctx_df = StoryContext::headless(story("date-field").instantiate());
    StoryRenderCtx::<DateFieldStoryState>::new(ctx_df.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.value = "2026-05-20".into();
            st.change_count = 1;
        },
    );
    ctx_df.sync_runtime_after_remount();
    assert_eq!(ctx_df.inspect_state()[0], ("value".into(), "2026-05-14".into()));
    let df_html = render_stage(&story("date-field"));
    assert!(df_html.contains("data-date-field-input"), "{df_html}");
    assert!(df_html.contains("role=\"spinbutton\""), "{df_html}");
    assert!(df_html.contains(">Birthday<"), "{df_html}");

    let ctx_dfv = StoryContext::headless(story("date-field-validation").instantiate());
    StoryRenderCtx::<DateFieldValidationStoryState>::new(ctx_dfv.clone(), ThemeMode::Light)
        .update_state(|st, _| st.invalid_reason = "Min".into());
    ctx_dfv.sync_runtime_after_remount();
    assert_eq!(ctx_dfv.inspect_state()[1], ("invalid_reason".into(), "valid".into()));

    // 4. time-field (Default + validation)
    let ctx_tf = StoryContext::headless(story("time-field").instantiate());
    StoryRenderCtx::<TimeFieldStoryState>::new(ctx_tf.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.value = "10:15:00".into();
            st.change_count = 1;
        },
    );
    ctx_tf.sync_runtime_after_remount();
    assert_eq!(ctx_tf.inspect_state()[0], ("value".into(), "09:30:00".into()));
    let tf_html = render_stage(&story("time-field"));
    assert!(tf_html.contains("data-time-field-input"), "{tf_html}");
    assert!(tf_html.contains(">Appointment time<"), "{tf_html}");

    let ctx_tfv = StoryContext::headless(story("time-field-validation").instantiate());
    StoryRenderCtx::<TimeFieldValidationStoryState>::new(ctx_tfv.clone(), ThemeMode::Light)
        .update_state(|st, _| st.invalid_reason = "Max".into());
    ctx_tfv.sync_runtime_after_remount();
    assert_eq!(ctx_tfv.inspect_state()[1], ("invalid_reason".into(), "valid".into()));

    // 5. date-range-field
    let ctx_drf = StoryContext::headless(story("date-range-field").instantiate());
    StoryRenderCtx::<DateRangeFieldStoryState>::new(ctx_drf.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.range_start = "2026-05-12".into();
            st.change_count = 1;
        });
    ctx_drf.sync_runtime_after_remount();
    assert_eq!(ctx_drf.inspect_state()[0], ("start".into(), "2026-05-10".into()));
    let drf_html = render_stage(&story("date-range-field"));
    assert!(drf_html.contains("data-date-range-field-root"), "{drf_html}");
    assert!(drf_html.contains("data-range-field-part=\"start\""), "{drf_html}");
    assert!(drf_html.contains("data-range-field-part=\"end\""), "{drf_html}");

    // 6. time-range-field
    let ctx_trf = StoryContext::headless(story("time-range-field").instantiate());
    StoryRenderCtx::<TimeRangeFieldStoryState>::new(ctx_trf.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.range_end = "18:00:00".into();
            st.change_count = 1;
        });
    ctx_trf.sync_runtime_after_remount();
    assert_eq!(ctx_trf.inspect_state()[1], ("end".into(), "17:30:00".into()));
    let trf_html = render_stage(&story("time-range-field"));
    assert!(trf_html.contains("data-time-range-field-root"), "{trf_html}");
    assert!(trf_html.contains(">Business hours<"), "{trf_html}");

    // 7. date-picker
    let ctx_dp = StoryContext::headless(story("date-picker").instantiate());
    StoryRenderCtx::<DatePickerStoryState>::new(ctx_dp.clone(), ThemeMode::Light).update_state(
        |st, _| {
            st.open = true;
            st.change_count = 1;
        },
    );
    ctx_dp.sync_runtime_after_remount();
    assert_eq!(ctx_dp.inspect_state()[1], ("open".into(), "false".into()));
    let dp_html = render_stage(&story("date-picker"));
    assert!(dp_html.contains("data-date-field-input"), "{dp_html}");
    assert!(dp_html.contains("data-segment=\"trigger\""), "{dp_html}");

    // 8. date-range-picker
    let ctx_drp = StoryContext::headless(story("date-range-picker").instantiate());
    StoryRenderCtx::<DateRangePickerStoryState>::new(ctx_drp.clone(), ThemeMode::Light)
        .update_state(|st, _| {
            st.open = true;
            st.change_count = 1;
        });
    ctx_drp.sync_runtime_after_remount();
    assert_eq!(ctx_drp.inspect_state()[2], ("open".into(), "false".into()));
    let drp_html = render_stage(&story("date-range-picker"));
    assert!(drp_html.contains("data-date-range-field-root"), "{drp_html}");
    assert!(drp_html.contains("data-segment=\"trigger\""), "{drp_html}");
}
