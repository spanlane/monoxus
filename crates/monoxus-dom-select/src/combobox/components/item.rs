use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::combobox::{
    attrs::ComboboxItemIndicatorAttrs,
    runtime::use_combobox_context,
    types::{
        ComboboxGroupContext, ComboboxHighlightReason, ComboboxItemContext,
        ComboboxItemRenderState, ComboboxRowContext,
    },
};
use monoxus_dom_foundation::foundation::{
    compose::{collect_user_attrs, merge_props, push_attr_opt, push_event_handler},
    state::sync_signal,
};

const DRAG_THRESHOLD_PX: f64 = 4.0;

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(into)]
    pub value: String,
    #[props(default, into)]
    pub label: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub index: Option<usize>,
    #[props(default)]
    pub on_highlight: Option<EventHandler<()>>,
    #[props(default)]
    pub on_unhighlight: Option<EventHandler<()>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<ComboboxItemRenderState, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxItem(props: ComboboxItemProps) -> Element {
    let ctx = use_combobox_context();
    let label_str = props.label.clone().unwrap_or_else(|| props.value.clone());
    let item_id = props
        .id
        .clone()
        .unwrap_or_else(|| ctx.runtime.relationships().item_id(&props.value));
    let group_id = try_consume_context::<ComboboxGroupContext>().map(|g| g.group_id);
    let in_row = try_consume_context::<ComboboxRowContext>().is_some();

    // DEF-CBX-12: Track latest dynamic `item_id` so prop ID changes unregister the stale ID
    // and `use_drop` always unregisters the current ID.
    let tracked_dom_id: Rc<RefCell<Option<String>>> = use_hook(|| Rc::new(RefCell::new(None)));
    let tracked_value: Rc<RefCell<Option<String>>> = use_hook(|| Rc::new(RefCell::new(None)));

    {
        let rt = ctx.runtime.clone();
        let v = props.value.clone();
        let l = label_str.clone();
        let dom_id = item_id.clone();
        let dis = props.disabled;
        let gid = group_id.clone();
        let idx = props.index;
        let tracked = Rc::clone(&tracked_dom_id);
        let tracked_v = Rc::clone(&tracked_value);
        use_effect(use_reactive(
            (&v, &l, &dom_id, &dis, &gid, &idx),
            move |(val, lbl, id, disabled, grp, explicit_index)| {
                if rt.is_virtualized_seeded_untracked() {
                    if let Some(prev_id) = tracked.borrow_mut().take() {
                        rt.unregister_item(&prev_id);
                    }
                    if let Some(prev_v) = tracked_v.borrow_mut().take() {
                        rt.unregister_item_index(&prev_v);
                    }
                    return;
                }
                let prev = tracked.borrow().clone();
                if let Some(prev_id) = prev
                    && prev_id != id
                {
                    rt.unregister_item(&prev_id);
                }
                if let Some(prev_v) = tracked_v.borrow().clone()
                    && prev_v != val
                {
                    rt.unregister_item_index(&prev_v);
                }
                *tracked.borrow_mut() = Some(id.clone());
                *tracked_v.borrow_mut() = Some(val.clone());
                if let Some(i) = explicit_index {
                    rt.register_item_index(val.clone(), i);
                } else {
                    rt.unregister_item_index(&val);
                }
                rt.register_item_with_group(val, lbl, id, disabled, grp);
            },
        ));
    }

    {
        let rt = ctx.runtime.clone();
        let tracked = Rc::clone(&tracked_dom_id);
        let tracked_v = Rc::clone(&tracked_value);
        use_drop(move || {
            if let Some(dom_id) = tracked.borrow_mut().take() {
                rt.unregister_item(&dom_id);
            }
            if let Some(val) = tracked_v.borrow_mut().take() {
                rt.unregister_item_index(&val);
            }
        });
    }

    let is_visible = ctx.runtime.item_matches_filter(&props.value, &label_str);

    let attrs = ctx
        .runtime
        .item_attributes(item_id, &props.value, &label_str, props.disabled)
        .with_grid_cell(in_row);
    let is_hl = is_visible && attrs.is_highlighted();
    let is_sel = attrs.is_selected();
    let is_dis = attrs.is_disabled();
    let render_state = ComboboxItemRenderState {
        selected: is_sel,
        highlighted: is_hl,
    };

    let mut sel_sig = use_signal(|| is_sel);
    let mut hl_sig = use_signal(|| is_hl);
    let mut dis_sig = use_signal(|| is_dis);
    sync_signal(&mut sel_sig, is_sel);
    sync_signal(&mut hl_sig, is_hl);
    sync_signal(&mut dis_sig, is_dis);

    use_context_provider(|| ComboboxItemContext {
        value: props.value.clone(),
        selected: sel_sig,
        highlighted: hl_sig,
        disabled: dis_sig,
    });

    let mut prev_hl = use_signal(|| false);
    use_effect(use_reactive((&is_hl,), {
        let hl_cb = props.on_highlight;
        let unhl_cb = props.on_unhighlight;
        move |(current_hl,)| {
            let was_hl = *prev_hl.peek();
            if current_hl && !was_hl {
                prev_hl.set(true);
                if let Some(ref cb) = hl_cb {
                    cb.call(());
                }
            } else if !current_hl && was_hl {
                prev_hl.set(false);
                if let Some(ref cb) = unhl_cb {
                    cb.call(());
                }
            }
        }
    }));

    // Gate rendered DOM on active filter match while keeping this component instance
    // mounted so option registration stays intact when the query is cleared.
    if !is_visible {
        return rsx! {};
    }

    // Prevent mousedown/pointerdown focus transfer so `<input>` keeps DOM focus.
    let on_mouse_down = EventHandler::new(move |evt: MouseEvent| {
        evt.prevent_default();
    });

    let pd_rt = ctx.runtime.clone();
    let pd_val = props.value.clone();
    let on_pointer_down = EventHandler::new(move |evt: PointerEvent| {
        evt.prevent_default();
        pd_rt.set_suppress_next_click(false);
        if !is_dis {
            let coords = evt.client_coordinates();
            pd_rt.record_pressed_item(&pd_val, coords.x, coords.y);
        }
    });

    // DEF-CBX-07 / CBX-9: Enforce 4px drag threshold suppressing `onclick`, and prevent
    // double-selection on stationary scroll cross-item release.
    let pu_rt = ctx.runtime.clone();
    let pu_val = props.value.clone();
    let on_pointer_up = EventHandler::new(move |evt: PointerEvent| {
        if is_dis {
            return;
        }
        if let Some(press) = pu_rt.take_pressed_item() {
            let coords = evt.client_coordinates();
            let dx = coords.x - press.client_x;
            let dy = coords.y - press.client_y;
            let dist = dx.hypot(dy);
            if dist >= DRAG_THRESHOLD_PX {
                pu_rt.set_suppress_next_click(true);
            } else if press.value != pu_val {
                evt.prevent_default();
                pu_rt.set_suppress_next_click(true);
                pu_rt.select_item(&press.value);
            }
        }
    });

    let clk_rt = ctx.runtime.clone();
    let clk_val = props.value.clone();
    let user_on_click = props.on_click;
    let on_click = EventHandler::new(move |evt: MouseEvent| {
        if let Some(ref cb) = user_on_click {
            cb.call(evt.clone());
        }
        if is_dis {
            return;
        }
        evt.stop_propagation();
        if clk_rt.take_suppress_next_click() {
            return;
        }
        clk_rt.select_item(&clk_val);
    });

    let pm_rt = ctx.runtime.clone();
    let pm_val = props.value.clone();
    let pm_idx = props.index;
    let on_pointer_move = EventHandler::new(move |evt: PointerEvent| {
        if is_dis
            || evt.pointer_type() == "touch"
            || !pm_rt.is_open()
            || !pm_rt.highlight_item_on_hover_untracked()
        {
            return;
        }
        pm_rt.set_highlighted_with_reason_and_index(
            Some(pm_val.clone()),
            false,
            ComboboxHighlightReason::Pointer,
            pm_idx,
        );
    });

    let id_str = attrs.id().to_owned();
    let role_str = attrs.role();
    let aria_selected = attrs.aria_selected();
    let aria_disabled = attrs.aria_disabled();
    let data_value = attrs.data_value().to_owned();
    let data_label = attrs.data_label().to_owned();
    let data_disabled = attrs.data_disabled();
    let data_highlighted = attrs.data_highlighted();
    let data_selected = attrs.data_selected();

    let mut base = Vec::with_capacity(15);
    base.push(Attribute::new("id", id_str, None, false));
    base.push(Attribute::new("role", role_str, None, false));
    base.push(Attribute::new("aria-selected", aria_selected, None, false));
    push_attr_opt(&mut base, "aria-disabled", aria_disabled);
    base.push(Attribute::new("data-combobox-item", "", None, false));
    base.push(Attribute::new("data-value", data_value, None, false));
    base.push(Attribute::new("data-label", data_label, None, false));
    push_attr_opt(&mut base, "data-disabled", data_disabled);
    push_attr_opt(&mut base, "data-highlighted", data_highlighted);
    push_attr_opt(&mut base, "data-selected", data_selected);
    push_event_handler(&mut base, "onmousedown", Some(on_mouse_down));
    push_event_handler(&mut base, "onpointerdown", Some(on_pointer_down));
    push_event_handler(&mut base, "onpointerup", Some(on_pointer_up));
    push_event_handler(&mut base, "onclick", Some(on_click));
    push_event_handler(&mut base, "onpointermove", Some(on_pointer_move));

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    let body = if let Some(ref render_children) = props.render_children {
        render_children.call(render_state)
    } else {
        props.children
    };

    rsx! {
        div {
            ..merged,
            {body}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxItemIndicatorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn ComboboxItemIndicator(props: ComboboxItemIndicatorProps) -> Element {
    let ctx = use_combobox_context();
    let item_ctx = try_consume_context::<ComboboxItemContext>();
    let is_selected = item_ctx.map(|c| *c.selected.read()).unwrap_or(false);

    if !is_selected && !props.keep_mounted {
        return rsx! {};
    }

    let attrs = ComboboxItemIndicatorAttrs::new(is_selected)
        .with_starting_style(ctx.runtime.data_starting_style().is_some())
        .with_ending_style(ctx.runtime.data_ending_style().is_some());

    let mut base = Vec::with_capacity(8);
    push_attr_opt(&mut base, "id", props.id);
    base.push(Attribute::new("aria-hidden", attrs.aria_hidden(), None, false));
    base.push(Attribute::new("data-combobox-item-indicator", "", None, false));
    push_attr_opt(&mut base, "data-selected", attrs.data_selected());
    push_attr_opt(&mut base, "data-starting-style", attrs.data_starting_style());
    push_attr_opt(&mut base, "data-ending-style", attrs.data_ending_style());
    if !is_selected {
        base.push(Attribute::new("hidden", true, None, false));
    }

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}
