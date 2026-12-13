// [KEEP-MONOXUS-BRAND] Opt-in Sonner/Radix compatibility attribute and CSS-variable projections.

use dioxus::prelude::Attribute;

use monoxus_dom_foundation::foundation::compose::push_attr_opt;
use ui_sdk::toast::layout::ToastComputedStyle;

use super::types::{SwipeDirection, ToastConfig, ToastPhase, ToastPosition, ToastType};

pub use ui_sdk::toast::attrs::{
    ToastActionAttrs, ToastContentAttrs, ToastRootAttrs, ToastRootAttrsInput, ToastViewportAttrs,
};

/// Opt-in Sonner compatibility attributes for a `<ol data-sonner-toaster="true">` viewport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SonnerViewportAttrs {
    pub role: &'static str,
    pub tabindex: &'static str,
    pub aria_label: String,
    pub dir: String,
    pub data_sonner_toaster: &'static str,
    pub data_expanded: &'static str,
    pub data_position: &'static str,
    pub data_x_position: &'static str,
    pub data_y_position: &'static str,
    pub style: String,
}

impl SonnerViewportAttrs {
    pub fn new(config: &ToastConfig, expanded: bool, dir: impl Into<String>) -> Self {
        Self::with_position_and_front_height(config, expanded, dir, config.position, None)
    }

    pub fn with_position(
        config: &ToastConfig,
        expanded: bool,
        dir: impl Into<String>,
        position: ToastPosition,
    ) -> Self {
        Self::with_position_and_front_height(config, expanded, dir, position, None)
    }

    pub fn with_position_and_front_height(
        config: &ToastConfig,
        expanded: bool,
        dir: impl Into<String>,
        position: ToastPosition,
        front_toast_height: Option<f64>,
    ) -> Self {
        let mut styles = Vec::new();
        match front_toast_height {
            Some(h) if h.is_finite() && h > 0.0 => {
                styles.push(format!("--front-toast-height: {h}px;"));
            }
            _ => {
                styles.push("--front-toast-height: auto;".to_string());
            }
        }
        if config.gap.is_finite() && config.gap >= 0.0 {
            styles.push(format!("--gap: {}px;", config.gap));
        }
        if config.width.is_finite() && config.width > 0.0 {
            styles.push(format!("--width: {}px;", config.width));
        }
        if let Some(ref v) = config.offset.top {
            styles.push(format!("--offset-top: {v};"));
        }
        if let Some(ref v) = config.offset.right {
            styles.push(format!("--offset-right: {v};"));
        }
        if let Some(ref v) = config.offset.bottom {
            styles.push(format!("--offset-bottom: {v};"));
        }
        if let Some(ref v) = config.offset.left {
            styles.push(format!("--offset-left: {v};"));
        }
        if let Some(ref v) = config.mobile_offset.top {
            styles.push(format!("--mobile-offset-top: {v};"));
        }
        if let Some(ref v) = config.mobile_offset.right {
            styles.push(format!("--mobile-offset-right: {v};"));
        }
        if let Some(ref v) = config.mobile_offset.bottom {
            styles.push(format!("--mobile-offset-bottom: {v};"));
        }
        if let Some(ref v) = config.mobile_offset.left {
            styles.push(format!("--mobile-offset-left: {v};"));
        }

        Self {
            role: "region",
            tabindex: "-1",
            aria_label: config
                .container_aria_label
                .replace("{hotkey}", &config.hotkey),
            dir: dir.into(),
            data_sonner_toaster: "true",
            data_expanded: if expanded { "true" } else { "false" },
            data_position: position.as_str(),
            data_x_position: position.x_str(),
            data_y_position: position.y_str(),
            style: styles.join(" "),
        }
    }

    pub fn to_attributes(&self) -> Vec<Attribute> {
        let mut out = Vec::with_capacity(10);
        out.push(Attribute::new("role", self.role, None, false));
        out.push(Attribute::new(
            "aria-label",
            self.aria_label.clone(),
            None,
            false,
        ));
        out.push(Attribute::new("tabindex", self.tabindex, None, false));
        out.push(Attribute::new("dir", self.dir.clone(), None, false));
        out.push(Attribute::new(
            "data-sonner-toaster",
            self.data_sonner_toaster,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-expanded",
            self.data_expanded,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-position",
            self.data_position,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-x-position",
            self.data_x_position,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-y-position",
            self.data_y_position,
            None,
            false,
        ));
        if !self.style.is_empty() {
            out.push(Attribute::new("style", self.style.clone(), None, false));
        }
        out
    }
}

/// Builds opt-in Sonner viewport attributes.
pub fn sonner_viewport_attrs(
    config: &ToastConfig,
    expanded: bool,
    dir: impl Into<String>,
    position: ToastPosition,
    front_toast_height: Option<f64>,
) -> SonnerViewportAttrs {
    SonnerViewportAttrs::with_position_and_front_height(
        config,
        expanded,
        dir,
        position,
        front_toast_height,
    )
}

/// Input parameters for constructing [`SonnerRootAttrs`].
#[derive(Clone, Debug, PartialEq)]
pub struct SonnerRootAttrsInput {
    pub toast_id: u64,
    pub toast_type: ToastType,
    pub phase: ToastPhase,
    pub index: usize,
    pub visible_limit: usize,
    pub expanded: bool,
    pub mounted: bool,
    pub dismissible: bool,
    pub position: ToastPosition,
    pub swipe_out: bool,
    pub swiping: bool,
    pub swipe_direction: Option<SwipeDirection>,
    pub swipe_amount_x: f64,
    pub swipe_amount_y: f64,
    pub computed_style: Option<ToastComputedStyle>,
    pub test_id: Option<String>,
}

impl Default for SonnerRootAttrsInput {
    fn default() -> Self {
        Self {
            toast_id: 0,
            toast_type: ToastType::Default,
            phase: ToastPhase::Active,
            index: 0,
            visible_limit: 3,
            expanded: false,
            mounted: false,
            dismissible: true,
            position: ToastPosition::BottomRight,
            swipe_out: false,
            swiping: false,
            swipe_direction: None,
            swipe_amount_x: 0.0,
            swipe_amount_y: 0.0,
            computed_style: None,
            test_id: None,
        }
    }
}

/// Opt-in Sonner compatibility attributes for an individual `<li data-sonner-toast="">` card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SonnerRootAttrs {
    pub role: &'static str,
    pub aria_live: &'static str,
    pub aria_atomic: &'static str,
    pub data_sonner_toast: &'static str,
    pub data_mounted: &'static str,
    pub data_id: String,
    pub data_state: &'static str,
    pub data_type: &'static str,
    pub data_visible: &'static str,
    pub data_front: &'static str,
    pub data_expanded: &'static str,
    pub data_dismissible: &'static str,
    pub data_position: &'static str,
    pub data_x_position: &'static str,
    pub data_y_position: &'static str,
    pub data_swipe_out: &'static str,
    pub data_swipe_direction: Option<&'static str>,
    pub data_swiping: Option<&'static str>,
    pub data_swiped: Option<&'static str>,
    pub data_index: String,
    pub data_testid: Option<String>,
    pub style: String,
}

impl SonnerRootAttrs {
    pub fn from_input(input: &SonnerRootAttrsInput) -> Self {
        let (role, aria_live) = match input.toast_type {
            ToastType::Warning | ToastType::Error => ("alert", "assertive"),
            ToastType::Default | ToastType::Success | ToastType::Info | ToastType::Loading => {
                ("status", "polite")
            }
        };

        let mut base_style = String::from("pointer-events: auto; ");
        if let Some(ref cs) = input.computed_style {
            base_style.push_str(&cs.to_style_string());
            base_style.push(' ');
        }
        let drag_offset = if input.swipe_amount_x.abs() > input.swipe_amount_y.abs() {
            input.swipe_amount_x
        } else {
            input.swipe_amount_y
        };
        base_style.push_str(&format!(
            "--swipe-amount-x: {}px; --swipe-amount-y: {}px; --drag-offset: {drag_offset}px;",
            input.swipe_amount_x, input.swipe_amount_y
        ));

        Self {
            role,
            aria_live,
            aria_atomic: "true",
            data_sonner_toast: "",
            data_mounted: if input.mounted { "true" } else { "false" },
            data_id: input.toast_id.to_string(),
            data_state: input.phase.as_state_str(),
            data_type: input.toast_type.as_str(),
            data_visible: if input.index < input.visible_limit {
                "true"
            } else {
                "false"
            },
            data_front: if input.index == 0 { "true" } else { "false" },
            data_expanded: if input.expanded { "true" } else { "false" },
            data_dismissible: if input.dismissible { "true" } else { "false" },
            data_position: input.position.as_str(),
            data_x_position: input.position.x_str(),
            data_y_position: input.position.y_str(),
            data_swipe_out: if input.swipe_out { "true" } else { "false" },
            data_swipe_direction: input.swipe_direction.map(|d| d.as_base_str()),
            data_swiping: input.swiping.then_some("true"),
            data_swiped: input.swiping.then_some("true"),
            data_index: input.index.to_string(),
            data_testid: input.test_id.clone().filter(|s| !s.is_empty()),
            style: base_style,
        }
    }

    pub fn to_attributes(&self) -> Vec<Attribute> {
        let mut out = Vec::with_capacity(23);
        out.push(Attribute::new("role", self.role, None, false));
        out.push(Attribute::new("aria-live", self.aria_live, None, false));
        out.push(Attribute::new("aria-atomic", self.aria_atomic, None, false));
        out.push(Attribute::new(
            "data-sonner-toast",
            self.data_sonner_toast,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-mounted",
            self.data_mounted,
            None,
            false,
        ));
        out.push(Attribute::new("data-id", self.data_id.clone(), None, false));
        out.push(Attribute::new("data-state", self.data_state, None, false));
        out.push(Attribute::new("data-type", self.data_type, None, false));
        out.push(Attribute::new(
            "data-visible",
            self.data_visible,
            None,
            false,
        ));
        out.push(Attribute::new("data-front", self.data_front, None, false));
        out.push(Attribute::new(
            "data-expanded",
            self.data_expanded,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-dismissible",
            self.data_dismissible,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-position",
            self.data_position,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-x-position",
            self.data_x_position,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-y-position",
            self.data_y_position,
            None,
            false,
        ));
        out.push(Attribute::new(
            "data-swipe-out",
            self.data_swipe_out,
            None,
            false,
        ));
        push_attr_opt(&mut out, "data-swipe-direction", self.data_swipe_direction);
        push_attr_opt(&mut out, "data-swiping", self.data_swiping);
        push_attr_opt(&mut out, "data-swiped", self.data_swiped);
        out.push(Attribute::new(
            "data-index",
            self.data_index.clone(),
            None,
            false,
        ));
        push_attr_opt(&mut out, "data-testid", self.data_testid.clone());
        out.push(Attribute::new("style", self.style.clone(), None, false));
        out
    }
}

/// Builds opt-in Sonner root card attributes.
pub fn sonner_root_attrs(input: &SonnerRootAttrsInput) -> SonnerRootAttrs {
    SonnerRootAttrs::from_input(input)
}

/// Opt-in Sonner/Radix close button attributes preserving `data-radix-toast-announce-exclude`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SonnerCloseAttrs {
    pub r#type: &'static str,
    pub aria_label: String,
    pub data_close_button: &'static str,
    pub data_radix_toast_announce_exclude: &'static str,
}

/// Alias preserved for legacy Radix close-button compat imports.
pub type ToastCloseAttrs = SonnerCloseAttrs;

impl SonnerCloseAttrs {
    pub fn new(config: &ToastConfig) -> Self {
        Self {
            r#type: "button",
            aria_label: config.close_button_aria_label.clone(),
            data_close_button: "",
            data_radix_toast_announce_exclude: "true",
        }
    }

    #[inline]
    pub fn announce_exclude(&self) -> bool {
        self.data_radix_toast_announce_exclude == "true"
    }

    pub fn to_attributes(&self) -> Vec<Attribute> {
        vec![
            Attribute::new("type", self.r#type, None, false),
            Attribute::new("aria-label", self.aria_label.clone(), None, false),
            Attribute::new("data-close-button", self.data_close_button, None, false),
            Attribute::new(
                "data-radix-toast-announce-exclude",
                self.data_radix_toast_announce_exclude,
                None,
                false,
            ),
        ]
    }
}

/// Builds opt-in Sonner/Radix close button attributes.
pub fn sonner_close_attrs(config: &ToastConfig) -> SonnerCloseAttrs {
    SonnerCloseAttrs::new(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compat::toast::types::sonner_default_toast_config;

    #[test]
    fn sonner_compat_attrs_emit_sonner_and_radix_fields() {
        let config = sonner_default_toast_config();
        let vp = sonner_viewport_attrs(&config, true, "ltr", ToastPosition::BottomRight, Some(64.0));
        assert_eq!(vp.data_sonner_toaster, "true");
        assert_eq!(vp.data_expanded, "true");
        assert!(vp.style.contains("--front-toast-height: 64px;"));
        assert!(vp.style.contains("--gap: 14px;"));
        assert!(vp.style.contains("--width: 356px;"));

        let root = sonner_root_attrs(&SonnerRootAttrsInput {
            toast_id: 7,
            toast_type: ToastType::Error,
            phase: ToastPhase::Active,
            index: 0,
            visible_limit: 3,
            expanded: false,
            mounted: true,
            dismissible: true,
            position: ToastPosition::BottomRight,
            ..Default::default()
        });
        assert_eq!(root.data_sonner_toast, "");
        assert_eq!(root.role, "alert");
        assert_eq!(root.aria_live, "assertive");
        assert_eq!(root.data_mounted, "true");
        assert!(root.style.contains("--swipe-amount-x: 0px;"));

        let close = sonner_close_attrs(&config);
        assert_eq!(close.r#type, "button");
        assert_eq!(close.aria_label, config.close_button_aria_label);
        assert_eq!(close.data_radix_toast_announce_exclude, "true");
        assert!(close.announce_exclude());
    }
}
