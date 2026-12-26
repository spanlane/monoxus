use dioxus::prelude::*;

use super::super::context::{DrawerVirtualKeyboardContext, try_use_drawer_context};

#[cfg(target_arch = "wasm32")]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(target_arch = "wasm32")]
use ui_sdk::drawer::{
    DRAWER_CSS_VAR_KEYBOARD_INSET, DRAWER_INPUT_TAP_MOVE_THRESHOLD_PX,
    DRAWER_KEYBOARD_RESIZE_THRESHOLD_PX, DRAWER_KEYBOARD_VISIBILITY_MARGIN_PX,
};

#[cfg(target_arch = "wasm32")]
static NEXT_VKB_CONTROLLER_ID: AtomicU64 = AtomicU64::new(1);

#[cfg(target_arch = "wasm32")]
fn teardown_wasm_vkb_controller(key: &str) {
    let Ok(quoted_key) = oxidase::serde_json::to_string(key) else {
        return;
    };
    let script = format!(
        r#"(function(){{
            const reg = window.__monoxusDrawerVkb;
            if (reg && typeof reg[{quoted_key}] === 'function') {{
                try {{ reg[{quoted_key}](); }} catch (_) {{}}
                delete reg[{quoted_key}];
            }}
        }})();"#
    );
    let _ = dioxus::document::eval(&script);
}

#[cfg(target_arch = "wasm32")]
fn install_wasm_vkb_controller(key: &str, viewport_id: &str, is_modal: bool) {
    let Ok(quoted_key) = oxidase::serde_json::to_string(key) else {
        return;
    };
    let Ok(quoted_vid) = oxidase::serde_json::to_string(viewport_id) else {
        return;
    };
    let Ok(quoted_var) = oxidase::serde_json::to_string(DRAWER_CSS_VAR_KEYBOARD_INSET) else {
        return;
    };
    let resize_threshold = DRAWER_KEYBOARD_RESIZE_THRESHOLD_PX;
    let visibility_margin = DRAWER_KEYBOARD_VISIBILITY_MARGIN_PX;
    let tap_move_threshold = DRAWER_INPUT_TAP_MOVE_THRESHOLD_PX;
    let modal_js = if is_modal { "true" } else { "false" };

    let script = format!(
        r#"(function(){{
            const KEY = {quoted_key};
            const VIEWPORT_ID = {quoted_vid};
            const CSS_VAR = {quoted_var};
            const IS_MODAL = {modal_js};
            const KEYBOARD_RESIZE_THRESHOLD = {resize_threshold};
            const KEYBOARD_VISIBILITY_MARGIN = {visibility_margin};
            const INPUT_TAP_MOVE_THRESHOLD = {tap_move_threshold};
            const INPUT_TAP_HIT_SLOP = 16;
            const KEYBOARD_REALIGN_INTERVAL = 150;
            const KEYBOARD_REALIGN_MAX_PASSES = 4;
            const KEYBOARD_SETTLE_FRAME_LIMIT = 60;
            const KEYBOARD_INPUT_TYPES = new Set([
                'email', 'number', 'password', 'search', 'tel', 'text', 'url'
            ]);

            const reg = (window.__monoxusDrawerVkb = window.__monoxusDrawerVkb || {{}});
            if (typeof reg[KEY] === 'function') {{
                try {{ reg[KEY](); }} catch (_) {{}}
                delete reg[KEY];
            }}

            let disposed = false;
            let mountRaf = 0;
            let teardownFn = null;

            const cleanup = () => {{
                if (disposed) return;
                disposed = true;
                if (mountRaf) {{
                    cancelAnimationFrame(mountRaf);
                    mountRaf = 0;
                }}
                if (teardownFn) {{
                    const fn = teardownFn;
                    teardownFn = null;
                    fn();
                }}
            }};
            reg[KEY] = cleanup;

            const attach = (rootElement) => {{
                if (disposed || !rootElement) return;
                const doc = rootElement.ownerDocument || document;
                const win = doc.defaultView || window;
                const vv = win.visualViewport || null;
                const isAndroid = /Android/i.test((win.navigator && win.navigator.userAgent) || '');

                let focusedTarget = null;
                let scrollAdjustment = null;
                let programmaticFocus = false;
                let touchStart = null;
                let touchMoved = false;
                let focusRaf = 0;
                let realignTimer = 0;
                let scrollElement = null;
                let scrollDestination = 0;
                let scrollChecks = 0;
                let scrollObserved = -1;
                let keyboardVisualHeight = -1;
                let tallestLayoutHeight = win.innerHeight;
                let layoutWidth = win.innerWidth;
                let smallViewportProbe = null;
                let restorePreemptedFocus = null;
                const baseScrollX = win.scrollX;
                const baseScrollY = win.scrollY;

                const clamp = (v, min, max) => Math.min(Math.max(v, min), max);

                const isHTMLElement = (node) =>
                    !!node && node.nodeType === 1 && typeof node.getBoundingClientRect === 'function';

                const isKeyboardInputElement = (el) => {{
                    if (!isHTMLElement(el)) return false;
                    if (el.isContentEditable) return true;
                    const tag = el.tagName;
                    if (tag === 'TEXTAREA' || (tag === 'INPUT' && KEYBOARD_INPUT_TYPES.has((el.type || 'text').toLowerCase()))) {{
                        try {{ return !el.matches(':disabled'); }} catch (_) {{ return !el.disabled; }}
                    }}
                    return false;
                }};

                const getContentEditableHost = (el) => {{
                    let host = el;
                    while (host.parentElement && host.parentElement.isContentEditable) {{
                        host = host.parentElement;
                    }}
                    return host;
                }};

                const resolveKeyboardInputTarget = (target) => {{
                    if (!isHTMLElement(target)) return null;
                    if (isKeyboardInputElement(target)) {{
                        return target.isContentEditable ? getContentEditableHost(target) : target;
                    }}
                    const label = typeof target.closest === 'function' ? target.closest('label') : null;
                    const control = label && label.control ? label.control : null;
                    return isHTMLElement(control) && isKeyboardInputElement(control) ? control : null;
                }};

                const isInteractiveEl = (el) => {{
                    if (!isHTMLElement(el)) return false;
                    try {{
                        return !!el.closest('a[href],button,input,select,textarea,summary,[role="button"],[role="link"],[tabindex]:not([tabindex="-1"])');
                    }} catch (_) {{
                        return false;
                    }}
                }};

                const findScrollableAncestor = (target, root) => {{
                    let fallback = null;
                    let node = target.parentElement;
                    while (node) {{
                        const style = win.getComputedStyle(node);
                        const oy = style ? style.overflowY : '';
                        if (oy === 'auto' || oy === 'scroll' || oy === 'overlay') {{
                            if (node.scrollHeight > node.clientHeight + 1) {{
                                return node;
                            }}
                            if (!fallback) {{
                                fallback = node;
                            }}
                        }}
                        if (node === root) break;
                        node = node.parentElement;
                    }}
                    return fallback;
                }};

                const cancelFocusFrame = () => {{
                    if (focusRaf) {{
                        cancelAnimationFrame(focusRaf);
                        focusRaf = 0;
                    }}
                }};

                const clearRealignTimer = () => {{
                    if (realignTimer) {{
                        clearTimeout(realignTimer);
                        realignTimer = 0;
                    }}
                }};

                const consumePreemptedFocus = () => {{
                    if (restorePreemptedFocus) {{
                        const fn = restorePreemptedFocus;
                        restorePreemptedFocus = null;
                        fn();
                    }}
                }};

                const overrideGeometryDuringFocus = (target, translateY) => {{
                    const prevOpacity = target.style.opacity;
                    const prevTransform = target.style.transform;
                    const prevTransition = target.style.transition;
                    target.style.transition = 'none';
                    target.style.opacity = '0';
                    target.style.transform = `translateY(${{translateY}}px)`;
                    return () => {{
                        target.style.opacity = prevOpacity;
                        target.style.transform = prevTransform;
                        target.style.transition = prevTransition;
                    }};
                }};

                const restoreScrollAdjustment = () => {{
                    if (!scrollAdjustment) return;
                    const adj = scrollAdjustment;
                    adj.element.style.overflowAnchor = adj.overflowAnchor;
                    adj.element.style.paddingBottom = adj.paddingBottom;
                    adj.element.style.scrollPaddingBottom = adj.scrollPaddingBottom;
                    scrollAdjustment = null;
                }};

                const setScrollSlack = (el, slack) => {{
                    const roundedSlack = Math.max(0, Math.ceil(slack));
                    if (roundedSlack === 0) {{
                        restoreScrollAdjustment();
                        return;
                    }}
                    if (scrollAdjustment && (!scrollAdjustment.element.isConnected || scrollAdjustment.element !== el)) {{
                        restoreScrollAdjustment();
                    }}
                    if (!scrollAdjustment) {{
                        const styles = win.getComputedStyle(el);
                        scrollAdjustment = {{
                            element: el,
                            overflowAnchor: el.style.overflowAnchor,
                            paddingBottom: el.style.paddingBottom,
                            scrollPaddingBottom: el.style.scrollPaddingBottom,
                            computedPaddingBottom: Number.parseFloat(styles.paddingBottom) || 0,
                            computedScrollPaddingBottom: Number.parseFloat(styles.scrollPaddingBottom) || 0,
                        }};
                    }}
                    el.style.overflowAnchor = 'none';
                    el.style.paddingBottom = `${{roundedSlack + Math.max(scrollAdjustment.computedPaddingBottom, KEYBOARD_VISIBILITY_MARGIN)}}px`;
                    el.style.scrollPaddingBottom = `${{scrollAdjustment.computedScrollPaddingBottom + KEYBOARD_VISIBILITY_MARGIN}}px`;
                }};

                const setInset = (inset) => {{
                    rootElement.style.setProperty(CSS_VAR, `${{Math.max(0, Math.ceil(inset))}}px`);
                }};

                const getKeyboardViewport = () => {{
                    if (!vv || vv.scale !== 1) return null;
                    const layoutHeight = win.innerHeight;
                    const visualHeight = vv.height;
                    let layoutShrunk = false;
                    if (isAndroid) {{
                        if (win.innerWidth !== layoutWidth) {{
                            layoutWidth = win.innerWidth;
                            tallestLayoutHeight = layoutHeight;
                        }}
                        tallestLayoutHeight = Math.max(tallestLayoutHeight, layoutHeight);
                        layoutShrunk = tallestLayoutHeight - layoutHeight > KEYBOARD_RESIZE_THRESHOLD;
                    }}
                    if (layoutHeight - visualHeight > KEYBOARD_RESIZE_THRESHOLD || layoutShrunk) {{
                        keyboardVisualHeight = visualHeight;
                    }} else if (Math.abs(visualHeight - keyboardVisualHeight) > KEYBOARD_RESIZE_THRESHOLD) {{
                        keyboardVisualHeight = -1;
                        return null;
                    }}
                    if (!smallViewportProbe && doc.body) {{
                        smallViewportProbe = doc.createElement('div');
                        smallViewportProbe.style.cssText = 'position:fixed;top:0;height:100svh;visibility:hidden;pointer-events:none';
                        doc.body.appendChild(smallViewportProbe);
                    }}
                    const probeHeight = smallViewportProbe ? smallViewportProbe.offsetHeight : 0;
                    const layoutFollowsKeyboard =
                        probeHeight > 0 && (probeHeight - visualHeight <= KEYBOARD_RESIZE_THRESHOLD);
                    const top = Math.max(0, vv.offsetTop || 0);
                    return {{
                        top,
                        bottom: layoutFollowsKeyboard ? layoutHeight : Math.min(layoutHeight, top + visualHeight),
                        resizing: layoutFollowsKeyboard && Math.abs(layoutHeight - visualHeight) >= 1,
                    }};
                }};

                const restoreWindowScroll = () => {{
                    if (
                        !IS_MODAL ||
                        !focusedTarget ||
                        (win.scrollX === baseScrollX && win.scrollY === baseScrollY) ||
                        getKeyboardViewport() == null
                    ) {{
                        return false;
                    }}
                    try {{
                        win.scrollTo({{ left: baseScrollX, top: baseScrollY, behavior: 'instant' }});
                    }} catch (_) {{
                        win.scrollTo(baseScrollX, baseScrollY);
                    }}
                    return true;
                }};

                const animateScroll = (el, scrollTop) => {{
                    const reduced = win.matchMedia && win.matchMedia('(prefers-reduced-motion: reduce)').matches;
                    try {{
                        el.scrollTo({{ top: scrollTop, behavior: reduced ? 'auto' : 'smooth' }});
                    }} catch (_) {{
                        el.scrollTop = scrollTop;
                    }}
                }};

                const alignFocusedTarget = () => {{
                    focusRaf = 0;
                    consumePreemptedFocus();
                    const target = focusedTarget;
                    if (!target || !rootElement.contains(target)) {{
                        setInset(0);
                        restoreScrollAdjustment();
                        return;
                    }}
                    restoreWindowScroll();
                    const kv = getKeyboardViewport();
                    if (!kv) {{
                        setInset(0);
                        restoreScrollAdjustment();
                        return;
                    }}
                    setInset(win.innerHeight - kv.bottom);

                    const scrollTarget = findScrollableAncestor(target, rootElement);
                    if (!scrollTarget) {{
                        restoreScrollAdjustment();
                        return;
                    }}

                    const sr = scrollTarget.getBoundingClientRect();
                    const clippedBottom = Math.min(sr.bottom, kv.bottom);
                    const overlap = sr.bottom - kv.bottom;
                    setScrollSlack(scrollTarget, overlap > 1 ? overlap : 0);

                    const maxScrollTop = Math.max(0, scrollTarget.scrollHeight - scrollTarget.clientHeight);
                    if (maxScrollTop <= 0) return;

                    const clippedTop = Math.max(sr.top, kv.top);
                    const visibleTop = clippedTop + KEYBOARD_VISIBILITY_MARGIN;
                    const visibleBottom = clippedBottom - KEYBOARD_VISIBILITY_MARGIN;
                    if (visibleBottom <= visibleTop) return;

                    const tr = target.getBoundingClientRect();
                    let offset = (tr.top + tr.bottom - visibleTop - visibleBottom) / 2;
                    if (isAndroid) {{
                        const margin = clamp((clippedBottom - clippedTop - tr.height) / 2, 0, KEYBOARD_VISIBILITY_MARGIN);
                        offset = 0;
                        if (tr.top < clippedTop) {{
                            offset = tr.top - clippedTop - margin;
                        }} else if (tr.bottom > clippedBottom) {{
                            offset = Math.min(tr.bottom - clippedBottom + margin, tr.top - clippedTop - margin);
                        }}
                    }}
                    const destination = Math.round(clamp(scrollTarget.scrollTop + offset, 0, maxScrollTop));
                    if (isAndroid && Math.abs(scrollTarget.scrollTop - destination) <= 1) {{
                        scrollElement = null;
                        return;
                    }}

                    const settled =
                        scrollElement === scrollTarget &&
                        !kv.resizing &&
                        Math.abs(scrollDestination - destination) <= 1;

                    if (!settled) {{
                        const checks = scrollElement === scrollTarget ? scrollChecks + 1 : 1;
                        scrollElement = scrollTarget;
                        scrollDestination = destination;
                        scrollChecks = checks;
                        scrollObserved = -1;
                        if (checks <= KEYBOARD_SETTLE_FRAME_LIMIT) {{
                            scheduleAlign();
                            return;
                        }}
                    }} else if (scrollObserved >= 0) {{
                        const cur = scrollTarget.scrollTop;
                        if (Math.abs(cur - destination) <= 1) return;
                        if (cur !== scrollObserved) {{
                            scrollObserved = cur;
                            return;
                        }}
                    }}

                    scrollElement = scrollTarget;
                    scrollDestination = destination;
                    scrollChecks = 0;
                    scrollObserved = scrollTarget.scrollTop;
                    animateScroll(scrollTarget, destination);
                }};

                const scheduleAlign = () => {{
                    cancelFocusFrame();
                    focusRaf = requestAnimationFrame(alignFocusedTarget);
                }};

                const scheduleDelayedRealign = () => {{
                    clearRealignTimer();
                    let remaining = KEYBOARD_REALIGN_MAX_PASSES;
                    const step = () => {{
                        realignTimer = 0;
                        alignFocusedTarget();
                        remaining -= 1;
                        if (remaining > 0 && !disposed) {{
                            realignTimer = setTimeout(step, KEYBOARD_REALIGN_INTERVAL);
                        }}
                    }};
                    realignTimer = setTimeout(step, KEYBOARD_REALIGN_INTERVAL);
                }};

                const releaseTarget = () => {{
                    focusedTarget = null;
                    keyboardVisualHeight = -1;
                    clearRealignTimer();
                    scheduleAlign();
                }};

                const captureTarget = (eventTarget) => {{
                    const target = resolveKeyboardInputTarget(eventTarget);
                    if (!target || !rootElement.contains(target)) return false;
                    if (focusedTarget !== target) {{
                        scrollElement = null;
                    }}
                    focusedTarget = target;
                    return true;
                }};

                const onFocus = (e) => {{
                    if (restorePreemptedFocus && focusedTarget && focusedTarget === e.target) {{
                        focusedTarget.focus({{ preventScroll: true }});
                    }}
                }};

                const onFocusIn = (e) => {{
                    programmaticFocus = false;
                    consumePreemptedFocus();
                    if (!captureTarget(e.target)) {{
                        releaseTarget();
                        return;
                    }}
                    if (getKeyboardViewport() != null) {{
                        scheduleDelayedRealign();
                    }}
                    scheduleAlign();
                }};

                const onFocusOut = (e) => {{
                    if (programmaticFocus) return;
                    if (captureTarget(e.relatedTarget)) {{
                        const kv = getKeyboardViewport();
                        if (focusedTarget && kv) {{
                            consumePreemptedFocus();
                            const r = focusedTarget.getBoundingClientRect();
                            restorePreemptedFocus = overrideGeometryDuringFocus(
                                focusedTarget,
                                (kv.top + kv.bottom - r.top - r.bottom) / 2
                            );
                        }}
                        scheduleAlign();
                        return;
                    }}
                    releaseTarget();
                }};

                const onViewportUpdate = () => {{
                    if (focusedTarget || captureTarget(doc.activeElement)) {{
                        scheduleAlign();
                    }}
                }};

                const onWindowScroll = () => {{
                    if (restoreWindowScroll()) {{
                        scheduleAlign();
                    }}
                }};

                const onPointerDown = () => {{
                    if (focusedTarget) {{
                        cancelFocusFrame();
                    }}
                    clearRealignTimer();
                    scrollElement = null;
                }};

                const resetTouch = () => {{
                    touchMoved = false;
                    touchStart = null;
                }};

                const onTouchStart = (e) => {{
                    const t = e.touches && e.touches[0];
                    if (!t) return;
                    touchMoved = false;
                    touchStart = {{ x: t.clientX, y: t.clientY }};
                }};

                const onTouchMove = (e) => {{
                    const t = e.touches && e.touches[0];
                    if (!t || !touchStart || touchMoved) return;
                    if (
                        Math.abs(t.clientX - touchStart.x) > INPUT_TAP_MOVE_THRESHOLD ||
                        Math.abs(t.clientY - touchStart.y) > INPUT_TAP_MOVE_THRESHOLD
                    ) {{
                        touchMoved = true;
                    }}
                }};

                const resolveTouchTargetFromPoint = (x, y) => {{
                    const exact = doc.elementFromPoint ? doc.elementFromPoint(x, y) : null;
                    const exactInput = resolveKeyboardInputTarget(exact);
                    if (exactInput) return {{ focusTarget: exactInput, clickTarget: exact }};
                    if (isInteractiveEl(exact) || (isHTMLElement(exact) && exact.closest && exact.closest('label'))) {{
                        return 'BLOCKED';
                    }}
                    const offsets = [[0, INPUT_TAP_HIT_SLOP], [0, -INPUT_TAP_HIT_SLOP], [INPUT_TAP_HIT_SLOP, 0], [-INPUT_TAP_HIT_SLOP, 0]];
                    for (const [ox, oy] of offsets) {{
                        const cand = doc.elementFromPoint ? doc.elementFromPoint(x + ox, y + oy) : null;
                        const input = resolveKeyboardInputTarget(cand);
                        if (input) return {{ focusTarget: input, clickTarget: input }};
                    }}
                    return null;
                }};

                const onTouchEnd = (e) => {{
                    try {{
                        if (!touchStart || touchMoved) return;
                        const t = (e.changedTouches && e.changedTouches[0]) || (e.touches && e.touches[0]);
                        if (!t) return;
                        const pointTarget = resolveTouchTargetFromPoint(t.clientX, t.clientY);
                        if (pointTarget === 'BLOCKED') return;
                        const resolved = pointTarget || (() => {{
                            const input = resolveKeyboardInputTarget(e.target);
                            return input ? {{ focusTarget: input, clickTarget: e.target }} : null;
                        }})();
                        if (!resolved || !rootElement.contains(resolved.focusTarget) || !rootElement.contains(resolved.clickTarget)) {{
                            return;
                        }}
                        if (vv && vv.scale !== 1) return;
                        const focusTarget = resolved.focusTarget;
                        if (doc.activeElement === focusTarget && (isAndroid || !vv || getKeyboardViewport() != null)) {{
                            return;
                        }}
                        e.preventDefault();
                        programmaticFocus = true;
                        const wasFocused = doc.activeElement === focusTarget;
                        const restoreGeo = overrideGeometryDuringFocus(focusTarget, -2000);
                        try {{
                            if (wasFocused) focusTarget.blur();
                            focusTarget.focus({{ preventScroll: true }});
                        }} finally {{
                            restoreGeo();
                            programmaticFocus = false;
                        }}
                        const ClickEvt = win.PointerEvent || win.MouseEvent;
                        resolved.clickTarget.dispatchEvent(new ClickEvt('click', {{
                            bubbles: true,
                            cancelable: true,
                            clientX: t.clientX,
                            clientY: t.clientY,
                            detail: 1,
                            view: win,
                        }}));
                        if (doc.activeElement === focusTarget) {{
                            focusTarget.focus({{ preventScroll: true }});
                        }}
                    }} finally {{
                        resetTouch();
                    }}
                }};

                const listeners = [];
                const listen = (target, type, fn, opts) => {{
                    if (!target) return;
                    target.addEventListener(type, fn, opts);
                    listeners.push(() => target.removeEventListener(type, fn, opts));
                }};

                if (vv) {{
                    listen(vv, 'resize', onViewportUpdate);
                    listen(vv, 'scroll', onViewportUpdate);
                    listen(win, 'resize', onViewportUpdate);
                }}
                listen(doc, 'focus', onFocus, true);
                listen(doc, 'focusin', onFocusIn, true);
                listen(doc, 'focusout', onFocusOut, true);
                listen(win, 'scroll', onWindowScroll);
                listen(doc, 'pointerdown', onPointerDown, true);
                listen(rootElement, 'touchstart', onTouchStart, {{ passive: true }});
                listen(rootElement, 'touchmove', onTouchMove, {{ passive: true }});
                listen(rootElement, 'touchend', onTouchEnd);
                listen(rootElement, 'touchcancel', resetTouch, {{ passive: true }});

                if (captureTarget(doc.activeElement)) {{
                    scheduleAlign();
                }}

                teardownFn = () => {{
                    for (const off of listeners) {{
                        try {{ off(); }} catch (_) {{}}
                    }}
                    consumePreemptedFocus();
                    focusedTarget = null;
                    restoreScrollAdjustment();
                    cancelFocusFrame();
                    clearRealignTimer();
                    if (smallViewportProbe) {{
                        smallViewportProbe.remove();
                        smallViewportProbe = null;
                    }}
                    rootElement.style.removeProperty(CSS_VAR);
                }};
            }};

            const el = document.getElementById(VIEWPORT_ID);
            if (el) {{
                attach(el);
            }} else {{
                mountRaf = requestAnimationFrame(() => {{
                    mountRaf = 0;
                    const retryEl = document.getElementById(VIEWPORT_ID);
                    if (retryEl) attach(retryEl);
                }});
            }}
        }})();"#
    );

    let _ = dioxus::document::eval(&script);
}

#[derive(Clone, PartialEq, Props)]
pub struct DrawerVirtualKeyboardProviderProps {
    pub children: Element,
}

/// Provides virtual-keyboard-aware focus, `--drawer-keyboard-inset`, and scroll alignment
/// for drawers containing form fields.
///
/// Wrap [`crate::drawer::DrawerPortal`] (or [`crate::drawer::DrawerViewport`]) inside
/// [`crate::drawer::DrawerRoot`] to activate. On `wasm32`, attaches visual-viewport,
/// focus, and touch-to-focus listeners against the enclosing drawer's viewport element;
/// on SSR and native hosts, provides [`DrawerVirtualKeyboardContext`] and renders
/// children cleanly as a no-op.
#[component]
pub fn DrawerVirtualKeyboardProvider(props: DrawerVirtualKeyboardProviderProps) -> Element {
    use_context_provider(|| DrawerVirtualKeyboardContext { enabled: true });

    let ctx = try_use_drawer_context();

    #[cfg(target_arch = "wasm32")]
    {
        let controller_key = use_hook(|| {
            format!(
                "vkb-{}",
                NEXT_VKB_CONTROLLER_ID.fetch_add(1, Ordering::Relaxed)
            )
        });

        let (open, nested_open, is_modal, viewport_id) = match ctx {
            Some(c) => (
                c.is_open(),
                *c.has_nested_drawer.read(),
                c.is_modal(),
                c.runtime.read().viewport_element_id_reactive(),
            ),
            None => (false, false, false, String::new()),
        };

        let key_for_effect = controller_key.clone();
        use_effect(use_reactive(
            (&open, &nested_open, &is_modal, &viewport_id),
            move |(open_now, nested_now, modal_now, vid)| {
                teardown_wasm_vkb_controller(&key_for_effect);
                if open_now && !nested_now && !vid.is_empty() {
                    install_wasm_vkb_controller(&key_for_effect, &vid, modal_now);
                }
            },
        ));

        use_drop(move || {
            teardown_wasm_vkb_controller(&controller_key);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = ctx;
    }

    rsx! {
        {props.children}
    }
}
