#!/usr/bin/env node

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { pathToFileURL } from "node:url";

const VALID_MODES = new Set([
  "raf",
  "overlap",
  "occlusion",
  "screenshots",
  "behavioral",
  "gui-diff",
]);

const VALID_THEMES = new Set(["light", "dark"]);

export const DEFAULT_MODES = [
  "raf",
  "overlap",
  "occlusion",
  "screenshots",
  "behavioral",
];
const DEFAULT_THEMES = ["light", "dark"];
const DEFAULT_BASE_URL = "http://127.0.0.1:8080";
const DEFAULT_GUI_DIFF_SELECTOR =
  "[data-slot='preview'], [class*='Demo'], .rounded-card";
export const DEFAULT_GUI_DIFF_CAPTURE = "[role='dialog'], [role='alertdialog']";
const DEFAULT_FILMSTRIP = "0,150,350,650";
const DIALOG_OVERLAY_SELECTOR = "[role='dialog'], [role='alertdialog']";
const GENERIC_OVERLAY_SELECTOR =
  "[role='dialog'], [role='alertdialog'], [role='menu'], [role='listbox'], [data-monoxus-preview-card-popup], [role='tooltip']";
const HOVER_TRIGGER_SELECTOR =
  "[data-monoxus-preview-card-trigger], [data-monoxus-tooltip-trigger], a[href], button";
const PREVIEW_CARD_GUI_DIFF_CAPTURE = "[data-open][data-side][tabindex='-1']";
const TOOLTIP_GUI_DIFF_CAPTURE =
  "[role='tooltip'], [data-open][data-side]:not([aria-hidden])";
const MENU_GUI_DIFF_CAPTURE = "[role='menu'], [data-monoxus-menu-popup]";
const MENU_TRIGGER_SELECTOR = "[data-monoxus-menu-trigger]";
const MENUBAR_GUI_DIFF_CAPTURE = "[role='menu']";
const MENUBAR_TRIGGER_SELECTOR = "[role='menubar'] [role='menuitem']:not([disabled])";
const CONTEXT_MENU_GUI_DIFF_CAPTURE = "[role='menu']";
const CONTEXT_MENU_TRIGGER_SELECTOR = "[data-monoxus-context-menu-trigger]";
const SELECT_GUI_DIFF_CAPTURE = "[role='listbox']";
const SELECT_TRIGGER_SELECTOR = "button[role='combobox']:not([disabled])";
const COMBOBOX_OVERLAY_SELECTOR = "[data-combobox-popup], [data-combobox-content], [role='listbox']";
const COMBOBOX_GUI_DIFF_CAPTURE = "[role='listbox']";
const COMBOBOX_TRIGGER_SELECTOR = "[data-combobox-trigger], [data-combobox-input], input[role='combobox']";
const NAVIGATION_MENU_TRIGGER_SELECTOR = "[data-monoxus-navigation-menu-trigger]:not([disabled]), [data-navigation-menu-trigger]:not([disabled])";
const NAVIGATION_MENU_OVERLAY_SELECTOR = "nav[data-open][data-side][tabindex='-1'], [data-monoxus-navigation-menu-viewport][data-state='open']";
const NAVIGATION_MENU_GUI_DIFF_CAPTURE = "nav[data-open][data-side][tabindex='-1']";
const DATE_PICKER_TRIGGER_SELECTOR = "button[data-segment='trigger']:not([disabled])";
const DATE_PICKER_OVERLAY_SELECTOR = "[data-date-picker-content], [role='dialog']";
const DATE_RANGE_PICKER_OVERLAY_SELECTOR = "[data-date-range-picker-content], [role='dialog']";
const DATE_PICKER_GUI_DIFF_CAPTURE = "[data-date-picker-content], [data-popover-content]";
const DATE_RANGE_PICKER_GUI_DIFF_CAPTURE = "[data-date-range-picker-content], [data-popover-content]";
const MENU_DIALOG_TRIGGER_PATTERN = /delete|open|dialog|account|discard/i;

export function isHoverOverlayComponent(component) {
  return component === "preview-card" || component === "tooltip";
}

export function isMenuComponent(component) {
  return component === "menu";
}

export function isMenubarComponent(component) {
  return component === "menubar";
}

export function isNavigationMenuComponent(component) {
  return component === "navigation-menu";
}

export function isContextMenuComponent(component) {
  return component === "context-menu";
}

export function isSelectComponent(component) {
  return component === "select";
}

export function isComboboxComponent(component) {
  return component === "combobox";
}

export function isDisclosureComponent(component) {
  return component === "collapsible" || component === "accordion";
}

export function isScrollAreaComponent(component) {
  return component === "scroll-area";
}

export function isTabsComponent(component) {
  return component === "tabs";
}

export function isToolbarComponent(component) {
  return component === "toolbar";
}

export function isToastComponent(component) {
  return component === "toast";
}

export function isCheckboxComponent(component) {
  return component === "checkbox";
}

export function isRadioGroupComponent(component) {
  return component === "radio-group";
}

export function isSwitchComponent(component) {
  return component === "switch";
}

export function isToggleComponent(component) {
  return component === "toggle";
}

export function isToggleGroupComponent(component) {
  return component === "toggle-group";
}

export function isFieldComponent(component) {
  return component === "field";
}

export function isLabelComponent(component) {
  return component === "label";
}

export function isSliderComponent(component) {
  return component === "slider";
}

export function isOtpFieldComponent(component) {
  return component === "otp-field";
}

export function isMeterComponent(component) {
  return component === "meter";
}

export function isProgressComponent(component) {
  return component === "progress";
}

export function isAvatarComponent(component) {
  return component === "avatar";
}

export function isSeparatorComponent(component) {
  return component === "separator";
}

export function isCommandComponent(component) {
  return component === "command";
}

export function isCarouselComponent(component) {
  return component === "carousel";
}

export function isPaginationComponent(component) {
  return component === "pagination";
}

export function isRatingGroupComponent(component) {
  return component === "rating-group";
}

export function isResizableComponent(component) {
  return component === "resizable";
}

export function isAccessibleIconComponent(component) {
  return component === "accessible-icon";
}

export function isAspectRatioComponent(component) {
  return component === "aspect-ratio";
}

export function isVisuallyHiddenComponent(component) {
  return component === "visually-hidden";
}

export function isCalendarComponent(component) {
  return component === "calendar";
}

export function isRangeCalendarComponent(component) {
  return component === "range-calendar";
}

export function isDateFieldComponent(component) {
  return component === "date-field";
}

export function isTimeFieldComponent(component) {
  return component === "time-field";
}

export function isDateRangeFieldComponent(component) {
  return component === "date-range-field";
}

export function isTimeRangeFieldComponent(component) {
  return component === "time-range-field";
}

export function isDatePickerComponent(component) {
  return component === "date-picker";
}

export function isDateRangePickerComponent(component) {
  return component === "date-range-picker";
}

function isInlineDateTimeComponent(component) {
  return (
    isCalendarComponent(component) ||
    isRangeCalendarComponent(component) ||
    isDateFieldComponent(component) ||
    isTimeFieldComponent(component) ||
    isDateRangeFieldComponent(component) ||
    isTimeRangeFieldComponent(component)
  );
}

function isWave12DateTimeComponent(component) {
  return (
    isInlineDateTimeComponent(component) ||
    isDatePickerComponent(component) ||
    isDateRangePickerComponent(component)
  );
}

export function isHiddenUntilFoundSlug(slug) {
  return String(slug || "").endsWith("-hidden-until-found");
}

export function isMultiTriggerStory(slug) {
  const s = String(slug || "");
  if (s === "menu-controlled-multiple-triggers") return false;
  return (
    s === "navigation-menu" ||
    s === "navigation-menu-nested-inline" ||
    s.endsWith("-animating") ||
    s.endsWith("-controlled-multiple-triggers") ||
    s.endsWith("-multiple-triggers")
  );
}

export function isAnimatingStory(slug) {
  return String(slug || "").endsWith("-animating");
}

export function isFocusReturnComponent(component) {
  return (
    component === "dialog" ||
    component === "alert-dialog" ||
    component === "popover" ||
    component === "drawer" ||
    component === "menu" ||
    component === "menubar" ||
    component === "navigation-menu" ||
    component === "select" ||
    component === "combobox" ||
    component === "context-menu" ||
    component === "preview-card" ||
    component === "toolbar" ||
    component === "command" ||
    component === "date-picker" ||
    component === "date-range-picker"
  );
}

export function resolveFocusReturnKind(component, slug = "") {
  if (!isFocusReturnComponent(component)) return null;
  const s = String(slug || "");
  if (s.endsWith("-controlled-multiple-triggers")) return "programmatic";
  if (s.endsWith("-open-from-menu")) return "open-from-menu";
  return null;
}

const FOCUS_RETURN_MENU_CORE_SLUGS = new Set([
  "menu",
  "menu-nested",
  "menu-detached-triggers",
  "menu-arrow",
  "menu-animating",
]);
const FOCUS_RETURN_POPOVER_CORE_SLUGS = new Set([
  "popover",
  "popover-detached-triggers",
  "popover-animating",
]);
const FOCUS_RETURN_DIALOG_CORE_SLUGS = new Set([
  "dialog",
  "dialog-detached-triggers",
]);
const FOCUS_RETURN_DRAWER_CORE_SLUGS = new Set([
  "drawer",
  "drawer-detached",
]);
const FOCUS_RETURN_HOVER_LEAVE_SLUGS = new Set([
  "menu-open-on-hover",
  "popover-open-on-hover",
  "preview-card",
]);
const HOVER_GAP_BRIDGE_SLUGS = new Set([
  "menu-open-on-hover",
  "popover-open-on-hover",
  "preview-card",
  "navigation-menu",
]);
const HOVER_CLICK_STICK_SLUGS = new Set([
  "menu-open-on-hover",
  "popover-open-on-hover",
]);
const PREVIEW_CARD_TRIGGER_CLICK_SLUGS = new Set([
  "preview-card",
]);
const NESTED_SUBMENU_HOVER_SLUGS = new Set([
  "navigation-menu-nested",
]);
export const ENABLED_CONTROL_SELECTOR =
  'button, a, input, select, textarea, [role="button"], [role="menuitem"], [role="tab"], [role="option"], [role="checkbox"], [role="radio"], [role="switch"], [role="slider"], [role="separator"][tabindex], [data-rating-group-item], [role="spinbutton"]';

export function isHoverGapBridgeStory(slug) {
  return HOVER_GAP_BRIDGE_SLUGS.has(String(slug || ""));
}

export function isHoverClickStickStory(slug) {
  return HOVER_CLICK_STICK_SLUGS.has(String(slug || ""));
}

export function isPreviewCardTriggerClickStory(slug) {
  return PREVIEW_CARD_TRIGGER_CLICK_SLUGS.has(String(slug || ""));
}

export function isNestedSubmenuHoverStory(slug) {
  return NESTED_SUBMENU_HOVER_SLUGS.has(String(slug || ""));
}

export function computeOffArrowGapPoint(triggerRect, popupRect) {
  if (!triggerRect || !popupRect) return null;
  const tL = Number(triggerRect.left);
  const tR = Number(triggerRect.right);
  const tT = Number(triggerRect.top);
  const tB = Number(triggerRect.bottom);
  const pL = Number(popupRect.left);
  const pR = Number(popupRect.right);
  const pT = Number(popupRect.top);
  const pB = Number(popupRect.bottom);
  if (
    ![tL, tR, tT, tB, pL, pR, pT, pB].every((v) => Number.isFinite(v))
  ) {
    return null;
  }

  if (pT >= tB) {
    const gapPx = pT - tB;
    const minX = Math.max(tL, pL);
    const maxX = Math.min(tR, pR);
    const x =
      maxX > minX
        ? minX + Math.min(2, Math.max(0.5, (maxX - minX) / 4))
        : tL + 2;
    const y = tB + Math.min(4, Math.max(1, gapPx / 2));
    return {
      x: Number(x.toFixed(2)),
      y: Number(y.toFixed(2)),
      gapPx: Number(gapPx.toFixed(2)),
      side: "bottom",
    };
  }
  if (pB <= tT) {
    const gapPx = tT - pB;
    const minX = Math.max(tL, pL);
    const maxX = Math.min(tR, pR);
    const x =
      maxX > minX
        ? minX + Math.min(2, Math.max(0.5, (maxX - minX) / 4))
        : tL + 2;
    const y = tT - Math.min(4, Math.max(1, gapPx / 2));
    return {
      x: Number(x.toFixed(2)),
      y: Number(y.toFixed(2)),
      gapPx: Number(gapPx.toFixed(2)),
      side: "top",
    };
  }
  if (pL >= tR) {
    const gapPx = pL - tR;
    const minY = Math.max(tT, pT);
    const maxY = Math.min(tB, pB);
    const x = tR + Math.min(4, Math.max(1, gapPx / 2));
    const y =
      maxY > minY
        ? minY + Math.min(2, Math.max(0.5, (maxY - minY) / 4))
        : tT + 2;
    return {
      x: Number(x.toFixed(2)),
      y: Number(y.toFixed(2)),
      gapPx: Number(gapPx.toFixed(2)),
      side: "right",
    };
  }
  if (pR <= tL) {
    const gapPx = tL - pR;
    const minY = Math.max(tT, pT);
    const maxY = Math.min(tB, pB);
    const x = tL - Math.min(4, Math.max(1, gapPx / 2));
    const y =
      maxY > minY
        ? minY + Math.min(2, Math.max(0.5, (maxY - minY) / 4))
        : tT + 2;
    return {
      x: Number(x.toFixed(2)),
      y: Number(y.toFixed(2)),
      gapPx: Number(gapPx.toFixed(2)),
      side: "left",
    };
  }
  return {
    x: Number((tL + 2).toFixed(2)),
    y: Number((tB + 4).toFixed(2)),
    gapPx: 0,
    side: "bottom",
  };
}

export function resolveFocusReturnScenarios(component, slug = "") {
  if (!isFocusReturnComponent(component)) return [];
  const s = String(slug || "");
  if (s === "menu-controlled-multiple-triggers") {
    return ["programmatic", "modal-inactive-trigger-dismiss"];
  }
  if (s === "popover-controlled-multiple-triggers") {
    return ["programmatic", "trigger-switch-close"];
  }
  if (s.endsWith("-controlled-multiple-triggers")) return ["programmatic"];
  if (s.endsWith("-open-from-menu")) return ["open-from-menu"];
  if (FOCUS_RETURN_HOVER_LEAVE_SLUGS.has(s)) return ["hover-leave"];
  if (component === "menu" && FOCUS_RETURN_MENU_CORE_SLUGS.has(s)) {
    const scenarios = ["item-click", "trigger-reclick", "outside-click", "escape"];
    if (s === "menu-animating") scenarios.push("trigger-switch-close");
    return scenarios;
  }
  if (component === "menubar" && s === "menubar") {
    return ["item-click", "trigger-reclick", "outside-click", "escape"];
  }
  if (component === "navigation-menu" && s === "navigation-menu") {
    return ["escape", "trigger-reclick", "hover-leave", "outside-click"];
  }
  if (component === "popover" && FOCUS_RETURN_POPOVER_CORE_SLUGS.has(s)) {
    const scenarios = ["trigger-reclick", "outside-click", "escape"];
    if (s === "popover-animating") scenarios.push("trigger-switch-close");
    return scenarios;
  }
  if (component === "select" && (s === "select" || s === "select-grouped")) {
    return ["item-click", "outside-click", "escape"];
  }
  if (component === "select" && s === "select-multiple") {
    return ["outside-click", "escape"];
  }
  if (component === "dialog" && FOCUS_RETURN_DIALOG_CORE_SLUGS.has(s)) {
    return ["close-btn-click", "outside-click", "escape"];
  }
  if (component === "alert-dialog" && s === "alert-dialog") {
    return ["close-btn-click", "escape"];
  }
  if (component === "drawer" && FOCUS_RETURN_DRAWER_CORE_SLUGS.has(s)) {
    return ["close-btn-click", "outside-click", "escape"];
  }
  if (component === "combobox" && s === "combobox") {
    return ["item-click", "escape"];
  }
  if (component === "toolbar" && s === "toolbar") {
    return ["item-click", "outside-click", "escape"];
  }
  if (component === "command" && s === "command-dialog") {
    return ["escape", "outside-click"];
  }
  if (component === "date-picker" && s === "date-picker") {
    return ["item-click", "trigger-reclick", "outside-click", "escape"];
  }
  if (component === "date-range-picker" && s === "date-range-picker") {
    return ["trigger-reclick", "outside-click", "escape"];
  }
  return [];
}

export function resolveRafTrajectoryOptions(component, slug = "") {
  if (isDisclosureComponent(component)) {
    return { axis: "height", direction: "down", tolerancePx: 2 };
  }
  if (isTabsComponent(component)) {
    return { axis: "left", direction: "right", tolerancePx: 2 };
  }
  if (isToastComponent(component) && slug === "toast-custom-position") {
    return { axis: "top", direction: "down", tolerancePx: 2 };
  }
  return { axis: "top", direction: "up", tolerancePx: 2 };
}

export function resolveDefaultGuiDiffCapture(component) {
  if (
    isDisclosureComponent(component) ||
    isScrollAreaComponent(component) ||
    isTabsComponent(component) ||
    isToolbarComponent(component) ||
    isCheckboxComponent(component) ||
    isRadioGroupComponent(component) ||
    isSwitchComponent(component) ||
    isToggleComponent(component) ||
    isToggleGroupComponent(component) ||
    isFieldComponent(component) ||
    isLabelComponent(component) ||
    isSliderComponent(component) ||
    isOtpFieldComponent(component) ||
    isMeterComponent(component) ||
    isProgressComponent(component) ||
    isAvatarComponent(component) ||
    isSeparatorComponent(component) ||
    isCommandComponent(component) ||
    isCarouselComponent(component) ||
    isPaginationComponent(component) ||
    isRatingGroupComponent(component) ||
    isResizableComponent(component) ||
    isAccessibleIconComponent(component) ||
    isAspectRatioComponent(component) ||
    isVisuallyHiddenComponent(component) ||
    isInlineDateTimeComponent(component)
  ) {
    return "";
  }
  if (isDatePickerComponent(component)) return DATE_PICKER_GUI_DIFF_CAPTURE;
  if (isDateRangePickerComponent(component)) return DATE_RANGE_PICKER_GUI_DIFF_CAPTURE;
  if (isContextMenuComponent(component)) return CONTEXT_MENU_GUI_DIFF_CAPTURE;
  if (isMenubarComponent(component)) return MENUBAR_GUI_DIFF_CAPTURE;
  if (isNavigationMenuComponent(component)) return NAVIGATION_MENU_GUI_DIFF_CAPTURE;
  if (isMenuComponent(component)) return MENU_GUI_DIFF_CAPTURE;
  if (isSelectComponent(component)) return SELECT_GUI_DIFF_CAPTURE;
  if (isComboboxComponent(component)) return COMBOBOX_GUI_DIFF_CAPTURE;
  if (component === "preview-card") return PREVIEW_CARD_GUI_DIFF_CAPTURE;
  if (component === "tooltip") return TOOLTIP_GUI_DIFF_CAPTURE;
  return DEFAULT_GUI_DIFF_CAPTURE;
}

export function resolveDefaultGuiDiffTrigger(component) {
  if (isDisclosureComponent(component)) return "click:button";
  if (isNavigationMenuComponent(component)) return "hover:nav button";
  if (isTabsComponent(component)) return "click:[role='tab']:nth-of-type(2)";
  if (isSwitchComponent(component)) return "click:[role='switch']";
  return "";
}

export function resolveDefaultGuiDiffActions(component) {
  if (isMenubarComponent(component)) {
    return ["click:[role='menubar'] button", "wait:300"];
  }
  if (isNavigationMenuComponent(component)) {
    return ["hover:nav button", "wait:400"];
  }
  if (isMenuComponent(component)) return ["click:button", "wait:300"];
  if (isSelectComponent(component)) return ["click:button[role='combobox']", "wait:300"];
  if (isComboboxComponent(component)) return ["click:input[role='combobox']", "wait:300"];
  if (component === "preview-card") return ["hover:a", "wait:800"];
  if (component === "tooltip") return ["hover:button", "wait:800"];
  if (isDatePickerComponent(component) || isDateRangePickerComponent(component)) {
    return ["click:button[data-segment='trigger']", "wait:300"];
  }
  return [];
}

export function resolveDefaultGuiDiffLocalActions(component) {
  if (isContextMenuComponent(component)) {
    return ["right-click:[data-monoxus-context-menu-trigger]", "wait:300"];
  }
  return [];
}

export function resolveDefaultGuiDiffRefActions(component) {
  if (isContextMenuComponent(component)) {
    return ["right-click:div[class*='Trigger']", "wait:300"];
  }
  return [];
}

export function matchesComponentSlug(slug, component) {
  if (!slug || !component) return false;
  return slug === component || slug.startsWith(`${component}-`);
}

export function extractStorySlugsFromHrefs(hrefs, component) {
  const slugs = new Set();
  for (const href of Array.isArray(hrefs) ? hrefs : []) {
    const m = String(href || "").match(/\/storybooxus\/([^/?#]+)/);
    if (m && m[1] && matchesComponentSlug(m[1], component)) {
      slugs.add(m[1]);
    }
  }
  return Array.from(slugs);
}

export function isDialogTargetStory(component, slug = "") {
  const s = String(slug || "");
  return (
    component === "dialog" ||
    component === "alert-dialog" ||
    s === "command-dialog" ||
    s.endsWith("-open-from-menu")
  );
}

export function resolveOverlaySelector(component, slug = "") {
  if (isDialogTargetStory(component, slug)) return DIALOG_OVERLAY_SELECTOR;
  if (isComboboxComponent(component)) return COMBOBOX_OVERLAY_SELECTOR;
  if (isDatePickerComponent(component)) return DATE_PICKER_OVERLAY_SELECTOR;
  if (isDateRangePickerComponent(component)) return DATE_RANGE_PICKER_OVERLAY_SELECTOR;
  return GENERIC_OVERLAY_SELECTOR;
}

function isMenuItemDisabled(item) {
  if (!item) return true;
  if (item.disabled === true) return true;
  const ariaDisabled =
    typeof item.getAttribute === "function"
      ? item.getAttribute("aria-disabled")
      : item.ariaDisabled;
  if (ariaDisabled === "true") return true;
  const hasDataDisabled =
    typeof item.hasAttribute === "function"
      ? item.hasAttribute("data-disabled")
      : Boolean(item.dataDisabled);
  return hasDataDisabled;
}

export function pickDialogMenuItem(menuItems) {
  const enabled = Array.from(menuItems || []).filter(
    (item) => item && !isMenuItemDisabled(item),
  );
  if (enabled.length === 0) return null;
  const matched = enabled.find((item) =>
    MENU_DIALOG_TRIGGER_PATTERN.test(String(item.textContent || "").trim()),
  );
  return matched || enabled[enabled.length - 1];
}

export function sanitizeRunName(raw, fallback = "monoxus-qa") {
  const input = String(raw ?? "").trim();
  if (!input) return fallback;
  const cleaned = input
    .replace(/[^A-Za-z0-9._-]+/g, "-")
    .replace(/\.{2,}/g, ".")
    .replace(/^[-.]+|[-.]+$/g, "");
  return cleaned || fallback;
}

export function formatHelp() {
  return [
    "Usage: node site/scripts/qa_stories.mjs --component <slug> [options]",
    "",
    "Options:",
    "  --component <slug>          Component slug (required unless --help)",
    `  --base-url <url>            Local site base URL (default: ${DEFAULT_BASE_URL})`,
    "  --out-dir <dir>             Output directory for screenshots (default: /tmp/monoxus-qa/<component>)",
    `  --modes <csv>               Comma-separated modes: raf,overlap,occlusion,screenshots,behavioral,gui-diff (default: ${DEFAULT_MODES.join(",")})`,
    "  --stories <csv>             Explicit story slugs (otherwise discovered from /docs/components/<component>)",
    "  --gui-diff-ref <url>        Reference URL for gui-diff compare",
    "  --gui-diff-target <heading> Target heading filter for gui-diff (--target-filter)",
    `  --gui-diff-selector <css>   CSS selector for gui-diff (default: ${DEFAULT_GUI_DIFF_SELECTOR})`,
    "  --gui-diff-trigger <trig>   Scoped motion trigger for gui-diff (e.g. click:button)",
    "  --gui-diff-action <act>     Repeatable action for gui-diff (e.g. hover:a, wait:800)",
    "  --gui-diff-local-action <a> Repeatable local-only action for gui-diff",
    "  --gui-diff-ref-action <a>   Repeatable reference-only action for gui-diff",
    `  --gui-diff-capture <css>    Capture selector for gui-diff (default: ${DEFAULT_GUI_DIFF_CAPTURE})`,
    "  --run-name <name>           Run name for gui-diff (sanitized to [A-Za-z0-9._-])",
    `  --themes <csv>              Comma-separated themes: light,dark (default: ${DEFAULT_THEMES.join(",")})`,
    "  --help, -h                  Show this help message",
  ].join("\n");
}

export function parseArgs(argv) {
  const args = Array.isArray(argv) ? argv : [];
  const opts = {
    help: false,
    component: "",
    baseUrl: DEFAULT_BASE_URL,
    outDir: "",
    modes: [...DEFAULT_MODES],
    stories: [],
    guiDiffRef: "",
    guiDiffTarget: "",
    guiDiffSelector: DEFAULT_GUI_DIFF_SELECTOR,
    guiDiffTrigger: "",
    guiDiffActions: [],
    guiDiffLocalActions: [],
    guiDiffRefActions: [],
    guiDiffCapture: DEFAULT_GUI_DIFF_CAPTURE,
    runName: "",
    themes: [...DEFAULT_THEMES],
  };

  let explicitOutDir = false;
  let explicitGuiDiffCapture = false;
  let explicitGuiDiffTrigger = false;

  for (let i = 0; i < args.length; i += 1) {
    const token = args[i];
    if (token === "--help" || token === "-h") {
      opts.help = true;
      continue;
    }

    if (!token.startsWith("--")) {
      throw new Error(`Unexpected positional argument: ${token}`);
    }

    let flag = token;
    let value;
    const eqIdx = token.indexOf("=");
    if (eqIdx !== -1) {
      flag = token.slice(0, eqIdx);
      value = token.slice(eqIdx + 1);
    } else {
      if (i + 1 >= args.length || args[i + 1].startsWith("--")) {
        throw new Error(`Missing value for ${flag}`);
      }
      i += 1;
      value = args[i];
    }

    switch (flag) {
      case "--component":
        opts.component = value.trim();
        break;
      case "--base-url":
        opts.baseUrl = value.trim().replace(/\/+$/, "");
        break;
      case "--out-dir":
        opts.outDir = value.trim();
        explicitOutDir = true;
        break;
      case "--modes": {
        const parsed = value
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean);
        if (parsed.length === 0) {
          throw new Error("--modes must specify at least one mode");
        }
        for (const m of parsed) {
          if (!VALID_MODES.has(m)) {
            throw new Error(`Invalid mode: ${m}`);
          }
        }
        opts.modes = [...new Set(parsed)];
        break;
      }
      case "--stories":
        opts.stories = value
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean);
        break;
      case "--gui-diff-ref":
        opts.guiDiffRef = value.trim();
        break;
      case "--gui-diff-target":
        opts.guiDiffTarget = value.trim();
        break;
      case "--gui-diff-selector":
        opts.guiDiffSelector = value.trim();
        break;
      case "--gui-diff-trigger":
        opts.guiDiffTrigger = value.trim();
        explicitGuiDiffTrigger = true;
        break;
      case "--gui-diff-action":
        opts.guiDiffActions.push(value.trim());
        break;
      case "--gui-diff-local-action":
        opts.guiDiffLocalActions.push(value.trim());
        break;
      case "--gui-diff-ref-action":
        opts.guiDiffRefActions.push(value.trim());
        break;
      case "--gui-diff-capture":
        opts.guiDiffCapture = value.trim();
        explicitGuiDiffCapture = true;
        break;
      case "--run-name":
        opts.runName = sanitizeRunName(value);
        break;
      case "--themes": {
        const parsed = value
          .split(",")
          .map((s) => s.trim().toLowerCase())
          .filter(Boolean);
        if (parsed.length === 0) {
          throw new Error("--themes must specify at least one theme");
        }
        for (const t of parsed) {
          if (!VALID_THEMES.has(t)) {
            throw new Error(`Invalid theme: ${t}`);
          }
        }
        opts.themes = [...new Set(parsed)];
        break;
      }
      default:
        throw new Error(`Unknown option: ${flag}`);
    }
  }

  if (!opts.help && !opts.component) {
    throw new Error("Missing required option: --component <slug>");
  }

  if (!explicitOutDir && opts.component) {
    opts.outDir = `/tmp/monoxus-qa/${opts.component}`;
  }

  if (!explicitGuiDiffCapture && opts.component) {
    opts.guiDiffCapture = resolveDefaultGuiDiffCapture(opts.component);
  }

  if (
    !explicitGuiDiffTrigger &&
    opts.component &&
    opts.guiDiffActions.length === 0 &&
    opts.guiDiffLocalActions.length === 0 &&
    opts.guiDiffRefActions.length === 0
  ) {
    opts.guiDiffTrigger = resolveDefaultGuiDiffTrigger(opts.component);
  }

  return opts;
}

export function analyzeMonotonicTrajectory(
  frames,
  { axis = "top", direction = "up", tolerancePx = 2 } = {},
) {
  if (!Array.isArray(frames) || frames.length === 0) {
    return {
      ok: false,
      count: 0,
      first: null,
      last: null,
      min: null,
      max: null,
      maxReversePx: 0,
      reason: "no frames captured",
    };
  }

  const samples = [];
  for (const frame of frames) {
    const val = frame && typeof frame[axis] === "number" ? frame[axis] : NaN;
    if (Number.isFinite(val)) {
      samples.push({ f: frame.f ?? samples.length, value: val });
    }
  }

  if (samples.length === 0) {
    return {
      ok: false,
      count: 0,
      first: null,
      last: null,
      min: null,
      max: null,
      maxReversePx: 0,
      reason: `no finite '${axis}' values in frames`,
    };
  }

  const first = samples[0].value;
  const last = samples[samples.length - 1].value;
  let min = first;
  let max = first;
  let maxReversePx = 0;
  let worstFrame = null;

  for (let i = 0; i < samples.length; i += 1) {
    const curr = samples[i].value;
    if (curr < min) min = curr;
    if (curr > max) max = curr;
    if (i === 0) continue;
    const prev = samples[i - 1].value;
    const reverse =
      direction === "down" || direction === "right" ? prev - curr : curr - prev;
    if (reverse > maxReversePx) {
      maxReversePx = reverse;
      worstFrame = samples[i].f;
    }
  }

  const ok = maxReversePx <= tolerancePx;
  const reason = ok
    ? "monotonic"
    : `reversed ${maxReversePx.toFixed(2)}px (tolerance ${tolerancePx}px) at frame ${worstFrame}`;

  return {
    ok,
    count: samples.length,
    first,
    last,
    min,
    max,
    maxReversePx: Number(maxReversePx.toFixed(2)),
    reason,
  };
}

function sameBox(a, b, eps = 1) {
  return (
    Math.abs(a.left - b.left) <= eps &&
    Math.abs(a.top - b.top) <= eps &&
    Math.abs(a.right - b.right) <= eps &&
    Math.abs(a.bottom - b.bottom) <= eps
  );
}

export function detectElementOverlaps(
  controls,
  texts,
  { minOverlapPx = 2 } = {},
) {
  const safeControls = Array.isArray(controls) ? controls : [];
  const safeTexts = Array.isArray(texts) ? texts : [];
  const overlaps = [];

  for (const ctrl of safeControls) {
    if (!ctrl) continue;
    for (const txt of safeTexts) {
      if (!txt) continue;

      if (txt.isDescendant === true || ctrl.isDescendant === true) {
        continue;
      }
      if (
        ctrl.id !== undefined &&
        txt.controlId !== undefined &&
        ctrl.id === txt.controlId
      ) {
        continue;
      }
      if (sameBox(ctrl, txt)) {
        continue;
      }

      const overlapWidth = Math.min(ctrl.right, txt.right) - Math.max(ctrl.left, txt.left);
      const overlapHeight = Math.min(ctrl.bottom, txt.bottom) - Math.max(ctrl.top, txt.top);

      if (overlapWidth >= minOverlapPx && overlapHeight >= minOverlapPx) {
        overlaps.push({
          control: ctrl.label ?? "<control>",
          text: txt.label ?? "<text>",
          overlapWidth: Number(overlapWidth.toFixed(2)),
          overlapHeight: Number(overlapHeight.toFixed(2)),
          overlapArea: Number((overlapWidth * overlapHeight).toFixed(2)),
        });
      }
    }
  }

  return {
    ok: overlaps.length === 0,
    overlaps,
  };
}

export function evaluateOverlapSnapshot(item) {
  if (!item || !item.mounted) {
    return {
      slug: item?.slug,
      mounted: false,
      ok: true,
      overlaps: [],
      ...(item?.scrollProbe !== undefined && item?.scrollProbe !== null
        ? { scrollProbe: item.scrollProbe }
        : {}),
    };
  }
  const res = detectElementOverlaps(item.controls, item.texts);
  const scrollProbeOk = !item.scrollProbe || Boolean(item.scrollProbe.ok);
  const result = {
    slug: item.slug,
    mounted: true,
    ...res,
    ok: res.ok && scrollProbeOk,
  };
  if (item.scrollProbe !== undefined && item.scrollProbe !== null) {
    result.scrollProbe = item.scrollProbe;
  }
  return result;
}

export function checkScopedOcclusion(
  primaryRect,
  overlayRect,
  { minGapPx = 0 } = {},
) {
  if (!primaryRect || !overlayRect) {
    return {
      ok: false,
      gapPx: null,
      intersectionArea: 0,
      reason: "missing primary or overlay rect",
    };
  }

  const ix = Math.max(
    0,
    Math.min(primaryRect.right, overlayRect.right) -
      Math.max(primaryRect.left, overlayRect.left),
  );
  const iy = Math.max(
    0,
    Math.min(primaryRect.bottom, overlayRect.bottom) -
      Math.max(primaryRect.top, overlayRect.top),
  );
  const intersectionArea = Number((ix * iy).toFixed(2));
  const gapPx = Number((overlayRect.top - primaryRect.bottom).toFixed(2));

  const ok =
    ix === 0 ||
    overlayRect.top >= primaryRect.bottom + minGapPx ||
    primaryRect.top >= overlayRect.bottom + minGapPx;

  return {
    ok,
    gapPx,
    intersectionArea,
  };
}

export function evaluateDisclosureSettledClose({
  slug = "",
  skipped = false,
  reason = "",
  triggerFound = false,
  panelFound = false,
  closedHeight = null,
  hiddenAttr = null,
} = {}) {
  const requireHiddenUntilFound = isHiddenUntilFoundSlug(slug);
  if (skipped) {
    return {
      probe: "disclosure-settled-close",
      slug,
      skipped: true,
      ok: true,
      requireHiddenUntilFound,
      reason: reason || "skipped",
    };
  }
  if (!triggerFound) {
    return {
      probe: "disclosure-settled-close",
      slug,
      ok: false,
      closedHeight: null,
      hiddenAttr: null,
      requireHiddenUntilFound,
      reason: "disclosure trigger not found",
    };
  }
  if (!panelFound) {
    if (requireHiddenUntilFound) {
      return {
        probe: "disclosure-settled-close",
        slug,
        ok: false,
        closedHeight: null,
        hiddenAttr: null,
        requireHiddenUntilFound,
        reason: 'expected hidden="until-found" panel to remain mounted after close',
      };
    }
    return {
      probe: "disclosure-settled-close",
      slug,
      ok: true,
      closedHeight: 0,
      hiddenAttr: null,
      requireHiddenUntilFound,
      reason: "panel unmounted after close",
    };
  }

  const heightOk =
    typeof closedHeight === "number" &&
    Number.isFinite(closedHeight) &&
    closedHeight <= 1;
  const hiddenOk = !requireHiddenUntilFound || hiddenAttr === "until-found";
  const reasons = [];
  if (!heightOk) {
    reasons.push(`closed panel height ${closedHeight}px > 1px`);
  }
  if (!hiddenOk) {
    reasons.push(
      `expected hidden="until-found", got ${JSON.stringify(hiddenAttr ?? null)}`,
    );
  }
  const ok = reasons.length === 0;
  return {
    probe: "disclosure-settled-close",
    slug,
    ok,
    closedHeight,
    hiddenAttr: hiddenAttr ?? null,
    requireHiddenUntilFound,
    reason: ok ? "settled closed" : reasons.join("; "),
  };
}

export function evaluateMultiTriggerSwitch(
  {
    slug = "",
    skipped = false,
    reason = "",
    triggerCount = 0,
    text1 = "",
    text2 = "",
    popupRect1 = null,
    popupRect2 = null,
    positionerRect1 = null,
    positionerRect2 = null,
    instantDuringSwitch = null,
  } = {},
  { minTextLengthDiff = 2 } = {},
) {
  const animating = isAnimatingStory(slug);
  if (skipped) {
    return {
      probe: "multi-trigger-switch",
      slug,
      skipped: true,
      ok: true,
      animating,
      reason: reason || "skipped",
    };
  }
  if ((triggerCount ?? 0) < 2) {
    return {
      probe: "multi-trigger-switch",
      slug,
      ok: false,
      triggerCount: triggerCount ?? 0,
      animating,
      reason: `fewer than 2 overlay triggers found (${triggerCount ?? 0})`,
    };
  }
  if (!popupRect1 || !popupRect2) {
    return {
      probe: "multi-trigger-switch",
      slug,
      ok: false,
      triggerCount,
      animating,
      reason: "overlay popup rect missing for trigger 1 or trigger 2",
    };
  }

  const norm1 = String(text1 ?? "").trim();
  const norm2 = String(text2 ?? "").trim();
  const contentChanged = norm2 !== norm1;
  const reasons = [];
  if (!contentChanged) {
    reasons.push("popup content did not change after switching to trigger 2");
  }

  let positionerMoved = null;
  let notInstantTriggerChange = null;
  let expectSizeChange = false;
  let popupSizeChanged = null;

  if (animating) {
    positionerMoved = Boolean(
      positionerRect1 &&
        positionerRect2 &&
        (positionerRect2.x !== positionerRect1.x ||
          positionerRect2.y !== positionerRect1.y),
    );
    if (!positionerMoved) {
      reasons.push("positioner did not move between trigger 1 and trigger 2");
    }

    notInstantTriggerChange = instantDuringSwitch !== "trigger-change";
    if (!notInstantTriggerChange) {
      reasons.push('data-instant was "trigger-change" during animating trigger switch');
    }

    expectSizeChange =
      norm1.length > 0 &&
      norm2.length > 0 &&
      Math.abs(norm2.length - norm1.length) >= minTextLengthDiff;
    popupSizeChanged =
      Math.abs(popupRect2.width - popupRect1.width) > 1 ||
      Math.abs(popupRect2.height - popupRect1.height) > 1;
    if (expectSizeChange && !popupSizeChanged) {
      reasons.push(
        "popup dimensions stayed frozen across different-length trigger contents",
      );
    }
  }

  const ok = reasons.length === 0;
  return {
    probe: "multi-trigger-switch",
    slug,
    ok,
    triggerCount,
    contentChanged,
    animating,
    positionerMoved,
    notInstantTriggerChange,
    expectSizeChange,
    popupSizeChanged,
    instantDuringSwitch: instantDuringSwitch ?? null,
    reason: ok ? "multi-trigger switch verified" : reasons.join("; "),
  };
}

export function evaluateFocusReturn({
  slug = "",
  kind = "",
  scenario = null,
  expectFocusStolen = null,
  expectFocusVisible = null,
  focusVisible = null,
  overlayClosed = true,
  inactiveTriggerBlocked = null,
  skipped = false,
  reason = "",
  invokerFound = false,
  overlayOpened = false,
  returnedToInvoker = false,
  activeTag = null,
  activeText = null,
  expectedText = null,
} = {}) {
  const resolvedScenario = scenario || null;
  const scenarioPrefix = resolvedScenario ? `[${resolvedScenario}] ` : "";
  const extraFields = {
    ...(resolvedScenario ? { scenario: resolvedScenario } : {}),
    ...(focusVisible !== null ? { focusVisible: Boolean(focusVisible) } : {}),
    ...(inactiveTriggerBlocked !== null
      ? { inactiveTriggerBlocked: Boolean(inactiveTriggerBlocked) }
      : {}),
  };
  if (skipped) {
    return {
      probe: "focus-return",
      slug,
      kind,
      ...extraFields,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  if (!invokerFound) {
    return {
      probe: "focus-return",
      slug,
      kind,
      ...extraFields,
      ok: false,
      returnedToInvoker: false,
      reason: `${scenarioPrefix}invoker element not found (${resolvedScenario || kind || "unknown"})`,
    };
  }
  if (!overlayOpened) {
    return {
      probe: "focus-return",
      slug,
      kind,
      ...extraFields,
      ok: false,
      returnedToInvoker: false,
      reason: `${scenarioPrefix}overlay did not open (${resolvedScenario || kind || "unknown"})`,
    };
  }
  if (inactiveTriggerBlocked === false) {
    return {
      probe: "focus-return",
      slug,
      kind,
      ...extraFields,
      ok: false,
      returnedToInvoker: Boolean(returnedToInvoker),
      activeTag: activeTag ?? null,
      activeText: activeText ?? null,
      expectedText: expectedText ?? null,
      reason: `${scenarioPrefix}inactive trigger was not blocked from pointer interaction while modal overlay was open`,
    };
  }
  if (overlayClosed === false) {
    return {
      probe: "focus-return",
      slug,
      kind,
      ...extraFields,
      ok: false,
      returnedToInvoker: Boolean(returnedToInvoker),
      activeTag: activeTag ?? null,
      activeText: activeText ?? null,
      expectedText: expectedText ?? null,
      reason: `${scenarioPrefix}overlay remained open after dismiss`,
    };
  }
  const isNoSteal = expectFocusStolen === false || resolvedScenario === "hover-leave";
  const actualLabel = `<${activeTag || "unknown"}> "${activeText || ""}"`;
  if (isNoSteal) {
    const stayedOnBody =
      !returnedToInvoker && (activeTag === null || activeTag === "body");
    return {
      probe: "focus-return",
      slug,
      kind,
      ...extraFields,
      ok: stayedOnBody,
      returnedToInvoker: Boolean(returnedToInvoker),
      activeTag: activeTag ?? null,
      activeText: activeText ?? null,
      expectedText: expectedText ?? null,
      reason: stayedOnBody
        ? `${scenarioPrefix}focus stayed on <body> (not stolen)`
        : `${scenarioPrefix}${resolvedScenario || "dismiss"} stole focus to ${actualLabel} (expected <body>)`,
    };
  }
  const returnedOk = Boolean(returnedToInvoker);
  const expectedLabel = expectedText || "invoker";
  const fvMismatch =
    returnedOk &&
    expectFocusVisible !== null &&
    focusVisible !== null &&
    Boolean(focusVisible) !== Boolean(expectFocusVisible);
  const ok = returnedOk && !fvMismatch;
  const failReason = !returnedOk
    ? `${scenarioPrefix}expected focus on ${expectedLabel}, got ${actualLabel}`
    : `${scenarioPrefix}expected :focus-visible=${Boolean(expectFocusVisible)} on ${expectedLabel}, got ${Boolean(focusVisible)}`;
  return {
    probe: "focus-return",
    slug,
    kind,
    ...extraFields,
    ok,
    returnedToInvoker: returnedOk,
    activeTag: activeTag ?? null,
    activeText: activeText ?? null,
    expectedText: expectedText ?? null,
    reason: ok
      ? `${scenarioPrefix}focus returned to ${expectedLabel}`
      : failReason,
  };
}

export function evaluateStickyTocProbe({
  slug = "",
  skipped = false,
  reason = "",
  viewportWidth = 1440,
  found = false,
  position = null,
  top = null,
  scrollY = null,
} = {}) {
  if (skipped) {
    return {
      probe: "docs-sticky-toc",
      slug,
      skipped: true,
      ok: true,
      viewportWidth,
      reason: reason || "skipped",
    };
  }
  if (typeof viewportWidth === "number" && viewportWidth < 1280) {
    return {
      probe: "docs-sticky-toc",
      slug,
      skipped: true,
      ok: true,
      viewportWidth,
      reason: `viewport width ${viewportWidth}px < 1280px (desktop TOC hidden)`,
    };
  }
  if (!found) {
    return {
      probe: "docs-sticky-toc",
      slug,
      ok: false,
      viewportWidth,
      found: false,
      reason: 'aside[aria-label="On this page"] not found',
    };
  }
  const positionOk = position === "sticky";
  const topOk =
    typeof top === "number" && Number.isFinite(top) && top >= 60 && top <= 150;
  const reasons = [];
  if (!positionOk) {
    reasons.push(`expected position="sticky", got ${JSON.stringify(position)}`);
  }
  if (!topOk) {
    reasons.push(`expected top in [60, 150], got ${top}px`);
  }
  const ok = reasons.length === 0;
  return {
    probe: "docs-sticky-toc",
    slug,
    ok,
    viewportWidth,
    found: true,
    position,
    top,
    scrollY,
    reason: ok ? "sticky TOC verified" : reasons.join("; "),
  };
}

export function evaluateApiReferenceCollapsibleProbe({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  initialExpanded = null,
  afterOpenExpanded = null,
  afterCloseExpanded = null,
} = {}) {
  if (skipped) {
    return {
      probe: "api-reference-collapsible",
      slug,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  if (!found) {
    return {
      probe: "api-reference-collapsible",
      slug,
      ok: false,
      found: false,
      reason: "PropsTable [data-monoxus-collapsible-trigger] not found",
    };
  }
  const reasons = [];
  if (initialExpanded !== "false") {
    reasons.push(
      `expected initial aria-expanded="false", got ${JSON.stringify(initialExpanded)}`,
    );
  }
  if (afterOpenExpanded !== "true") {
    reasons.push(
      `expected expanded aria-expanded="true", got ${JSON.stringify(afterOpenExpanded)}`,
    );
  }
  if (afterCloseExpanded !== "false") {
    reasons.push(
      `expected collapsed aria-expanded="false", got ${JSON.stringify(afterCloseExpanded)}`,
    );
  }
  const ok = reasons.length === 0;
  return {
    probe: "api-reference-collapsible",
    slug,
    ok,
    found: true,
    initialExpanded,
    afterOpenExpanded,
    afterCloseExpanded,
    reason: ok ? "API reference collapsible verified" : reasons.join("; "),
  };
}

export function evaluateCodeblockScrollAnchorProbe({
  slug = "",
  skipped = false,
  reason = "",
  foundExpand = false,
  foundCollapse = false,
  rectTopBefore = null,
  rectTopAfter = null,
} = {}) {
  if (skipped) {
    return {
      probe: "codeblock-scroll-anchor",
      slug,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  if (!foundExpand) {
    return {
      probe: "codeblock-scroll-anchor",
      slug,
      skipped: true,
      ok: true,
      reason: "no expandable codeblock found on page",
    };
  }
  if (!foundCollapse) {
    return {
      probe: "codeblock-scroll-anchor",
      slug,
      ok: false,
      reason: "Collapse code button not found after expanding codeblock",
    };
  }
  const belowHeaderOk =
    typeof rectTopAfter === "number" &&
    Number.isFinite(rectTopAfter) &&
    rectTopAfter >= 71;
  const driftPx =
    typeof rectTopBefore === "number" &&
    typeof rectTopAfter === "number" &&
    Number.isFinite(rectTopBefore) &&
    Number.isFinite(rectTopAfter)
      ? Number(Math.abs(rectTopAfter - rectTopBefore).toFixed(2))
      : null;
  const anchorOk = driftPx !== null && driftPx <= 4;
  const reasons = [];
  if (!belowHeaderOk) {
    reasons.push(
      `collapsed toggle top ${rectTopAfter}px < 71px (under sticky header)`,
    );
  }
  if (!anchorOk) {
    reasons.push(
      `scroll-anchor drift ${driftPx}px > 4px (before=${rectTopBefore}px, after=${rectTopAfter}px)`,
    );
  }
  const ok = reasons.length === 0;
  return {
    probe: "codeblock-scroll-anchor",
    slug,
    ok,
    rectTopBefore,
    rectTopAfter,
    driftPx,
    reason: ok ? "codeblock scroll-anchor verified" : reasons.join("; "),
  };
}

export function evaluateTabsInteraction({
  slug = "",
  tabsCount = 0,
  initialTab0Selected = false,
  initialTab0Active = false,
  initialIndicatorHidden = true,
  initialIndicatorWidth = 0,
  initialIndicatorHeight = 0,
  initialIndicatorWidthDiff = Infinity,
  initialIndicatorLeftDiff = Infinity,
  afterClickTab1Selected = false,
  afterClickTab1Active = false,
  afterClickTab0Selected = true,
  afterClickTab0Active = true,
  afterClickDirection = null,
  afterClickIndicatorLeftIncreased = false,
  afterClickIndicatorLeftDiff = Infinity,
  afterClickPanelSwitched = false,
  afterClickVisiblePanelCount = 0,
  afterClickStuckEndingCount = 0,
  afterBackDirection = null,
  afterBackIndicatorReturned = false,
  arrowMovedFocusToTab1 = false,
  arrowDidNotActivateTab1 = false,
  enterActivatedTab1 = false,
} = {}) {
  const reasons = [];
  if (tabsCount < 2) {
    reasons.push(`expected >= 2 tabs, found ${tabsCount}`);
  }
  if (!initialTab0Selected || !initialTab0Active) {
    reasons.push("initial tabs[0] missing aria-selected='true' or data-active");
  }
  if (initialIndicatorHidden) {
    reasons.push("initial indicator has [hidden]");
  }
  if (!(initialIndicatorWidth > 0 && initialIndicatorHeight > 0)) {
    reasons.push(
      `initial indicator non-positive size (${initialIndicatorWidth}x${initialIndicatorHeight})`,
    );
  }
  if (!(initialIndicatorWidthDiff <= 2 && initialIndicatorLeftDiff <= 2)) {
    reasons.push(
      `initial indicator drift > 2px (widthDiff=${initialIndicatorWidthDiff}, leftDiff=${initialIndicatorLeftDiff})`,
    );
  }
  if (!afterClickTab1Selected || !afterClickTab1Active || afterClickTab0Selected || afterClickTab0Active) {
    reasons.push("clicking tabs[1] did not transfer active/selected state");
  }
  if (afterClickDirection !== "right") {
    reasons.push(`expected data-activation-direction='right', got ${JSON.stringify(afterClickDirection)}`);
  }
  if (!afterClickIndicatorLeftIncreased || !(afterClickIndicatorLeftDiff <= 2)) {
    reasons.push(
      `indicator did not align with tabs[1] (increased=${afterClickIndicatorLeftIncreased}, leftDiff=${afterClickIndicatorLeftDiff})`,
    );
  }
  if (!afterClickPanelSwitched) {
    reasons.push("panel content did not switch after clicking tabs[1]");
  }
  if (slug === "tabs-animated-panels") {
    if (afterClickVisiblePanelCount !== 1) {
      reasons.push(`expected 1 visible panel after settle, found ${afterClickVisiblePanelCount}`);
    }
    if (afterClickStuckEndingCount > 0) {
      reasons.push(`${afterClickStuckEndingCount} panel(s) stuck with data-ending-style after settle`);
    }
  }
  if (afterBackDirection !== "left") {
    reasons.push(`expected data-activation-direction='left' on return, got ${JSON.stringify(afterBackDirection)}`);
  }
  if (!afterBackIndicatorReturned) {
    reasons.push("indicator did not return to tabs[0]");
  }
  if (!arrowMovedFocusToTab1) {
    reasons.push("ArrowRight did not move focus to tabs[1]");
  }
  if (!arrowDidNotActivateTab1) {
    reasons.push("ArrowRight unexpectedly activated tabs[1] in default manual mode");
  }
  if (!enterActivatedTab1) {
    reasons.push("Enter did not activate focused tabs[1]");
  }
  const ok = reasons.length === 0;
  return {
    probe: "tabs-interaction",
    slug,
    ok,
    reason: ok ? "tabs interaction, indicator geometry, and manual roving verified" : reasons.join("; "),
  };
}

export function evaluateToolbarInteraction({
  slug = "",
  toolbarFound = false,
  orientation = null,
  separatorOrientation = null,
  tabZeroCount = 0,
  rovingSequenceOk = false,
  rovingSteps = [],
  selectOpened = false,
  selectUpdatedToArial = false,
  selectFocusReturnedToTrigger = false,
} = {}) {
  const reasons = [];
  if (!toolbarFound) {
    reasons.push("no [role='toolbar'] element found");
  }
  if (orientation !== "horizontal") {
    reasons.push(`expected aria-orientation='horizontal', got ${JSON.stringify(orientation)}`);
  }
  if (separatorOrientation !== "vertical") {
    reasons.push(
      `expected separator data-orientation='vertical', got ${JSON.stringify(separatorOrientation)}`,
    );
  }
  if (tabZeroCount !== 1) {
    reasons.push(`expected single tabindex='0' across toolbar items, found ${tabZeroCount}`);
  }
  if (!rovingSequenceOk) {
    reasons.push(`roving ArrowRight loop mismatch: ${JSON.stringify(rovingSteps)}`);
  }
  if (!selectOpened) {
    reasons.push("embedded Select listbox did not open");
  }
  if (!selectUpdatedToArial) {
    reasons.push("embedded Select trigger did not update to 'Arial'");
  }
  if (!selectFocusReturnedToTrigger) {
    reasons.push("focus did not return to Toolbar::Button-wrapped Select::Trigger");
  }
  const ok = reasons.length === 0;
  return {
    probe: "toolbar-interaction",
    slug,
    ok,
    reason: ok ? "toolbar roving loop and embedded Select composition verified" : reasons.join("; "),
  };
}

export function evaluateHoverGapBridge({
  slug = "",
  skipped = false,
  reason = "",
  triggerFound = false,
  overlayOpened = false,
  gapPoint = null,
  stayedOpenInGap = false,
  closedOnExit = false,
} = {}) {
  if (skipped) {
    return {
      probe: "hover-gap-bridge",
      slug,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  if (!triggerFound) {
    return {
      probe: "hover-gap-bridge",
      slug,
      ok: false,
      reason: "hover trigger not found",
    };
  }
  if (!overlayOpened) {
    return {
      probe: "hover-gap-bridge",
      slug,
      ok: false,
      reason: "overlay did not open on hover",
    };
  }
  if (
    !gapPoint ||
    typeof gapPoint.x !== "number" ||
    typeof gapPoint.y !== "number" ||
    !Number.isFinite(gapPoint.x) ||
    !Number.isFinite(gapPoint.y)
  ) {
    return {
      probe: "hover-gap-bridge",
      slug,
      ok: false,
      gapPoint: gapPoint ?? null,
      reason: "could not compute trigger-to-popup gap coordinates",
    };
  }
  const reasons = [];
  if (!stayedOpenInGap) {
    reasons.push("overlay closed while pointer paused 600ms in off-arrow trigger<->popup gap");
  }
  if (!closedOnExit) {
    reasons.push("overlay remained open after moving pointer outside to opposite side");
  }
  const ok = reasons.length === 0;
  return {
    probe: "hover-gap-bridge",
    slug,
    ok,
    gapPoint,
    stayedOpenInGap: Boolean(stayedOpenInGap),
    closedOnExit: Boolean(closedOnExit),
    reason: ok
      ? "hover gap bridge stayed open for 600ms and closed on exit"
      : reasons.join("; "),
  };
}

export function evaluateHoverClickStick({
  slug = "",
  skipped = false,
  reason = "",
  triggerFound = false,
  fastOpened = false,
  fastElapsedMs = null,
  stuckAfterFastClick = false,
  survivedLeaveAfterFastClick = false,
  closedOnSecondClick = false,
  resetClosed = false,
  patientOpened = false,
  patientClosedOnClick = false,
} = {}) {
  if (skipped) {
    return {
      probe: "hover-click-stick",
      slug,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  if (!triggerFound) {
    return {
      probe: "hover-click-stick",
      slug,
      ok: false,
      reason: "hover trigger not found",
    };
  }
  const reasons = [];
  if (!fastOpened) {
    reasons.push("overlay did not open on hover (fast-click sub-check)");
  } else {
    if (
      typeof fastElapsedMs === "number" &&
      Number.isFinite(fastElapsedMs) &&
      fastElapsedMs >= 500
    ) {
      reasons.push(`fast click exceeded 500ms patient threshold (${fastElapsedMs}ms)`);
    }
    if (!stuckAfterFastClick) {
      reasons.push("overlay closed on <500ms fast trigger click instead of sticking open");
    }
    if (!survivedLeaveAfterFastClick) {
      reasons.push("click-promoted overlay closed when pointer moved to neutral (5,5)");
    }
    if (!closedOnSecondClick) {
      reasons.push("click-promoted overlay did not close on second trigger click");
    }
  }
  if (!resetClosed) {
    reasons.push("overlay did not reset closed before patient-click sub-check");
  }
  if (!patientOpened) {
    reasons.push("overlay did not reopen on hover (patient-click sub-check)");
  } else if (!patientClosedOnClick) {
    reasons.push("overlay did not close on >=500ms patient trigger click");
  }
  const ok = reasons.length === 0;
  return {
    probe: "hover-click-stick",
    slug,
    ok,
    fastElapsedMs:
      typeof fastElapsedMs === "number" && Number.isFinite(fastElapsedMs)
        ? fastElapsedMs
        : null,
    stuckAfterFastClick: Boolean(stuckAfterFastClick),
    survivedLeaveAfterFastClick: Boolean(survivedLeaveAfterFastClick),
    closedOnSecondClick: Boolean(closedOnSecondClick),
    resetClosed: Boolean(resetClosed),
    patientOpened: Boolean(patientOpened),
    patientClosedOnClick: Boolean(patientClosedOnClick),
    reason: ok
      ? "hover-click <500ms stick promotion and >=500ms patient close verified"
      : reasons.join("; "),
  };
}

export function evaluatePreviewCardTriggerClick({
  slug = "",
  skipped = false,
  reason = "",
  triggerFound = false,
  overlayOpened = false,
  clickPrevented = false,
  stayedOpenAfterClick = false,
  closedOnLeave = false,
} = {}) {
  if (skipped) {
    return {
      probe: "preview-card-trigger-click",
      slug,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  if (!triggerFound) {
    return {
      probe: "preview-card-trigger-click",
      slug,
      ok: false,
      reason: "preview-card trigger not found",
    };
  }
  if (!overlayOpened) {
    return {
      probe: "preview-card-trigger-click",
      slug,
      ok: false,
      reason: "preview-card did not open on hover",
    };
  }
  const reasons = [];
  if (!clickPrevented) {
    reasons.push("temporary preventDefault() guard did not intercept trigger click");
  }
  if (!stayedOpenAfterClick) {
    reasons.push("preview-card closed when clicking its hover-opened trigger");
  }
  if (!closedOnLeave) {
    reasons.push("preview-card remained open after moving pointer away");
  }
  const ok = reasons.length === 0;
  return {
    probe: "preview-card-trigger-click",
    slug,
    ok,
    clickPrevented: Boolean(clickPrevented),
    stayedOpenAfterClick: Boolean(stayedOpenAfterClick),
    closedOnLeave: Boolean(closedOnLeave),
    reason: ok
      ? "preview-card trigger click stayed open and closed on hover leave"
      : reasons.join("; "),
  };
}

export function evaluateEnabledControlCursor({
  slug = "",
  skipped = false,
  reason = "",
  scannedCount = 0,
  violations = [],
} = {}) {
  if (skipped) {
    return {
      probe: "enabled-control-cursor",
      slug,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  const list = Array.isArray(violations) ? violations : [];
  const count = Number(scannedCount) || 0;
  const ok = list.length === 0;
  return {
    probe: "enabled-control-cursor",
    slug,
    ok,
    scannedCount: count,
    violationCount: list.length,
    violations: list,
    reason: ok
      ? `scanned ${count} enabled interactive control(s) with zero cursor: not-allowed`
      : `${list.length} enabled interactive control(s) computed cursor: not-allowed (${list
          .map((v) => v?.text || v?.tag || "unknown")
          .slice(0, 5)
          .join(", ")})`,
  };
}

export function evaluateNestedSubmenuHover({
  slug = "",
  skipped = false,
  reason = "",
  outerTriggerFound = false,
  outerOpened = false,
  nestedTriggerFound = false,
  nestedOpened = false,
  nestedOffsetParentOutsideOuterViewport = false,
  nestedPositionerOutsideOuterPositioner = false,
  contentRight = NaN,
  viewportRight = NaN,
  widthAt150ms = NaN,
  widthAt500ms = NaN,
  bothOpenAfterPointerTransit = false,
  bothClosedAfterBlankLeave = false,
} = {}) {
  if (skipped) {
    return {
      probe: "nested-submenu-hover",
      slug,
      skipped: true,
      ok: true,
      reason: reason || "skipped",
    };
  }
  if (!outerTriggerFound) {
    return {
      probe: "nested-submenu-hover",
      slug,
      ok: false,
      reason: "outer navigation-menu trigger not found",
    };
  }
  if (!outerOpened) {
    return {
      probe: "nested-submenu-hover",
      slug,
      ok: false,
      reason: "outer navigation-menu positioner did not open",
    };
  }
  if (!nestedTriggerFound) {
    return {
      probe: "nested-submenu-hover",
      slug,
      ok: false,
      reason: "nested submenu trigger not found inside outer viewport",
    };
  }
  if (!nestedOpened) {
    return {
      probe: "nested-submenu-hover",
      slug,
      ok: false,
      reason: "nested submenu positioner did not open on hover",
    };
  }

  const reasons = [];
  if (!nestedOffsetParentOutsideOuterViewport) {
    reasons.push("nested Positioner offsetParent is inside outer Viewport (pre-teleport or non-portaled)");
  }
  if (!nestedPositionerOutsideOuterPositioner) {
    reasons.push("nested Positioner is still inside outer Positioner DOM subtree");
  }
  const cR = Number(contentRight);
  const vR = Number(viewportRight);
  const rightOverflowPx =
    Number.isFinite(cR) && Number.isFinite(vR) ? Number((cR - vR).toFixed(2)) : NaN;
  if (!Number.isFinite(rightOverflowPx)) {
    reasons.push("missing nested content/viewport right bounds");
  } else if (rightOverflowPx > 1) {
    reasons.push(`nested content right edge clipped by ${rightOverflowPx}px (> 1px)`);
  }

  const w150 = Number(widthAt150ms);
  const w500 = Number(widthAt500ms);
  const widthSnapDeltaPx =
    Number.isFinite(w150) && Number.isFinite(w500) ? Number(Math.abs(w150 - w500).toFixed(2)) : NaN;
  if (!Number.isFinite(widthSnapDeltaPx)) {
    reasons.push("missing nested popup width samples at 150ms and 500ms");
  } else if (widthSnapDeltaPx > 1) {
    reasons.push(`nested popup width snapped by ${widthSnapDeltaPx}px between 150ms and 500ms (> 1px)`);
  }

  if (!bothOpenAfterPointerTransit) {
    reasons.push("outer or nested Positioner closed after moving real pointer into nested Positioner (300ms wait)");
  }
  if (!bothClosedAfterBlankLeave) {
    reasons.push("outer or nested Positioner remained open after moving real pointer to blank space (300ms wait)");
  }

  const ok = reasons.length === 0;
  return {
    probe: "nested-submenu-hover",
    slug,
    ok,
    nestedOffsetParentOutsideOuterViewport: Boolean(nestedOffsetParentOutsideOuterViewport),
    nestedPositionerOutsideOuterPositioner: Boolean(nestedPositionerOutsideOuterPositioner),
    rightOverflowPx,
    widthSnapDeltaPx,
    bothOpenAfterPointerTransit: Boolean(bothOpenAfterPointerTransit),
    bothClosedAfterBlankLeave: Boolean(bothClosedAfterBlankLeave),
    reason: ok
      ? "nested submenu teleported cleanly, zero right clipping/snap, real-pointer transit stayed open, and blank leave closed both"
      : reasons.join("; "),
  };
}

export function evaluateCheckboxInteraction({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  checks = {},
} = {}) {
  if (skipped) {
    return { probe: "checkbox-interaction", slug, skipped: true, ok: true, reason: reason || "skipped" };
  }
  if (!found) {
    return { probe: "checkbox-interaction", slug, ok: false, reason: "checkbox control not found" };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: "checkbox-interaction",
    slug,
    ok,
    checks,
    reason: ok ? "all checkbox interaction invariants passed" : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

export function evaluateRadioGroupInteraction({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  checks = {},
} = {}) {
  if (skipped) {
    return { probe: "radio-group-interaction", slug, skipped: true, ok: true, reason: reason || "skipped" };
  }
  if (!found) {
    return { probe: "radio-group-interaction", slug, ok: false, reason: "radiogroup not found" };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: "radio-group-interaction",
    slug,
    ok,
    checks,
    reason: ok ? "all radio-group interaction invariants passed" : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

export function evaluateSwitchInteraction({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  checks = {},
} = {}) {
  if (skipped) {
    return { probe: "switch-interaction", slug, skipped: true, ok: true, reason: reason || "skipped" };
  }
  if (!found) {
    return { probe: "switch-interaction", slug, ok: false, reason: "switch control not found" };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: "switch-interaction",
    slug,
    ok,
    checks,
    reason: ok ? "all switch interaction invariants passed" : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

export function evaluateToggleInteraction({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  checks = {},
} = {}) {
  if (skipped) {
    return { probe: "toggle-interaction", slug, skipped: true, ok: true, reason: reason || "skipped" };
  }
  if (!found) {
    return { probe: "toggle-interaction", slug, ok: false, reason: "toggle button not found" };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: "toggle-interaction",
    slug,
    ok,
    checks,
    reason: ok ? "all toggle interaction invariants passed" : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

export function evaluateToggleGroupInteraction({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  checks = {},
} = {}) {
  if (skipped) {
    return { probe: "toggle-group-interaction", slug, skipped: true, ok: true, reason: reason || "skipped" };
  }
  if (!found) {
    return { probe: "toggle-group-interaction", slug, ok: false, reason: "toggle-group not found" };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: "toggle-group-interaction",
    slug,
    ok,
    checks,
    reason: ok ? "all toggle-group interaction invariants passed" : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

export function evaluateFieldInteraction({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  checks = {},
} = {}) {
  if (skipped) {
    return { probe: "field-interaction", slug, skipped: true, ok: true, reason: reason || "skipped" };
  }
  if (!found) {
    return { probe: "field-interaction", slug, ok: false, reason: "field control not found" };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: "field-interaction",
    slug,
    ok,
    checks,
    reason: ok ? "all field interaction invariants passed" : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

export function evaluateLabelInteraction({
  slug = "",
  skipped = false,
  reason = "",
  found = false,
  checks = {},
} = {}) {
  if (skipped) {
    return { probe: "label-interaction", slug, skipped: true, ok: true, reason: reason || "skipped" };
  }
  if (!found) {
    return { probe: "label-interaction", slug, ok: false, reason: "label element not found" };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: "label-interaction",
    slug,
    ok,
    checks,
    reason: ok ? "all label interaction invariants passed" : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

function evaluateStandardChecksProbe(probeName, label, sample) {
  const { slug = "", skipped = false, reason = "", found = false, checks = {} } = sample || {};
  if (skipped) {
    return {
      probe: probeName,
      slug,
      skipped: true,
      ok: true,
      reason: reason || `no ${label} elements found`,
    };
  }
  if (!found) {
    return {
      probe: probeName,
      slug,
      ok: false,
      checks,
      reason: `${label} elements not found`,
    };
  }
  const failed = Object.entries(checks || {})
    .filter(([, pass]) => !pass)
    .map(([key]) => key);
  const ok = failed.length === 0 && Object.keys(checks || {}).length > 0;
  return {
    probe: probeName,
    slug,
    ok,
    checks,
    reason: ok ? `all ${label} interaction invariants passed` : `failed checks: ${failed.join(", ") || "none"}`,
  };
}

export function evaluateSliderInteraction(sample) {
  return evaluateStandardChecksProbe("slider-interaction", "slider", sample);
}

export function evaluateOtpFieldInteraction(sample) {
  return evaluateStandardChecksProbe("otp-field-interaction", "otp-field", sample);
}

export function evaluateMeterInteraction(sample) {
  return evaluateStandardChecksProbe("meter-interaction", "meter", sample);
}

export function evaluateProgressInteraction(sample) {
  return evaluateStandardChecksProbe("progress-interaction", "progress", sample);
}

export function evaluateAvatarInteraction(sample) {
  return evaluateStandardChecksProbe("avatar-interaction", "avatar", sample);
}

export function evaluateSeparatorInteraction(sample) {
  return evaluateStandardChecksProbe("separator-interaction", "separator", sample);
}

export function evaluateCommandInteraction(sample) {
  return evaluateStandardChecksProbe("command-interaction", "command", sample);
}

export function evaluateCarouselInteraction(sample) {
  return evaluateStandardChecksProbe("carousel-interaction", "carousel", sample);
}

export function evaluatePaginationInteraction(sample) {
  return evaluateStandardChecksProbe("pagination-interaction", "pagination", sample);
}

export function evaluateRatingGroupInteraction(sample) {
  return evaluateStandardChecksProbe("rating-group-interaction", "rating-group", sample);
}

export function evaluateResizableInteraction(sample) {
  return evaluateStandardChecksProbe("resizable-interaction", "resizable", sample);
}

export function evaluateAccessibleIconInteraction(sample) {
  return evaluateStandardChecksProbe("accessible-icon-interaction", "accessible-icon", sample);
}

export function evaluateAspectRatioInteraction(sample) {
  return evaluateStandardChecksProbe("aspect-ratio-interaction", "aspect-ratio", sample);
}

export function evaluateVisuallyHiddenInteraction(sample) {
  return evaluateStandardChecksProbe("visually-hidden-interaction", "visually-hidden", sample);
}

export function evaluateCalendarInteraction(sample) {
  return evaluateStandardChecksProbe("calendar-interaction", "calendar", sample);
}

export function evaluateRangeCalendarInteraction(sample) {
  return evaluateStandardChecksProbe("range-calendar-interaction", "range-calendar", sample);
}

export function evaluateDateFieldInteraction(sample) {
  return evaluateStandardChecksProbe("date-field-interaction", "date-field", sample);
}

export function evaluateTimeFieldInteraction(sample) {
  return evaluateStandardChecksProbe("time-field-interaction", "time-field", sample);
}

export function evaluateDateRangeFieldInteraction(sample) {
  return evaluateStandardChecksProbe("date-range-field-interaction", "date-range-field", sample);
}

export function evaluateTimeRangeFieldInteraction(sample) {
  return evaluateStandardChecksProbe("time-range-field-interaction", "time-range-field", sample);
}

export function evaluateDatePickerInteraction(sample) {
  return evaluateStandardChecksProbe("date-picker-interaction", "date-picker", sample);
}

export function evaluateDateRangePickerInteraction(sample) {
  return evaluateStandardChecksProbe("date-range-picker-interaction", "date-range-picker", sample);
}

export function evaluateBehavioralProbe(sample) {
  if (!sample || typeof sample !== "object") {
    return {
      probe: "unknown",
      ok: false,
      reason: "invalid behavioral probe payload",
    };
  }
  switch (sample.probe) {
    case "disclosure-settled-close":
      return evaluateDisclosureSettledClose(sample);
    case "multi-trigger-switch":
      return evaluateMultiTriggerSwitch(sample);
    case "focus-return":
      return evaluateFocusReturn(sample);
    case "docs-sticky-toc":
      return evaluateStickyTocProbe(sample);
    case "api-reference-collapsible":
      return evaluateApiReferenceCollapsibleProbe(sample);
    case "codeblock-scroll-anchor":
      return evaluateCodeblockScrollAnchorProbe(sample);
    case "tabs-interaction":
      return evaluateTabsInteraction(sample);
    case "toolbar-interaction":
      return evaluateToolbarInteraction(sample);
    case "hover-gap-bridge":
      return evaluateHoverGapBridge(sample);
    case "hover-click-stick":
      return evaluateHoverClickStick(sample);
    case "preview-card-trigger-click":
      return evaluatePreviewCardTriggerClick(sample);
    case "enabled-control-cursor":
      return evaluateEnabledControlCursor(sample);
    case "nested-submenu-hover":
      return evaluateNestedSubmenuHover(sample);
    case "checkbox-interaction":
      return evaluateCheckboxInteraction(sample);
    case "radio-group-interaction":
      return evaluateRadioGroupInteraction(sample);
    case "switch-interaction":
      return evaluateSwitchInteraction(sample);
    case "toggle-interaction":
      return evaluateToggleInteraction(sample);
    case "toggle-group-interaction":
      return evaluateToggleGroupInteraction(sample);
    case "field-interaction":
      return evaluateFieldInteraction(sample);
    case "label-interaction":
      return evaluateLabelInteraction(sample);
    case "slider-interaction":
      return evaluateSliderInteraction(sample);
    case "otp-field-interaction":
      return evaluateOtpFieldInteraction(sample);
    case "meter-interaction":
      return evaluateMeterInteraction(sample);
    case "progress-interaction":
      return evaluateProgressInteraction(sample);
    case "avatar-interaction":
      return evaluateAvatarInteraction(sample);
    case "separator-interaction":
      return evaluateSeparatorInteraction(sample);
    case "command-interaction":
      return evaluateCommandInteraction(sample);
    case "carousel-interaction":
      return evaluateCarouselInteraction(sample);
    case "pagination-interaction":
      return evaluatePaginationInteraction(sample);
    case "rating-group-interaction":
      return evaluateRatingGroupInteraction(sample);
    case "resizable-interaction":
      return evaluateResizableInteraction(sample);
    case "accessible-icon-interaction":
      return evaluateAccessibleIconInteraction(sample);
    case "aspect-ratio-interaction":
      return evaluateAspectRatioInteraction(sample);
    case "visually-hidden-interaction":
      return evaluateVisuallyHiddenInteraction(sample);
    case "calendar-interaction":
      return evaluateCalendarInteraction(sample);
    case "range-calendar-interaction":
      return evaluateRangeCalendarInteraction(sample);
    case "date-field-interaction":
      return evaluateDateFieldInteraction(sample);
    case "time-field-interaction":
      return evaluateTimeFieldInteraction(sample);
    case "date-range-field-interaction":
      return evaluateDateRangeFieldInteraction(sample);
    case "time-range-field-interaction":
      return evaluateTimeRangeFieldInteraction(sample);
    case "date-picker-interaction":
      return evaluateDatePickerInteraction(sample);
    case "date-range-picker-interaction":
      return evaluateDateRangePickerInteraction(sample);
    default:
      return {
        probe: String(sample.probe || "unknown"),
        slug: sample.slug || "",
        ok: false,
        reason: `unknown behavioral probe: ${sample.probe}`,
      };
  }
}

export function buildGuiDiffArgs({
  baseUrl = DEFAULT_BASE_URL,
  component,
  refUrl,
  target,
  selector,
  trigger,
  action,
  actions = [],
  localActions = [],
  refActions = [],
  captureSelector,
  colorScheme = "light",
  runName,
  filmstrip,
} = {}) {
  const cleanBase = String(baseUrl || DEFAULT_BASE_URL).replace(/\/+$/, "");
  const cleanSelector =
    selector ||
    (isRatingGroupComponent(component)
      ? "[data-slot='preview'], .preview"
      : isWave12DateTimeComponent(component)
        ? "[data-slot='preview'], [class*='Demo'], .rounded-card, .preview"
        : DEFAULT_GUI_DIFF_SELECTOR);
  const cleanRunName = sanitizeRunName(
    runName || `qa-${component || "component"}-${colorScheme || "light"}`,
  );

  const args = [
    "compare",
    "--local",
    `${cleanBase}/docs/components/${component}`,
    "--reference",
    refUrl,
    "--selector",
    cleanSelector,
    "--match-by",
    "heading",
  ];

  if (target) {
    args.push("--target-filter", target);
  }

  const normalizedActions = Array.isArray(actions)
    ? actions.map((a) => String(a || "").trim()).filter(Boolean)
    : [];
  const normalizedLocalActions = Array.isArray(localActions)
    ? localActions.map((a) => String(a || "").trim()).filter(Boolean)
    : [];
  const normalizedRefActions = Array.isArray(refActions)
    ? refActions.map((a) => String(a || "").trim()).filter(Boolean)
    : [];

  let effectiveActions = normalizedActions;
  if (effectiveActions.length === 0 && action) {
    effectiveActions = [String(action).trim()].filter(Boolean);
  }
  let effectiveLocalActions = normalizedLocalActions;
  let effectiveRefActions = normalizedRefActions;
  if (
    effectiveActions.length === 0 &&
    effectiveLocalActions.length === 0 &&
    effectiveRefActions.length === 0 &&
    captureSelector &&
    (!trigger || isNavigationMenuComponent(component))
  ) {
    const defaultLocalActions = resolveDefaultGuiDiffLocalActions(component);
    const defaultRefActions = resolveDefaultGuiDiffRefActions(component);
    if (defaultLocalActions.length > 0 || defaultRefActions.length > 0) {
      effectiveLocalActions = defaultLocalActions;
      effectiveRefActions = defaultRefActions;
    } else {
      const componentDefaults = resolveDefaultGuiDiffActions(component);
      effectiveActions =
        componentDefaults.length > 0 ? componentDefaults : ["click:button"];
    }
  }

  let effectiveTrigger = String(trigger || "").trim();
  if (
    !effectiveTrigger &&
    effectiveActions.length === 0 &&
    effectiveLocalActions.length === 0 &&
    effectiveRefActions.length === 0 &&
    !captureSelector
  ) {
    effectiveTrigger = resolveDefaultGuiDiffTrigger(component);
  }

  for (const act of effectiveActions) {
    args.push("--action", act);
  }
  for (const act of effectiveLocalActions) {
    args.push("--local-action", act);
  }
  for (const act of effectiveRefActions) {
    args.push("--ref-action", act);
  }
  if (effectiveTrigger) {
    args.push("--trigger", effectiveTrigger);
  }
  if (captureSelector) {
    args.push("--capture-selector", captureSelector);
  }
  const suppressDefaultFilmstrip =
    (isScrollAreaComponent(component) ||
      isToolbarComponent(component) ||
      isCheckboxComponent(component) ||
      isRadioGroupComponent(component) ||
      isToggleComponent(component) ||
      isToggleGroupComponent(component) ||
      isFieldComponent(component) ||
      isLabelComponent(component) ||
      isSliderComponent(component) ||
      isOtpFieldComponent(component) ||
      isMeterComponent(component) ||
      isProgressComponent(component) ||
      isAvatarComponent(component) ||
      isSeparatorComponent(component) ||
      isCommandComponent(component) ||
      isCarouselComponent(component) ||
      isPaginationComponent(component) ||
      isRatingGroupComponent(component) ||
      isResizableComponent(component) ||
      isAccessibleIconComponent(component) ||
      isAspectRatioComponent(component) ||
      isVisuallyHiddenComponent(component) ||
      isInlineDateTimeComponent(component)) &&
    !effectiveTrigger &&
    effectiveActions.length === 0 &&
    effectiveLocalActions.length === 0 &&
    effectiveRefActions.length === 0;
  const effectiveFilmstrip =
    filmstrip !== undefined
      ? filmstrip
      : suppressDefaultFilmstrip
        ? ""
        : DEFAULT_FILMSTRIP;
  if (effectiveFilmstrip) {
    args.push("--filmstrip", String(effectiveFilmstrip));
  }

  args.push("--color-scheme", colorScheme || "light");
  args.push("--run-name", cleanRunName);

  return args;
}

const RESULT_MARKER = "__QA_STORIES_RESULT__:";

export function buildBrowserScript(opts) {
  const configJson = JSON.stringify({
    component: opts.component,
    baseUrl: opts.baseUrl,
    outDir: path.resolve(opts.outDir),
    modes: opts.modes,
    stories: opts.stories,
    themes: opts.themes,
  });

  return `
const cfg = ${configJson};
const out = {
  discoveredStories: [],
  raf: [],
  overlap: [],
  occlusion: [],
  screenshots: [],
  behavioral: [],
  errors: [],
};

let task = null;
try {
  task = await createTaskSpace("qa-stories-" + cfg.component + "-" + Date.now());
  const page = task.page("p1");
  const waitForHydrated = async (minWaitSec = 0.6, maxWaitMs = 8000) => {
    const start = Date.now();
    while (Date.now() - start < maxWaitMs) {
      const hydrated = await page
        .evaluate(() => document.querySelectorAll("[data-dioxus-id]").length > 1)
        .catch(() => false);
      if (hydrated) break;
      await wait(0.15);
    }
    await wait(minWaitSec);
  };
  const docsUrl = cfg.baseUrl + "/docs/components/" + cfg.component;
  await page.goto(docsUrl);
  await waitForHydrated(0.6);

  if (cfg.stories.length > 0) {
    out.discoveredStories = cfg.stories.slice();
  } else {
    out.discoveredStories = await page.evaluate((comp) => {
      const slugs = new Set();
      for (const a of document.querySelectorAll('a[href*="/storybooxus/"]')) {
        const href = a.getAttribute("href") || "";
        const m = href.match(/\\/storybooxus\\/([^/?#]+)/);
        if (m && m[1]) {
          if (m[1] === comp || m[1].startsWith(comp + "-")) {
            slugs.add(m[1]);
          }
        }
      }
      return Array.from(slugs);
    }, cfg.component);
  }

  const needScreenshots = cfg.modes.includes("screenshots");
  if (needScreenshots) {
    for (const theme of cfg.themes) {
      await page.cdp("Emulation.setEmulatedMedia", {
        features: [{ name: "prefers-color-scheme", value: theme }],
      });
      await page.evaluate((t) => {
        document.documentElement.classList.toggle("dark", t === "dark");
        document.documentElement.setAttribute("data-theme", t);
        // Trigger a compositor paint commit even when the page is static/backgrounded.
        window.scrollTo(0, 1);
        window.scrollTo(0, 0);
      }, theme);
      await wait(0.4);
      try {
        await page.cdp("Page.bringToFront");
      } catch {
        // Ignore if CDP target refuses bringToFront in headless mode.
      }
      const filePath = cfg.outDir + "/" + cfg.component + "_docs_" + theme + ".png";
      await page.screenshot({ path: filePath });
      out.screenshots.push({ theme, path: filePath });
    }
    await page.cdp("Emulation.setEmulatedMedia", {
      features: [{ name: "prefers-color-scheme", value: "light" }],
    });
    await page.evaluate(() => {
      document.documentElement.classList.remove("dark");
      document.documentElement.setAttribute("data-theme", "light");
    });
  }

  const isInlineWave12Occlusion =
    cfg.component === "calendar" ||
    cfg.component === "range-calendar" ||
    cfg.component === "date-field" ||
    cfg.component === "time-field" ||
    cfg.component === "date-range-field" ||
    cfg.component === "time-range-field";
  if (cfg.modes.includes("occlusion") && cfg.component !== "context-menu" && !isInlineWave12Occlusion) {
    await page.goto(docsUrl);
    await waitForHydrated(0.6);
    const scopedResult = await page.evaluate(async (comp) => {
      const isHoverOverlay = comp === "preview-card" || comp === "tooltip";
      const overlaySel = comp === "command"
        ? ${JSON.stringify(DIALOG_OVERLAY_SELECTOR)}
        : comp === "combobox"
          ? ${JSON.stringify(COMBOBOX_OVERLAY_SELECTOR)}
          : comp === "navigation-menu"
            ? ${JSON.stringify(NAVIGATION_MENU_OVERLAY_SELECTOR)}
            : comp === "date-picker"
              ? ${JSON.stringify(DATE_PICKER_OVERLAY_SELECTOR)}
              : comp === "date-range-picker"
                ? ${JSON.stringify(DATE_RANGE_PICKER_OVERLAY_SELECTOR)}
                : ${JSON.stringify(GENERIC_OVERLAY_SELECTOR)};
      const triggerSel = isHoverOverlay
        ? ${JSON.stringify(HOVER_TRIGGER_SELECTOR)}
        : comp === "menubar"
          ? ${JSON.stringify(MENUBAR_TRIGGER_SELECTOR)}
          : comp === "navigation-menu"
            ? ${JSON.stringify(NAVIGATION_MENU_TRIGGER_SELECTOR)}
            : comp === "select" || comp === "toolbar"
              ? ${JSON.stringify(SELECT_TRIGGER_SELECTOR)}
              : comp === "combobox"
                ? ${JSON.stringify(COMBOBOX_TRIGGER_SELECTOR)}
                : comp === "date-picker" || comp === "date-range-picker"
                  ? ${JSON.stringify(DATE_PICKER_TRIGGER_SELECTOR)}
                  : "button";
      const containers = Array.from(
        document.querySelectorAll("[data-slot='preview'], [data-active], [class*='Demo'], .rounded-card")
      );
      const findings = [];
      const seenTriggers = new Set();
      for (const container of containers) {
        const trigger = container.querySelector(triggerSel);
        if (!trigger || seenTriggers.has(trigger)) continue;
        seenTriggers.add(trigger);
        const primaryEl =
          Array.from(container.querySelectorAll("[data-slot='header'], h1, h2, h3, header"))
            .find((el) => !el.closest(overlaySel)) || trigger;
        const primaryRect = primaryEl.getBoundingClientRect();
        let overlay = null;
        if (isHoverOverlay) {
          trigger.dispatchEvent(
            new PointerEvent("pointerenter", { bubbles: true, pointerType: "mouse" })
          );
          const deadline = Date.now() + 1200;
          while (Date.now() < deadline) {
            overlay = container.querySelector(overlaySel) || document.querySelector(overlaySel);
            if (overlay) break;
            await new Promise((r) => setTimeout(r, 50));
          }
        } else {
          trigger.click();
          await new Promise((r) => setTimeout(r, 350));
          overlay = container.querySelector(overlaySel);
          if (!overlay && comp === "combobox") { overlay = document.querySelector(overlaySel); }
          if (!overlay && comp === "navigation-menu") { overlay = document.querySelector(overlaySel); }
          if (!overlay && comp === "toolbar") { overlay = document.querySelector("[role='listbox']"); }
          if (!overlay && (comp === "date-picker" || comp === "date-range-picker")) {
            overlay = document.querySelector(overlaySel);
          }
        }
        if (overlay) {
          const isItemAlignedOverlay = Boolean(overlay.closest("[data-side='none']"));
          const oRect = overlay.getBoundingClientRect();
          if (!isItemAlignedOverlay && oRect.width > 0 && oRect.height > 0) {
            findings.push({
              label: (trigger.textContent || "").trim().slice(0, 60) || "scoped-demo",
              primaryRect: {
                left: primaryRect.left,
                top: primaryRect.top,
                right: primaryRect.right,
                bottom: primaryRect.bottom,
              },
              overlayRect: {
                left: oRect.left,
                top: oRect.top,
                right: oRect.right,
                bottom: oRect.bottom,
              },
            });
          }
          if (isHoverOverlay) {
            trigger.dispatchEvent(
              new PointerEvent("pointerleave", { bubbles: true, pointerType: "mouse" })
            );
          }
          document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
          const closeDeadline = Date.now() + 900;
          while (Date.now() < closeDeadline) {
            if (!overlay.isConnected || overlay.getBoundingClientRect().width === 0) break;
            await new Promise((r) => setTimeout(r, 40));
          }
        }
      }
      return findings;
    }, cfg.component);
    out.occlusion = scopedResult;
  }

  const needRaf = cfg.modes.includes("raf");
  const needOverlap = cfg.modes.includes("overlap");

  const cleanupToasts = async (slug) => {
    const remainingAfterClose = await page.evaluate(() => {
      for (const btn of document.querySelectorAll("[data-close-button]")) {
        btn.click();
      }
      const dialogs = document.querySelectorAll("[role='dialog'], [role='alertdialog']");
      if (dialogs.length > 0) {
        const focusTarget = document.querySelector("[role='region']") || dialogs[0];
        if (focusTarget && typeof focusTarget.focus === "function") {
          focusTarget.focus();
        }
      }
      return dialogs.length;
    });
    if (remainingAfterClose > 0) {
      await page.keyboard.press("Escape");
    }
    await page.evaluate(async (s) => {
      const dialogSel = "[role='dialog'], [role='alertdialog']";
      const deadline = Date.now() + 1500;
      while (Date.now() < deadline) {
        if (document.querySelectorAll(dialogSel).length === 0) break;
        await new Promise((r) => setTimeout(r, 50));
      }
      if (s === "toast-anchored") {
        const btnDeadline = Date.now() + 2000;
        while (Date.now() < btnDeadline) {
          const btn = document.querySelector("main button, [data-slot='preview'] button, button");
          if (!btn || !btn.disabled) break;
          await new Promise((r) => setTimeout(r, 50));
        }
      }
    }, slug);
  };

  if (needRaf || needOverlap) {
    const isToast = cfg.component === "toast";
    for (const slug of out.discoveredStories) {
      const storyUrl = cfg.baseUrl + "/preview/" + slug;
      await page.goto(storyUrl);
      await waitForHydrated(0.6);

      if (needRaf) {
        const isDisclosure =
          cfg.component === "collapsible" || cfg.component === "accordion";
        const runs = [];
        for (let attempt = 1; attempt <= 2; attempt += 1) {
          const frames = await page.evaluate(async ({ comp, slug }) => {
            if (comp === "toast" && (slug === "toast-anchored" || slug === "toast-deduplicate")) {
              return { skipped: true, frames: [] };
            }
            if (
              comp === "slider" ||
              comp === "otp-field" ||
              comp === "meter" ||
              comp === "progress" ||
              comp === "avatar" ||
              comp === "separator" ||
              comp === "carousel" ||
              comp === "pagination" ||
              comp === "rating-group" ||
              comp === "resizable" ||
              comp === "accessible-icon" ||
              comp === "aspect-ratio" ||
              comp === "visually-hidden" ||
              comp === "calendar" ||
              comp === "range-calendar" ||
              comp === "date-field" ||
              comp === "time-field" ||
              comp === "date-range-field" ||
              comp === "time-range-field" ||
              (comp === "command" && slug !== "command-dialog")
            ) {
              return { skipped: true, frames: [] };
            }
            const dialogSel = "[role='dialog'], [role='alertdialog']";
            const isDialogTarget =
              comp === "dialog" ||
              comp === "alert-dialog" ||
              slug === "command-dialog" ||
              slug.endsWith("-open-from-menu");
            const isHoverOverlay =
              comp === "preview-card" ||
              comp === "tooltip" ||
              slug === "menu-open-on-hover";
            const isDisclosureComp = comp === "collapsible" || comp === "accordion";
            const isTabsComp = comp === "tabs";
            const isToolbarComp = comp === "toolbar";
            const isContextMenu = comp === "context-menu";
            if (isToolbarComp && slug !== "toolbar") {
              return { skipped: true, frames: [] };
            }
            const overlaySel = isDialogTarget
              ? dialogSel
              : isToolbarComp
                ? "[role='listbox']"
                : comp === "combobox"
                ? ${JSON.stringify(COMBOBOX_OVERLAY_SELECTOR)}
                : comp === "navigation-menu"
                  ? ${JSON.stringify(NAVIGATION_MENU_OVERLAY_SELECTOR)}
                  : comp === "date-picker"
                    ? ${JSON.stringify(DATE_PICKER_OVERLAY_SELECTOR)}
                    : comp === "date-range-picker"
                      ? ${JSON.stringify(DATE_RANGE_PICKER_OVERLAY_SELECTOR)}
                      : ${JSON.stringify(GENERIC_OVERLAY_SELECTOR)};
            const trigger =
              isTabsComp
                ? document.querySelectorAll("[role='tab']")[1] || null
                : isContextMenu
                ? document.querySelector(${JSON.stringify(CONTEXT_MENU_TRIGGER_SELECTOR)})
                : comp === "date-picker" || comp === "date-range-picker"
                  ? document.querySelector(${JSON.stringify(DATE_PICKER_TRIGGER_SELECTOR)}) ||
                    document.querySelector("main button, [data-slot='preview'] button, button")
                  : comp === "menubar"
                  ? document.querySelector(${JSON.stringify(MENUBAR_TRIGGER_SELECTOR)}) ||
                    document.querySelector("main button, [data-slot='preview'] button, button")
                  : comp === "navigation-menu"
                    ? document.querySelector(${JSON.stringify(NAVIGATION_MENU_TRIGGER_SELECTOR)}) ||
                      document.querySelector("main button, [data-slot='preview'] button, button")
                    : comp === "menu"
                    ? document.querySelector(${JSON.stringify(MENU_TRIGGER_SELECTOR)}) ||
                      document.querySelector("main button, [data-slot='preview'] button, button")
                    : comp === "select" || isToolbarComp
                      ? document.querySelector(${JSON.stringify(SELECT_TRIGGER_SELECTOR)}) ||
                        document.querySelector("main button, [data-slot='preview'] button, button")
                      : comp === "combobox"
                        ? document.querySelector(${JSON.stringify(COMBOBOX_TRIGGER_SELECTOR)}) ||
                          document.querySelector("main button, [data-slot='preview'] button, button")
                        : isHoverOverlay
                          ? document.querySelector(${JSON.stringify(HOVER_TRIGGER_SELECTOR)})
                          : document.querySelector("main button, [data-slot='preview'] button, button");
            if (!trigger) return { skipped: true, frames: [] };

            const resolveTargetEl = () => {
              if (isTabsComp) {
                return document.querySelector("[role='tablist'] [role='presentation']");
              }
              if (isDisclosureComp) {
                const ctrlId = trigger.getAttribute("aria-controls");
                return ctrlId ? document.getElementById(ctrlId) : null;
              }
              return document.querySelector(overlaySel);
            };

            const pickMenuItem = () => {
              const items = Array.from(document.querySelectorAll("[role='menuitem']")).filter(
                (el) =>
                  !el.disabled &&
                  el.getAttribute("aria-disabled") !== "true" &&
                  !el.hasAttribute("data-disabled")
              );
              if (items.length === 0) return null;
              return (
                items.find((el) =>
                  /delete|open|dialog|account|discard/i.test((el.textContent || "").trim())
                ) || items[items.length - 1]
              );
            };

            const collectFrames = () =>
              new Promise((resolve) => {
                const collected = [];
                let count = 0;
                function step() {
                  const el = resolveTargetEl();
                  if (el) {
                    const r = el.getBoundingClientRect();
                    collected.push({
                      f: count,
                      top: Number(r.top.toFixed(2)),
                      left: Number(r.left.toFixed(2)),
                      height: Number(r.height.toFixed(2)),
                      starting: el.hasAttribute("data-starting-style"),
                    });
                  }
                  count += 1;
                  if (count < 30) {
                    requestAnimationFrame(step);
                  } else {
                    resolve(collected);
                  }
                }
                requestAnimationFrame(step);
              });

            if (isHoverOverlay) {
              trigger.dispatchEvent(
                new PointerEvent("pointerenter", { bubbles: true, pointerType: "mouse" })
              );
              const deadline = Date.now() + 1200;
              while (Date.now() < deadline && !document.querySelector(overlaySel)) {
                await new Promise((r) => setTimeout(r, 50));
              }
              const collected = await collectFrames();
              trigger.dispatchEvent(
                new PointerEvent("pointerleave", { bubbles: true, pointerType: "mouse" })
              );
              return { skipped: false, frames: collected };
            }

            if (isContextMenu) {
              const r = trigger.getBoundingClientRect();
              trigger.dispatchEvent(
                new MouseEvent("contextmenu", {
                  bubbles: true,
                  cancelable: true,
                  button: 2,
                  buttons: 2,
                  clientX: r.left + r.width / 2,
                  clientY: r.top + r.height / 2,
                })
              );
              const collected = await collectFrames();
              return { skipped: false, frames: collected };
            }

            if (isDialogTarget && slug.endsWith("-open-from-menu")) {
              trigger.click();
              await new Promise((r) => setTimeout(r, 250));
              if (!document.querySelector(dialogSel) && document.querySelector("[role='menu']")) {
                const menuItem = pickMenuItem();
                if (!menuItem) return { skipped: true, frames: [] };
                menuItem.click();
              }
              const collected = await collectFrames();
              return { skipped: false, frames: collected };
            }

            trigger.click();
            let collected = await collectFrames();
            if (
              isDialogTarget &&
              collected.length === 0 &&
              !document.querySelector(dialogSel) &&
              document.querySelector("[role='menu']")
            ) {
              const menuItem = pickMenuItem();
              if (!menuItem) return { skipped: true, frames: [] };
              menuItem.click();
              collected = await collectFrames();
            }
            return { skipped: false, frames: collected };
          }, { comp: cfg.component, slug });
          runs.push({ attempt, ...frames });
          if (isToast) {
            await cleanupToasts(slug);
          } else if (cfg.component === "tabs") {
            await page.evaluate(() => {
              const t0 = document.querySelectorAll("[role='tab']")[0];
              if (t0) t0.click();
            });
            await wait(0.45);
          } else if (isDisclosure) {
            await page.evaluate(() => {
              const t = document.querySelector("main button, [data-slot='preview'] button, button");
              if (t) t.click();
            });
            await wait(0.5);
          } else {
            await page.keyboard.press("Escape");
            await wait(0.5);
          }
        }
        out.raf.push({ slug, runs });
      }

      if (needOverlap) {
        if (isToast) {
          await cleanupToasts(slug);
        }
        const isDisclosure =
          cfg.component === "collapsible" || cfg.component === "accordion";
        const isScrollArea = cfg.component === "scroll-area";
        const snapshot = await page.evaluate(async ({ comp, slug }) => {
          const dialogSel = "[role='dialog'], [role='alertdialog']";
          const isDialogTarget =
            comp === "dialog" ||
            comp === "alert-dialog" ||
            slug === "command-dialog" ||
            slug.endsWith("-open-from-menu");
          const isInlineWave11 =
            comp === "carousel" ||
            comp === "pagination" ||
            comp === "rating-group" ||
            comp === "resizable" ||
            comp === "accessible-icon" ||
            comp === "aspect-ratio" ||
            comp === "visually-hidden" ||
            (comp === "command" && slug !== "command-dialog");
          const isInlineWave12 =
            comp === "calendar" ||
            comp === "range-calendar" ||
            comp === "date-field" ||
            comp === "time-field" ||
            comp === "date-range-field" ||
            comp === "time-range-field";
          const isHoverOverlay =
            comp === "preview-card" ||
            comp === "tooltip" ||
            slug === "menu-open-on-hover";
          const isDisclosureComp = comp === "collapsible" || comp === "accordion";
          const isTabsComp = comp === "tabs";
          const isToolbarComp = comp === "toolbar";
          const isScrollAreaComp = comp === "scroll-area";
          const isContextMenu = comp === "context-menu";
          const overlaySel = isDialogTarget
            ? dialogSel
            : isToolbarComp
              ? "[role='listbox']"
              : comp === "combobox"
                ? ${JSON.stringify(COMBOBOX_OVERLAY_SELECTOR)}
                : comp === "navigation-menu"
                  ? ${JSON.stringify(NAVIGATION_MENU_OVERLAY_SELECTOR)}
                  : comp === "date-picker"
                    ? ${JSON.stringify(DATE_PICKER_OVERLAY_SELECTOR)}
                    : comp === "date-range-picker"
                      ? ${JSON.stringify(DATE_RANGE_PICKER_OVERLAY_SELECTOR)}
                      : ${JSON.stringify(GENERIC_OVERLAY_SELECTOR)};
          const trigger = isScrollAreaComp || isInlineWave11 || isInlineWave12 || (isToolbarComp && slug !== "toolbar")
            ? null
            : isTabsComp
              ? document.querySelectorAll("[role='tab']")[1] || null
              : isToolbarComp
                ? document.querySelector(${JSON.stringify(SELECT_TRIGGER_SELECTOR)})
                : isContextMenu
              ? document.querySelector(${JSON.stringify(CONTEXT_MENU_TRIGGER_SELECTOR)})
              : comp === "date-picker" || comp === "date-range-picker"
                ? document.querySelector(${JSON.stringify(DATE_PICKER_TRIGGER_SELECTOR)}) ||
                  document.querySelector("main button, [data-slot='preview'] button, button")
                : comp === "menubar"
                ? document.querySelector(${JSON.stringify(MENUBAR_TRIGGER_SELECTOR)}) ||
                  document.querySelector("main button, [data-slot='preview'] button, button")
                : comp === "navigation-menu"
                  ? document.querySelector(${JSON.stringify(NAVIGATION_MENU_TRIGGER_SELECTOR)}) ||
                    document.querySelector("main button, [data-slot='preview'] button, button")
                  : comp === "menu"
                  ? document.querySelector(${JSON.stringify(MENU_TRIGGER_SELECTOR)}) ||
                    document.querySelector("main button, [data-slot='preview'] button, button")
                  : comp === "select"
                    ? document.querySelector(${JSON.stringify(SELECT_TRIGGER_SELECTOR)}) ||
                      document.querySelector("main button, [data-slot='preview'] button, button")
                    : comp === "combobox"
                      ? document.querySelector(${JSON.stringify(COMBOBOX_TRIGGER_SELECTOR)}) ||
                        document.querySelector("main button, [data-slot='preview'] button, button")
                      : isHoverOverlay
                        ? document.querySelector(${JSON.stringify(HOVER_TRIGGER_SELECTOR)})
                        : document.querySelector("main button, [data-slot='preview'] button, button");
          if (trigger) {
            if (isHoverOverlay) {
              trigger.dispatchEvent(
                new PointerEvent("pointerenter", { bubbles: true, pointerType: "mouse" })
              );
              const deadline = Date.now() + 1200;
              while (Date.now() < deadline && !document.querySelector(overlaySel)) {
                await new Promise((r) => setTimeout(r, 50));
              }
            } else if (isContextMenu) {
              const r = trigger.getBoundingClientRect();
              trigger.dispatchEvent(
                new MouseEvent("contextmenu", {
                  bubbles: true,
                  cancelable: true,
                  button: 2,
                  buttons: 2,
                  clientX: r.left + r.width / 2,
                  clientY: r.top + r.height / 2,
                })
              );
              await new Promise((r) => setTimeout(r, 400));
            } else {
              trigger.click();
              await new Promise((r) => setTimeout(r, isTabsComp ? 450 : 400));
            }
          }
          if (
            isDialogTarget &&
            !document.querySelector(dialogSel) &&
            document.querySelector("[role='menu']")
          ) {
            const items = Array.from(document.querySelectorAll("[role='menuitem']")).filter(
              (el) =>
                !el.disabled &&
                el.getAttribute("aria-disabled") !== "true" &&
                !el.hasAttribute("data-disabled")
            );
            const menuItem =
              items.find((el) =>
                /delete|open|dialog|account|discard/i.test((el.textContent || "").trim())
              ) || items[items.length - 1];
            if (menuItem) {
              menuItem.click();
              await new Promise((r) => setTimeout(r, 400));
            }
          }
          const overlay = isScrollAreaComp
            ? document.querySelector("[data-monoxus-scroll-area-root]") ||
              document.querySelector("[data-story-stage]") ||
              document.body
            : isTabsComp || (isToolbarComp && slug !== "toolbar")
              ? document.querySelector("[data-story-stage]") ||
                document.querySelector("[role='tablist']")?.parentElement ||
                document.body
              : isDisclosureComp
              ? document.querySelector("[data-story-stage]") ||
                trigger?.closest("[data-orientation], [data-state]") ||
                document.body
              : document.querySelector(overlaySel);
          if (!overlay) return { mounted: false, controls: [], texts: [] };

          let scrollProbe = null;
          if (isScrollAreaComp) {
            const viewport = document.querySelector("[data-monoxus-scroll-area-viewport]");
            const thumb =
              document.querySelector(
                "[data-monoxus-scroll-area-scrollbar][data-orientation='vertical'] [data-monoxus-scroll-area-thumb]"
              ) || document.querySelector("[data-monoxus-scroll-area-thumb]");
            if (!viewport) {
              scrollProbe = { ok: false, reason: "missing [data-monoxus-scroll-area-viewport]" };
            } else {
              const initialThumbTransform = thumb ? thumb.style.transform || "" : "";
              const scrollableY = viewport.scrollHeight > viewport.clientHeight;
              viewport.scrollTop = 60;
              viewport.dispatchEvent(new Event("scroll", { bubbles: true }));
              await new Promise((r) => setTimeout(r, 120));
              const hasOverflowY = viewport.hasAttribute("data-has-overflow-y");
              const overflowYStart = viewport.hasAttribute("data-overflow-y-start");
              const overflowYStartRaw = viewport.style.getPropertyValue("--scroll-area-overflow-y-start");
              const overflowYStartPx = parseFloat(overflowYStartRaw);
              const afterThumbTransform = thumb ? thumb.style.transform || "" : "";
              const t3dMatch = afterThumbTransform.match(/translate3d\\(\\s*([^,]+),\\s*([^,]+),/);
              const thumbY = t3dMatch ? parseFloat(t3dMatch[2]) : 0;
              const thumbMoved = Number.isFinite(thumbY) && Math.abs(thumbY) > 0;
              viewport.scrollTop = 0;
              viewport.dispatchEvent(new Event("scroll", { bubbles: true }));
              await new Promise((r) => setTimeout(r, 60));
              const ok =
                scrollableY &&
                hasOverflowY &&
                overflowYStart &&
                Number.isFinite(overflowYStartPx) &&
                overflowYStartPx > 0 &&
                thumbMoved;
              scrollProbe = {
                ok,
                scrollableY,
                hasOverflowY,
                overflowYStart,
                overflowYStartPx: Number.isFinite(overflowYStartPx) ? overflowYStartPx : null,
                initialThumbTransform,
                afterThumbTransform,
                thumbMoved,
              };
            }
          }

          const controlEls = Array.from(
            overlay.querySelectorAll("button, a[href], [role='button']")
          );
          const textEls = Array.from(
            overlay.querySelectorAll("h1, h2, h3, h4, p, [data-slot*='title'], [data-slot*='description']")
          );
          if (isDisclosureComp && trigger) {
            const ctrlId = trigger.getAttribute("aria-controls");
            const panel = ctrlId ? document.getElementById(ctrlId) : null;
            if (panel) {
              const leafBlocks = Array.from(panel.querySelectorAll("*")).filter((el) => {
                if (el.children.length > 0) return false;
                const txt = (el.textContent || "").trim();
                if (!txt) return false;
                const cs = getComputedStyle(el);
                return cs.display !== "none" && cs.visibility !== "hidden";
              });
              for (const el of leafBlocks) {
                if (!textEls.includes(el)) textEls.push(el);
              }
              if (leafBlocks.length === 0 && (panel.textContent || "").trim()) {
                if (!textEls.includes(panel)) textEls.push(panel);
              }
            }
          }

          const getVisibleRect = (el) => {
            const raw = el.getBoundingClientRect();
            let left = raw.left;
            let top = raw.top;
            let right = raw.right;
            let bottom = raw.bottom;
            let cur = el.parentElement;
            while (cur && cur !== overlay.parentElement) {
              const cs = getComputedStyle(cur);
              if (
                cs.overflowX === "hidden" ||
                cs.overflowX === "clip" ||
                cs.overflowX === "scroll" ||
                cs.overflowX === "auto"
              ) {
                const cr = cur.getBoundingClientRect();
                left = Math.max(left, cr.left);
                right = Math.min(right, cr.right);
              }
              if (
                cs.overflowY === "hidden" ||
                cs.overflowY === "clip" ||
                cs.overflowY === "scroll" ||
                cs.overflowY === "auto"
              ) {
                const cr = cur.getBoundingClientRect();
                top = Math.max(top, cr.top);
                bottom = Math.min(bottom, cr.bottom);
              }
              if (cur === overlay) break;
              cur = cur.parentElement;
            }
            if (right - left <= 0 || bottom - top <= 0) return null;
            return { left, top, right, bottom };
          };

          const controls = controlEls
            .map((el, idx) => {
              const r = getVisibleRect(el);
              if (!r) return null;
              return {
                id: idx,
                label: (el.getAttribute("aria-label") || el.textContent || "button").trim().slice(0, 60),
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
              };
            })
            .filter(Boolean);

          const texts = textEls
            .map((el) => {
              const r = getVisibleRect(el);
              if (!r) return null;
              const isDescendant = controlEls.some((c) => c.contains(el) || el.contains(c));
              return {
                label: (el.textContent || "text").trim().slice(0, 60),
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
                isDescendant,
              };
            })
            .filter(Boolean);

          if (isHoverOverlay && trigger) {
            trigger.dispatchEvent(
              new PointerEvent("pointerleave", { bubbles: true, pointerType: "mouse" })
            );
          }

          return { mounted: true, controls, texts, scrollProbe };
        }, { comp: cfg.component, slug });
        out.overlap.push({ slug, ...snapshot });
        if (isScrollArea) {
          // Inline scrollable container; skip Escape / toggle-close dismissal.
        } else if (isToast) {
          await cleanupToasts(slug);
        } else if (isDisclosure) {
          await page.evaluate(() => {
            const t = document.querySelector("main button, [data-slot='preview'] button, button");
            if (t) t.click();
          });
          await wait(0.3);
        } else {
          await page.keyboard.press("Escape");
          await wait(0.3);
        }
      }
    }
  }

  if (cfg.modes.includes("behavioral")) {
    // Probe 4 & Probe 5: Docs page chrome (Sticky TOC, Collapsible API Reference, Codeblock Scroll-Anchor)
    await page.goto(docsUrl);
    await waitForHydrated(0.6);

    const stickyTocSample = await page.evaluate(async (comp) => {
      const viewportWidth = window.innerWidth;
      if (viewportWidth < 1280) {
        return {
          probe: "docs-sticky-toc",
          slug: comp,
          viewportWidth,
          found: false,
        };
      }
      window.scrollTo({ top: 800, behavior: "instant" });
      await new Promise((r) => setTimeout(r, 150));
      const aside = document.querySelector('aside[aria-label="On this page"]');
      let result;
      if (!aside) {
        result = {
          probe: "docs-sticky-toc",
          slug: comp,
          viewportWidth,
          found: false,
          scrollY: Math.round(window.scrollY),
        };
      } else {
        const cs = getComputedStyle(aside);
        const rect = aside.getBoundingClientRect();
        result = {
          probe: "docs-sticky-toc",
          slug: comp,
          viewportWidth,
          found: true,
          position: cs.position,
          top: Number(rect.top.toFixed(2)),
          scrollY: Math.round(window.scrollY),
        };
      }
      window.scrollTo({ top: 0, behavior: "instant" });
      await new Promise((r) => setTimeout(r, 100));
      return result;
    }, cfg.component);
    out.behavioral.push(stickyTocSample);

    const apiCollapsibleSample =
      cfg.component === "visually-hidden"
        ? {
            probe: "api-reference-collapsible",
            slug: cfg.component,
            skipped: true,
            reason: "component has no non-universal props",
          }
        : await page.evaluate(async (comp) => {
            const apiHeading = document.getElementById("api-reference");
            const allTriggers = Array.from(
              document.querySelectorAll("[data-monoxus-collapsible-trigger]")
            );
            const apiTrigger =
              document.querySelector("#api-reference [data-monoxus-collapsible-trigger]") ||
              (apiHeading
                ? allTriggers.find((el) =>
                    Boolean(apiHeading.compareDocumentPosition(el) & Node.DOCUMENT_POSITION_FOLLOWING)
                  )
                : allTriggers[allTriggers.length - 1]) ||
              null;
            if (!apiTrigger) {
              return {
                probe: "api-reference-collapsible",
                slug: comp,
                found: false,
              };
            }
            const initialExpanded = apiTrigger.getAttribute("aria-expanded");
            apiTrigger.click();
            await new Promise((r) => setTimeout(r, 150));
            const afterOpenExpanded = apiTrigger.getAttribute("aria-expanded");
            apiTrigger.click();
            await new Promise((r) => setTimeout(r, 150));
            const afterCloseExpanded = apiTrigger.getAttribute("aria-expanded");
            return {
              probe: "api-reference-collapsible",
              slug: comp,
              found: true,
              initialExpanded,
              afterOpenExpanded,
              afterCloseExpanded,
            };
          }, cfg.component);
    out.behavioral.push(apiCollapsibleSample);

    const codeblockAnchorSample = await page.evaluate(async (comp) => {
      const expandButtons = Array.from(
        document.querySelectorAll('button[id^="code-toggle-"], button')
      ).filter((b) => /^expand code$/i.test((b.textContent || "").trim()));
      const expandBtn = expandButtons[0] || null;
      if (!expandBtn) {
        return {
          probe: "codeblock-scroll-anchor",
          slug: comp,
          foundExpand: false,
          foundCollapse: false,
        };
      }
      const toggleId = expandBtn.id && expandBtn.id.startsWith("code-toggle-") ? expandBtn.id : "";
      const card = expandBtn.closest(".rounded-card") || expandBtn.parentElement?.parentElement || document;
      expandBtn.click();
      await new Promise((r) => setTimeout(r, 200));
      const findToggle = () =>
        (toggleId ? document.getElementById(toggleId) : null) ||
        Array.from(card.querySelectorAll('button[id^="code-toggle-"], button')).find((b) =>
          /^(collapse|expand) code$/i.test((b.textContent || "").trim())
        ) ||
        null;
      const toggleById = toggleId ? document.getElementById(toggleId) : null;
      const collapseBtn =
        (toggleById && /^collapse code$/i.test((toggleById.textContent || "").trim())
          ? toggleById
          : null) ||
        Array.from(card.querySelectorAll('button[id^="code-toggle-"], button')).find((b) =>
          /^collapse code$/i.test((b.textContent || "").trim())
        ) ||
        null;
      if (!collapseBtn) {
        return {
          probe: "codeblock-scroll-anchor",
          slug: comp,
          foundExpand: true,
          foundCollapse: false,
        };
      }
      const cardBottom =
        card && typeof card.getBoundingClientRect === "function"
          ? card.getBoundingClientRect().bottom
          : null;
      if (typeof cardBottom === "number" && Number.isFinite(cardBottom) && cardBottom > 260) {
        window.scrollBy({ top: cardBottom - 260, behavior: "instant" });
        await new Promise((r) => setTimeout(r, 80));
      } else {
        collapseBtn.scrollIntoView({ block: "center", behavior: "instant" });
        await new Promise((r) => setTimeout(r, 80));
      }
      const midRect = collapseBtn.getBoundingClientRect();
      if (midRect.top > 260) {
        window.scrollBy({ top: midRect.top - 220, behavior: "instant" });
        await new Promise((r) => setTimeout(r, 80));
      }
      const rectTopBefore = Number(collapseBtn.getBoundingClientRect().top.toFixed(2));
      collapseBtn.click();
      await new Promise((r) => setTimeout(r, 150));
      const afterBtn = findToggle();
      const rectTopAfter = afterBtn
        ? Number(afterBtn.getBoundingClientRect().top.toFixed(2))
        : null;
      window.scrollTo({ top: 0, behavior: "instant" });
      await new Promise((r) => setTimeout(r, 80));
      return {
        probe: "codeblock-scroll-anchor",
        slug: comp,
        foundExpand: true,
        foundCollapse: true,
        rectTopBefore,
        rectTopAfter,
      };
    }, cfg.component);
    out.behavioral.push(codeblockAnchorSample);

    // Per-story behavioral probes (Probes 1, 2, 3, Tabs, Toolbar)
    const isDisclosureComp = cfg.component === "collapsible" || cfg.component === "accordion";
    const isTabsComp = cfg.component === "tabs";
    const isToolbarComp = cfg.component === "toolbar";
    const isFocusReturnComp =
      cfg.component === "dialog" ||
      cfg.component === "alert-dialog" ||
      cfg.component === "popover" ||
      cfg.component === "drawer" ||
      cfg.component === "menu" ||
      cfg.component === "menubar" ||
      cfg.component === "navigation-menu" ||
      cfg.component === "select" ||
      cfg.component === "combobox" ||
      cfg.component === "context-menu" ||
      cfg.component === "preview-card" ||
      cfg.component === "toolbar" ||
      cfg.component === "command" ||
      cfg.component === "date-picker" ||
      cfg.component === "date-range-picker";
    const focusMenuCoreSlugs = new Set(${JSON.stringify([...FOCUS_RETURN_MENU_CORE_SLUGS])});
    const focusPopoverCoreSlugs = new Set(${JSON.stringify([...FOCUS_RETURN_POPOVER_CORE_SLUGS])});
    const focusDialogCoreSlugs = new Set(${JSON.stringify([...FOCUS_RETURN_DIALOG_CORE_SLUGS])});
    const focusDrawerCoreSlugs = new Set(${JSON.stringify([...FOCUS_RETURN_DRAWER_CORE_SLUGS])});
    const focusHoverLeaveSlugs = new Set(${JSON.stringify([...FOCUS_RETURN_HOVER_LEAVE_SLUGS])});
    const hoverGapBridgeSlugs = new Set(${JSON.stringify([...HOVER_GAP_BRIDGE_SLUGS])});
    const hoverClickStickSlugs = new Set(${JSON.stringify([...HOVER_CLICK_STICK_SLUGS])});
    const previewCardTriggerClickSlugs = new Set(${JSON.stringify([...PREVIEW_CARD_TRIGGER_CLICK_SLUGS])});
    const nestedSubmenuHoverSlugs = new Set(${JSON.stringify([...NESTED_SUBMENU_HOVER_SLUGS])});
    const resolveFocusScenarios = (component, storySlug) => {
      if (!isFocusReturnComp) return [];
      const s = String(storySlug || "");
      if (s === "menu-controlled-multiple-triggers") {
        return ["programmatic", "modal-inactive-trigger-dismiss"];
      }
      if (s === "popover-controlled-multiple-triggers") {
        return ["programmatic", "trigger-switch-close"];
      }
      if (s.endsWith("-controlled-multiple-triggers")) return ["programmatic"];
      if (s.endsWith("-open-from-menu")) return ["open-from-menu"];
      if (focusHoverLeaveSlugs.has(s)) return ["hover-leave"];
      if (component === "menu" && focusMenuCoreSlugs.has(s)) {
        const scenarios = ["item-click", "trigger-reclick", "outside-click", "escape"];
        if (s === "menu-animating") scenarios.push("trigger-switch-close");
        return scenarios;
      }
      if (component === "menubar" && s === "menubar") {
        return ["item-click", "trigger-reclick", "outside-click", "escape"];
      }
      if (component === "navigation-menu" && s === "navigation-menu") {
        return ["escape", "trigger-reclick", "hover-leave", "outside-click"];
      }
      if (component === "popover" && focusPopoverCoreSlugs.has(s)) {
        const scenarios = ["trigger-reclick", "outside-click", "escape"];
        if (s === "popover-animating") scenarios.push("trigger-switch-close");
        return scenarios;
      }
      if (component === "select" && (s === "select" || s === "select-grouped")) {
        return ["item-click", "outside-click", "escape"];
      }
      if (component === "select" && s === "select-multiple") {
        return ["outside-click", "escape"];
      }
      if (component === "dialog" && focusDialogCoreSlugs.has(s)) {
        return ["close-btn-click", "outside-click", "escape"];
      }
      if (component === "alert-dialog" && s === "alert-dialog") {
        return ["close-btn-click", "escape"];
      }
      if (component === "drawer" && focusDrawerCoreSlugs.has(s)) {
        return ["close-btn-click", "outside-click", "escape"];
      }
      if (component === "combobox" && s === "combobox") {
        return ["item-click", "escape"];
      }
      if (component === "toolbar" && s === "toolbar") {
        return ["item-click", "outside-click", "escape"];
      }
      if (component === "command" && s === "command-dialog") {
        return ["escape", "outside-click"];
      }
      if (component === "date-picker" && s === "date-picker") {
        return ["item-click", "trigger-reclick", "outside-click", "escape"];
      }
      if (component === "date-range-picker" && s === "date-range-picker") {
        return ["trigger-reclick", "outside-click", "escape"];
      }
      return [];
    };

    for (const slug of out.discoveredStories) {
      const needProbe1 = isDisclosureComp;
      const needProbe2 =
        !isDisclosureComp &&
        slug !== "menu-controlled-multiple-triggers" &&
        (slug === "navigation-menu" ||
          slug === "navigation-menu-nested-inline" ||
          slug.endsWith("-animating") ||
          slug.endsWith("-controlled-multiple-triggers") ||
          slug.endsWith("-multiple-triggers"));
      const focusScenarios = resolveFocusScenarios(cfg.component, slug);
      const needProbe3 = focusScenarios.length > 0;
      const needProbeTabs = isTabsComp && (slug === "tabs" || slug === "tabs-animated-panels");
      const needProbeToolbar = isToolbarComp && slug === "toolbar";
      const needProbeHoverGapBridge = hoverGapBridgeSlugs.has(slug);
      const needProbeHoverClickStick = hoverClickStickSlugs.has(slug);
      const needProbePreviewCardTriggerClick = previewCardTriggerClickSlugs.has(slug);
      const needProbeEnabledCursor = true;
      const needProbeNestedSubmenuHover = nestedSubmenuHoverSlugs.has(slug);
      const needProbeCheckbox = cfg.component === "checkbox";
      const needProbeRadioGroup = cfg.component === "radio-group" && slug === "radio-group";
      const needProbeSwitch = cfg.component === "switch" && slug === "switch";
      const needProbeToggle = cfg.component === "toggle" && slug === "toggle";
      const needProbeToggleGroup =
        cfg.component === "toggle-group" &&
        (slug === "toggle-group" || slug === "toggle-group-multiple");
      const needProbeField =
        cfg.component === "field" && (slug === "field" || slug === "field-fieldset");
      const needProbeLabel = cfg.component === "label" && slug === "label";
      const needProbeSlider = cfg.component === "slider";
      const needProbeOtpField = cfg.component === "otp-field";
      const needProbeMeter = cfg.component === "meter" && slug === "meter";
      const needProbeProgress = cfg.component === "progress" && slug === "progress";
      const needProbeAvatar = cfg.component === "avatar" && slug === "avatar";
      const needProbeSeparator = cfg.component === "separator" && slug === "separator";
      const needProbeCommand = cfg.component === "command";
      const needProbeCarousel = cfg.component === "carousel";
      const needProbePagination = cfg.component === "pagination";
      const needProbeRatingGroup = cfg.component === "rating-group";
      const needProbeResizable = cfg.component === "resizable";
      const needProbeAccessibleIcon =
        cfg.component === "accessible-icon" && slug === "accessible-icon";
      const needProbeAspectRatio = cfg.component === "aspect-ratio";
      const needProbeVisuallyHidden =
        cfg.component === "visually-hidden" && slug === "visually-hidden";
      const needProbeCalendar = cfg.component === "calendar";
      const needProbeRangeCalendar = cfg.component === "range-calendar";
      const needProbeDateField = cfg.component === "date-field";
      const needProbeTimeField = cfg.component === "time-field";
      const needProbeDateRangeField = cfg.component === "date-range-field";
      const needProbeTimeRangeField = cfg.component === "time-range-field";
      const needProbeDatePicker = cfg.component === "date-picker";
      const needProbeDateRangePicker = cfg.component === "date-range-picker";

      if (
        !needProbe1 &&
        !needProbe2 &&
        !needProbe3 &&
        !needProbeTabs &&
        !needProbeToolbar &&
        !needProbeHoverGapBridge &&
        !needProbeHoverClickStick &&
        !needProbePreviewCardTriggerClick &&
        !needProbeEnabledCursor &&
        !needProbeNestedSubmenuHover &&
        !needProbeCheckbox &&
        !needProbeRadioGroup &&
        !needProbeSwitch &&
        !needProbeToggle &&
        !needProbeToggleGroup &&
        !needProbeField &&
        !needProbeLabel &&
        !needProbeSlider &&
        !needProbeOtpField &&
        !needProbeMeter &&
        !needProbeProgress &&
        !needProbeAvatar &&
        !needProbeSeparator &&
        !needProbeCommand &&
        !needProbeCarousel &&
        !needProbePagination &&
        !needProbeRatingGroup &&
        !needProbeResizable &&
        !needProbeAccessibleIcon &&
        !needProbeAspectRatio &&
        !needProbeVisuallyHidden &&
        !needProbeCalendar &&
        !needProbeRangeCalendar &&
        !needProbeDateField &&
        !needProbeTimeField &&
        !needProbeDateRangeField &&
        !needProbeTimeRangeField &&
        !needProbeDatePicker &&
        !needProbeDateRangePicker
      ) continue;

      const storyUrl = cfg.baseUrl + "/preview/" + slug;
      await page.goto(storyUrl);
      await waitForHydrated(0.3);

      // Probe 0: Enabled-Control Cursor Invariant (every story)
      if (needProbeEnabledCursor) {
        const cursorSample = await page.evaluate(({ storySlug, selector }) => {
          const controls = Array.from(document.querySelectorAll(selector)).filter((el) => {
            if (el.disabled) return false;
            if (el.hasAttribute("data-disabled")) return false;
            if (el.getAttribute("aria-disabled") === "true") return false;
            return true;
          });
          const violations = [];
          for (const el of controls) {
            const cursor = getComputedStyle(el).cursor;
            if (cursor === "not-allowed") {
              violations.push({
                tag: el.tagName.toLowerCase(),
                role: el.getAttribute("role") || null,
                text: (el.textContent || "").trim().slice(0, 60),
                className: String(el.className || "").slice(0, 120),
                cursor,
              });
            }
          }
          return {
            probe: "enabled-control-cursor",
            slug: storySlug,
            scannedCount: controls.length,
            violations,
          };
        }, { storySlug: slug, selector: ${JSON.stringify(ENABLED_CONTROL_SELECTOR)} });
        out.behavioral.push(cursorSample);
      }

      // Probe Tabs: Tabs interaction, indicator geometry, panel transitions & manual keyboard navigation
      if (needProbeTabs) {
        const tabsPhase1 = await page.evaluate(async ({ storySlug }) => {
          const tabs = Array.from(document.querySelectorAll("[role='tab']"));
          const tablist = document.querySelector("[role='tablist']");
          const indicator = document.querySelector("[role='tablist'] [role='presentation']");
          if (tabs.length < 2 || !tablist || !indicator) {
            return {
              probe: "tabs-interaction",
              slug: storySlug,
              tabsCount: tabs.length,
            };
          }
          const parsePx = (v) => {
            const n = parseFloat(String(v || "").trim());
            return Number.isFinite(n) ? n : NaN;
          };
          const listRect = tablist.getBoundingClientRect();
          const t0Rect = tabs[0].getBoundingClientRect();
          const t1Rect = tabs[1].getBoundingClientRect();
          const t0RelLeft = t0Rect.left - listRect.left;
          const t1RelLeft = t1Rect.left - listRect.left;

          const indStyle0 = getComputedStyle(indicator);
          const indW0 = parsePx(indStyle0.getPropertyValue("--active-tab-width"));
          const indH0 = parsePx(indStyle0.getPropertyValue("--active-tab-height"));
          const indL0 = parsePx(indStyle0.getPropertyValue("--active-tab-left"));
          const initialTab0Selected = tabs[0].getAttribute("aria-selected") === "true";
          const initialTab0Active = tabs[0].hasAttribute("data-active");
          const initialIndicatorHidden = indicator.hasAttribute("hidden");
          const initialIndicatorWidthDiff = Number(Math.abs(indW0 - t0Rect.width).toFixed(2));
          const initialIndicatorLeftDiff = Number(Math.abs(indL0 - t0RelLeft).toFixed(2));
          const visiblePanelsBefore = Array.from(document.querySelectorAll("[role='tabpanel']")).filter(
            (p) => !p.hasAttribute("hidden") && p.getBoundingClientRect().height > 0
          );
          const panelTextBefore = (visiblePanelsBefore[0]?.textContent || "").trim();

          tabs[1].click();
          await new Promise((r) => setTimeout(r, 480));

          const indStyle1 = getComputedStyle(indicator);
          const indL1 = parsePx(indStyle1.getPropertyValue("--active-tab-left"));
          const afterClickTab1Selected = tabs[1].getAttribute("aria-selected") === "true";
          const afterClickTab1Active = tabs[1].hasAttribute("data-active");
          const afterClickTab0Selected = tabs[0].getAttribute("aria-selected") === "true";
          const afterClickTab0Active = tabs[0].hasAttribute("data-active");
          const afterClickDirection = tablist.getAttribute("data-activation-direction");
          const afterClickIndicatorLeftIncreased = Number.isFinite(indL1) && indL1 > indL0 + 1;
          const afterClickIndicatorLeftDiff = Number(Math.abs(indL1 - t1RelLeft).toFixed(2));
          const visiblePanelsAfter = Array.from(document.querySelectorAll("[role='tabpanel']")).filter(
            (p) => !p.hasAttribute("hidden") && p.getBoundingClientRect().height > 0
          );
          const panelTextAfter = (visiblePanelsAfter[0]?.textContent || "").trim();
          const afterClickPanelSwitched =
            panelTextAfter.length > 0 && panelTextAfter !== panelTextBefore;
          const afterClickVisiblePanelCount = visiblePanelsAfter.length;
          const afterClickStuckEndingCount = document.querySelectorAll(
            "[role='tabpanel'][data-ending-style]"
          ).length;

          tabs[0].click();
          await new Promise((r) => setTimeout(r, 480));

          const indStyle2 = getComputedStyle(indicator);
          const indL2 = parsePx(indStyle2.getPropertyValue("--active-tab-left"));
          const afterBackDirection = tablist.getAttribute("data-activation-direction");
          const afterBackIndicatorReturned =
            Number.isFinite(indL2) && Math.abs(indL2 - t0RelLeft) <= 2;

          tabs[0].focus();
          return {
            probe: "tabs-interaction",
            slug: storySlug,
            tabsCount: tabs.length,
            initialTab0Selected,
            initialTab0Active,
            initialIndicatorHidden,
            initialIndicatorWidth: Number.isFinite(indW0) ? Number(indW0.toFixed(2)) : 0,
            initialIndicatorHeight: Number.isFinite(indH0) ? Number(indH0.toFixed(2)) : 0,
            initialIndicatorWidthDiff,
            initialIndicatorLeftDiff,
            afterClickTab1Selected,
            afterClickTab1Active,
            afterClickTab0Selected,
            afterClickTab0Active,
            afterClickDirection,
            afterClickIndicatorLeftIncreased,
            afterClickIndicatorLeftDiff,
            afterClickPanelSwitched,
            afterClickVisiblePanelCount,
            afterClickStuckEndingCount,
            afterBackDirection,
            afterBackIndicatorReturned,
          };
        }, { storySlug: slug });

        if (tabsPhase1.tabsCount >= 2) {
          await page.keyboard.press("ArrowRight");
          await wait(0.15);
          const afterArrow = await page.evaluate(() => {
            const tabs = Array.from(document.querySelectorAll("[role='tab']"));
            return {
              arrowMovedFocusToTab1: document.activeElement === tabs[1],
              arrowDidNotActivateTab1: tabs[1]?.getAttribute("aria-selected") !== "true",
            };
          });
          await page.keyboard.press("Enter");
          await wait(0.2);
          const afterEnter = await page.evaluate(() => {
            const tabs = Array.from(document.querySelectorAll("[role='tab']"));
            return {
              enterActivatedTab1: tabs[1]?.getAttribute("aria-selected") === "true",
            };
          });
          out.behavioral.push({ ...tabsPhase1, ...afterArrow, ...afterEnter });
        } else {
          out.behavioral.push(tabsPhase1);
        }
      }

      // Probe Toolbar: orientation, single tabindex=0, ArrowRight roving loop & embedded Select
      if (needProbeToolbar) {
        const tbInit = await page.evaluate(() => {
          const toolbar = document.querySelector("[role='toolbar']");
          if (!toolbar) {
            return { toolbarFound: false };
          }
          const sep = toolbar.querySelector("[role='separator']");
          const items = Array.from(toolbar.querySelectorAll("button, a, input"));
          const tabZeroCount = items.filter((el) => el.getAttribute("tabindex") === "0").length;
          if (items[0]) items[0].focus();
          return {
            toolbarFound: true,
            orientation: toolbar.getAttribute("aria-orientation"),
            separatorOrientation: sep ? sep.getAttribute("data-orientation") : null,
            tabZeroCount,
          };
        });

        const rovingSteps = [];
        let rovingSequenceOk = false;
        let selectOpened = false;
        let selectUpdatedToArial = false;
        let selectFocusReturnedToTrigger = false;

        if (tbInit.toolbarFound) {
          for (let step = 0; step < 6; step += 1) {
            await page.keyboard.press("ArrowRight");
            await wait(0.08);
            const activeDesc = await page.evaluate(() => {
              const a = document.activeElement;
              if (!a) return "";
              const role = a.getAttribute("role");
              if (role === "combobox") return "combobox";
              return (a.textContent || "").trim();
            });
            rovingSteps.push(activeDesc);
          }
          rovingSequenceOk =
            rovingSteps.length === 6 &&
            rovingSteps[0] === "Align Right" &&
            rovingSteps[1] === "$" &&
            rovingSteps[2] === "%" &&
            rovingSteps[3] === "combobox" &&
            rovingSteps[4] === "Edited 51m ago" &&
            rovingSteps[5] === "Align Left";

          const selectRes = await page.evaluate(async () => {
            const trigger = document.querySelector("button[role='combobox']:not([disabled])");
            if (!trigger) {
              return {
                selectOpened: false,
                selectUpdatedToArial: false,
                selectFocusReturnedToTrigger: false,
              };
            }
            trigger.click();
            await new Promise((r) => setTimeout(r, 350));
            const listbox = document.querySelector("[role='listbox']");
            const opened = Boolean(listbox && listbox.getBoundingClientRect().height > 0);
            let updated = false;
            let focusReturned = false;
            if (opened) {
              const options = Array.from(listbox.querySelectorAll("[role='option']"));
              const arial = options.find((el) => /arial/i.test((el.textContent || "").trim()));
              if (arial) {
                arial.click();
                await new Promise((r) => setTimeout(r, 350));
                updated = /arial/i.test((trigger.textContent || "").trim());
                focusReturned = document.activeElement === trigger;
              }
            }
            return {
              selectOpened: opened,
              selectUpdatedToArial: updated,
              selectFocusReturnedToTrigger: focusReturned,
            };
          });
          selectOpened = selectRes.selectOpened;
          selectUpdatedToArial = selectRes.selectUpdatedToArial;
          selectFocusReturnedToTrigger = selectRes.selectFocusReturnedToTrigger;
        }

        out.behavioral.push({
          probe: "toolbar-interaction",
          slug,
          ...tbInit,
          rovingSteps,
          rovingSequenceOk,
          selectOpened,
          selectUpdatedToArial,
          selectFocusReturnedToTrigger,
        });
      }

      // Probe 1: Post-Close Settled Disclosure
      if (needProbe1) {
        const discSample = await page.evaluate(async ({ storySlug }) => {
          const trigger = document.querySelector(
            "[data-monoxus-accordion-trigger], [data-monoxus-collapsible-trigger], main button, [data-slot='preview'] button, button"
          );
          if (!trigger) {
            return {
              probe: "disclosure-settled-close",
              slug: storySlug,
              triggerFound: false,
              panelFound: false,
            };
          }
          const isOpen =
            trigger.getAttribute("aria-expanded") === "true" ||
            trigger.hasAttribute("data-open");
          if (!isOpen) {
            trigger.click();
            await new Promise((r) => setTimeout(r, 350));
          }
          const panelId = trigger.getAttribute("aria-controls");
          trigger.click();
          await new Promise((r) => setTimeout(r, 450));
          const panel =
            (panelId ? document.getElementById(panelId) : null) ||
            document.querySelector(
              "[data-monoxus-accordion-panel], [data-monoxus-collapsible-panel], [data-monoxus-accordion-content], [data-monoxus-collapsible-content]"
            );
          if (!panel) {
            return {
              probe: "disclosure-settled-close",
              slug: storySlug,
              triggerFound: true,
              panelFound: false,
              closedHeight: 0,
              hiddenAttr: null,
            };
          }
          return {
            probe: "disclosure-settled-close",
            slug: storySlug,
            triggerFound: true,
            panelFound: true,
            closedHeight: Number(panel.getBoundingClientRect().height.toFixed(2)),
            hiddenAttr: panel.getAttribute("hidden"),
          };
        }, { storySlug: slug });
        out.behavioral.push(discSample);
      }

      // Probe 2: Multi-Trigger Switch & Animation
      if (needProbe2) {
        const multiSample = await page.evaluate(async ({ component, storySlug }) => {
          const isHover = component === "preview-card" || component === "tooltip";
          const overlaySel =
            component === "dialog" || component === "alert-dialog"
              ? "[role='dialog'], [role='alertdialog']"
              : component === "navigation-menu"
                ? ${JSON.stringify(NAVIGATION_MENU_OVERLAY_SELECTOR)}
                : ${JSON.stringify(GENERIC_OVERLAY_SELECTOR)};
          const popupFallbackSel =
            "[data-monoxus-popover-popup], [data-monoxus-preview-card-popup], [data-monoxus-tooltip-popup], [data-monoxus-menu-popup], [data-monoxus-dialog-popup], [data-monoxus-alert-dialog-popup], [data-monoxus-drawer-popup], nav[data-open][data-side][tabindex='-1']";
          const positionerSel =
            "[data-monoxus-popover-positioner], [data-monoxus-preview-card-positioner], [data-monoxus-tooltip-positioner], [data-monoxus-menu-positioner], [data-side]";
          const multiTriggerSel = [
            "[data-monoxus-preview-card-trigger]",
            "[data-monoxus-tooltip-trigger]",
            "[data-monoxus-popover-trigger]",
            "[data-monoxus-menu-trigger]",
            "[data-monoxus-navigation-menu-trigger]",
            "[data-navigation-menu-trigger]",
            "[data-monoxus-dialog-trigger]",
            "[data-monoxus-alert-dialog-trigger]",
            "[data-monoxus-drawer-trigger]",
          ].join(", ");

          const isProgrammaticBtn = (el) =>
            /open programmatically|open .*\\(controlled\\)/i.test((el.textContent || "").trim());
          let triggers = Array.from(document.querySelectorAll(multiTriggerSel)).filter(
            (el) => !el.disabled && !isProgrammaticBtn(el)
          );
          if (triggers.length < 2) {
            const stage =
              document.querySelector("[data-story-stage]") ||
              document.querySelector("[data-slot='preview']") ||
              document.querySelector("main") ||
              document.body;
            triggers = Array.from(
              stage.querySelectorAll(isHover ? "a[href], button" : "button")
            ).filter((el) => !el.disabled && !isProgrammaticBtn(el));
          }
          if (triggers.length < 2) {
            return {
              probe: "multi-trigger-switch",
              slug: storySlug,
              triggerCount: triggers.length,
            };
          }

          const findPopup = () =>
            document.querySelector(overlaySel) || document.querySelector(popupFallbackSel);
          const rectObj = (el) => {
            if (!el) return null;
            const r = el.getBoundingClientRect();
            return {
              x: Number(r.x.toFixed(2)),
              y: Number(r.y.toFixed(2)),
              width: Number(r.width.toFixed(2)),
              height: Number(r.height.toFixed(2)),
            };
          };

          const [t1, t2] = triggers;
          if (isHover) {
            t1.dispatchEvent(new PointerEvent("pointerenter", { bubbles: true, pointerType: "mouse" }));
            const deadline = Date.now() + 1200;
            while (Date.now() < deadline && !findPopup()) {
              await new Promise((r) => setTimeout(r, 50));
            }
            await new Promise((r) => setTimeout(r, 350));
          } else {
            t1.click();
            await new Promise((r) => setTimeout(r, 400));
          }

          const popup1 = findPopup();
          const pos1 = popup1 ? popup1.closest(positionerSel) || popup1 : null;
          const popupRect1 = rectObj(popup1);
          const positionerRect1 = rectObj(pos1);
          const text1 = popup1 ? (popup1.textContent || "").trim() : "";

          if (storySlug === "navigation-menu-nested-inline" && popup1) {
            const inlineTriggers = Array.from(
              popup1.querySelectorAll(
                "[data-monoxus-navigation-menu-trigger]:not([disabled]), [data-navigation-menu-trigger]:not([disabled])"
              )
            );
            if (inlineTriggers.length >= 2) {
              inlineTriggers[1].click();
            } else {
              t2.click();
            }
          } else if (isHover) {
            t1.dispatchEvent(new PointerEvent("pointerleave", { bubbles: true, pointerType: "mouse" }));
            t2.dispatchEvent(new PointerEvent("pointerenter", { bubbles: true, pointerType: "mouse" }));
          } else {
            t2.click();
          }

          // Sample data-instant immediately after Trigger 2 activation
          await new Promise((r) => requestAnimationFrame(() => r()));
          const popupImmediate = findPopup();
          const posImmediate = popupImmediate
            ? popupImmediate.closest(positionerSel) || popupImmediate
            : null;
          const instantDuringSwitch =
            (popupImmediate && popupImmediate.getAttribute("data-instant")) ||
            (posImmediate && posImmediate.getAttribute("data-instant")) ||
            null;

          // Wait for animation/resize settle
          await new Promise((r) => setTimeout(r, 450));
          const popup2 = findPopup();
          const pos2 = popup2 ? popup2.closest(positionerSel) || popup2 : null;
          const popupRect2 = rectObj(popup2);
          const positionerRect2 = rectObj(pos2);
          const text2 = popup2 ? (popup2.textContent || "").trim() : "";

          if (isHover) {
            t2.dispatchEvent(new PointerEvent("pointerleave", { bubbles: true, pointerType: "mouse" }));
          }
          return {
            probe: "multi-trigger-switch",
            slug: storySlug,
            triggerCount: triggers.length,
            text1,
            text2,
            popupRect1,
            popupRect2,
            positionerRect1,
            positionerRect2,
            instantDuringSwitch,
          };
        }, { component: cfg.component, storySlug: slug });
        out.behavioral.push(multiSample);
        await page.keyboard.press("Escape");
        await wait(0.3);
      }

      const getFocusOverlaySel = (component, scenario) => {
        if (
          component === "dialog" ||
          component === "alert-dialog" ||
          component === "drawer" ||
          component === "command" ||
          scenario === "open-from-menu"
        ) {
          return "[role='dialog'], [role='alertdialog']";
        }
        if (component === "combobox") {
          return ${JSON.stringify(COMBOBOX_OVERLAY_SELECTOR)};
        }
        if (component === "select" || component === "toolbar") {
          return "[role='listbox']";
        }
        if (component === "menu" || component === "menubar") {
          return "[role='menu']";
        }
        if (component === "navigation-menu") {
          return ${JSON.stringify(NAVIGATION_MENU_OVERLAY_SELECTOR)};
        }
        if (component === "popover") {
          return "[data-monoxus-popover-popup], [data-monoxus-popover-content], [role='dialog']";
        }
        if (component === "date-picker") {
          return ${JSON.stringify(DATE_PICKER_OVERLAY_SELECTOR)};
        }
        if (component === "date-range-picker") {
          return ${JSON.stringify(DATE_RANGE_PICKER_OVERLAY_SELECTOR)};
        }
        if (component === "preview-card") {
          return "[data-monoxus-preview-card-popup], [data-monoxus-preview-card-content], [data-open][data-side][tabindex='-1']";
        }
        return ${JSON.stringify(GENERIC_OVERLAY_SELECTOR)};
      };

      const isOverlayVisible = async (overlaySel) => {
        return await page.evaluate(({ sel }) => {
          const nodes = Array.from(document.querySelectorAll(sel));
          return nodes.some((el) => {
            if (el.hasAttribute("hidden")) return false;
            if (el.getAttribute("data-state") === "closed") return false;
            if (el.hasAttribute("data-closed")) return false;
            const r = el.getBoundingClientRect();
            return r.width > 0 && r.height > 0;
          });
        }, { sel: overlaySel });
      };

      const waitForOverlayState = async (overlaySel, expectOpen, timeoutMs, pollIntervalMs = 50) => {
        return await page.evaluate(
          async ({ sel, wantOpen, ms, intervalMs }) => {
            const isVisible = () => {
              const nodes = Array.from(document.querySelectorAll(sel));
              return nodes.some((el) => {
                if (el.hasAttribute("hidden")) return false;
                if (el.getAttribute("data-state") === "closed") return false;
                if (el.hasAttribute("data-closed")) return false;
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0;
              });
            };
            const deadline = Date.now() + ms;
            while (Date.now() < deadline) {
              if (isVisible() === wantOpen) return true;
              await new Promise((r) => setTimeout(r, intervalMs));
            }
            return isVisible() === wantOpen;
          },
          { sel: overlaySel, wantOpen: expectOpen, ms: timeoutMs, intervalMs: pollIntervalMs }
        );
      };

      const resetHoverProbeState = async (overlaySel) => {
        await page.mouse.move(5, 5);
        await page.mouse.click(5, 5);
        const closed = await waitForOverlayState(overlaySel, false, 1500, 25);
        if (!closed) {
          await page.keyboard.press("Escape");
          await waitForOverlayState(overlaySel, false, 1000, 25);
        }
        await wait(0.2);
      };

      const locateHoverTrigger = async (component, markerAttr = "data-qa-hover-trigger") => {
        return await page.evaluate(({ comp, attr }) => {
          for (const el of document.querySelectorAll("[" + attr + "]")) {
            el.removeAttribute(attr);
          }
          const stage =
            document.querySelector("[data-story-stage]") ||
            document.querySelector("[data-slot='preview']") ||
            document.querySelector("main") ||
            document.body;
          const isVisibleBox = (el) => {
            if (!el || el.disabled || el.getAttribute("aria-disabled") === "true") return false;
            const r = el.getBoundingClientRect();
            return r.width > 0 && r.height > 0;
          };
          const pickFirst = (sel, root = document) =>
            Array.from(root.querySelectorAll(sel)).find(isVisibleBox) || null;

          let trigger = null;
          if (comp === "menu") {
            trigger =
              pickFirst(${JSON.stringify(MENU_TRIGGER_SELECTOR)}) ||
              pickFirst("button:not([disabled])", stage);
          } else if (comp === "popover") {
            trigger =
              pickFirst("[data-monoxus-popover-trigger]:not([disabled])") ||
              pickFirst("button:not([disabled])", stage);
          } else if (comp === "preview-card") {
            trigger =
              pickFirst("[data-monoxus-preview-card-trigger]") ||
              pickFirst("a[href], button:not([disabled])", stage);
          } else if (comp === "navigation-menu") {
            trigger =
              pickFirst(${JSON.stringify(NAVIGATION_MENU_TRIGGER_SELECTOR)}) ||
              pickFirst("nav button:not([disabled])", stage);
          } else {
            trigger = pickFirst("button:not([disabled])", stage);
          }
          if (!trigger) return { found: false };
          trigger.setAttribute(attr, "1");
          const r = trigger.getBoundingClientRect();
          return {
            found: true,
            cx: Number((r.left + r.width / 2).toFixed(2)),
            cy: Number((r.top + r.height / 2).toFixed(2)),
            rect: {
              left: Number(r.left.toFixed(2)),
              right: Number(r.right.toFixed(2)),
              top: Number(r.top.toFixed(2)),
              bottom: Number(r.bottom.toFixed(2)),
            },
          };
        }, { comp: component, attr: markerAttr });
      };

      // Probe 3: Focus-Return Invariant (legacy programmatic/open-from-menu + real-pointer matrix)
      if (needProbe3) {
        if (needProbe2) {
          await page.goto(storyUrl);
          await waitForHydrated(0.6);
        }

        for (const scenario of focusScenarios) {
          if (scenario === "programmatic" || scenario === "open-from-menu") {
            const focusKind = scenario;
            const openState = await page.evaluate(async ({ component, storySlug, kind }) => {
              const dialogSel = "[role='dialog'], [role='alertdialog']";
              const overlaySel =
                component === "dialog" ||
                component === "alert-dialog" ||
                kind === "open-from-menu"
                  ? dialogSel
                  : ${JSON.stringify(GENERIC_OVERLAY_SELECTOR)};

              let invoker = null;
              if (kind === "programmatic") {
                invoker =
                  Array.from(document.querySelectorAll("button")).find((b) =>
                    /open programmatically|open .*\\(controlled\\)/i.test((b.textContent || "").trim())
                  ) || null;
              } else if (kind === "open-from-menu") {
                invoker =
                  document.querySelector(${JSON.stringify(MENU_TRIGGER_SELECTOR)}) ||
                  Array.from(document.querySelectorAll("button")).find((b) =>
                    /playlist/i.test((b.textContent || "").trim())
                  ) ||
                  null;
              }

              if (!invoker) {
                return { invokerFound: false, overlayOpened: false, expectedText: "" };
              }
              invoker.setAttribute("data-qa-focus-invoker", "1");
              const expectedText = (invoker.textContent || "").trim().slice(0, 60);
              invoker.focus();
              invoker.click();

              if (kind === "open-from-menu") {
                await new Promise((r) => setTimeout(r, 300));
                const items = Array.from(document.querySelectorAll("[role='menuitem']")).filter(
                  (el) =>
                    !el.disabled &&
                    el.getAttribute("aria-disabled") !== "true" &&
                    !el.hasAttribute("data-disabled")
                );
                const menuItem =
                  items.find((el) =>
                    /details|delete|open|dialog|account|discard/i.test((el.textContent || "").trim())
                  ) || items[items.length - 1];
                if (menuItem) {
                  menuItem.click();
                }
              }

              const deadline = Date.now() + 800;
              let opened = false;
              while (Date.now() < deadline) {
                if (document.querySelector(overlaySel)) {
                  opened = true;
                  break;
                }
                await new Promise((r) => setTimeout(r, 50));
              }
              await new Promise((r) => setTimeout(r, 200));
              return { invokerFound: true, overlayOpened: opened, expectedText };
            }, { component: cfg.component, storySlug: slug, kind: focusKind });

            if (!openState.invokerFound || !openState.overlayOpened) {
              await page.evaluate(() => {
                const el = document.querySelector("[data-qa-focus-invoker='1']");
                if (el) el.removeAttribute("data-qa-focus-invoker");
              });
              out.behavioral.push({
                probe: "focus-return",
                slug,
                kind: focusKind,
                scenario,
                ...openState,
                returnedToInvoker: false,
              });
            } else {
              await page.keyboard.press("Escape");
              await wait(0.45);
              const focusCheck = await page.evaluate(async ({ component, kind }) => {
                const dialogSel = "[role='dialog'], [role='alertdialog']";
                const overlaySel =
                  component === "dialog" ||
                  component === "alert-dialog" ||
                  kind === "open-from-menu"
                    ? dialogSel
                    : ${JSON.stringify(GENERIC_OVERLAY_SELECTOR)};
                // Fallback: if Escape didn't dismiss (e.g. alert-dialog), click close/cancel button inside overlay
                const stillOpen = document.querySelector(overlaySel);
                if (stillOpen) {
                  const closeBtn =
                    stillOpen.querySelector(
                      "[data-monoxus-dialog-close], [data-monoxus-alert-dialog-close], [data-monoxus-popover-close], [data-monoxus-drawer-close], button[aria-label*='close' i]"
                    ) ||
                    Array.from(stillOpen.querySelectorAll("button")).find((b) =>
                      /^(close|cancel|done|dismiss)$/i.test((b.textContent || "").trim())
                    ) ||
                    stillOpen.querySelector("button");
                  if (closeBtn) {
                    closeBtn.click();
                    await new Promise((r) => setTimeout(r, 400));
                  }
                }
                const invoker = document.querySelector("[data-qa-focus-invoker='1']");
                const active = document.activeElement;
                const returnedToInvoker = Boolean(invoker && active === invoker);
                const activeTag = active ? active.tagName.toLowerCase() : null;
                const activeText = active ? (active.textContent || "").trim().slice(0, 60) : null;
                if (invoker) invoker.removeAttribute("data-qa-focus-invoker");
                return { returnedToInvoker, activeTag, activeText };
              }, { component: cfg.component, kind: focusKind });
              out.behavioral.push({
                probe: "focus-return",
                slug,
                kind: focusKind,
                scenario,
                invokerFound: true,
                overlayOpened: true,
                expectedText: openState.expectedText,
                ...focusCheck,
              });
            }
            continue;
          }

          if (
            scenario === "trigger-switch-close" ||
            scenario === "modal-inactive-trigger-dismiss"
          ) {
            const overlaySel = getFocusOverlaySel(cfg.component, scenario);
            await page.mouse.move(5, 5);
            await page.mouse.click(5, 5);
            await wait(0.15);

            const pairInfo = await page.evaluate(({ component }) => {
              for (const el of document.querySelectorAll("[data-qa-focus-invoker]")) {
                el.removeAttribute("data-qa-focus-invoker");
              }
              const stage =
                document.querySelector("[data-story-stage]") ||
                document.querySelector("[data-slot='preview']") ||
                document.querySelector("main") ||
                document.body;
              const isProgrammaticBtn = (el) =>
                /open programmatically|open .*\\(controlled\\)/i.test((el.textContent || "").trim());
              const isVisibleBox = (el) => {
                if (!el || el.disabled || el.getAttribute("aria-disabled") === "true") return false;
                if (isProgrammaticBtn(el)) return false;
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0;
              };
              const primarySel =
                component === "menu"
                  ? ${JSON.stringify(MENU_TRIGGER_SELECTOR)}
                  : "[data-monoxus-popover-trigger]:not([disabled])";
              let triggers = Array.from(document.querySelectorAll(primarySel)).filter(isVisibleBox);
              if (triggers.length < 2) {
                triggers = Array.from(stage.querySelectorAll("button:not([disabled])")).filter(isVisibleBox);
              }
              if (triggers.length < 2) {
                return { found: false };
              }
              const [t1, t2] = triggers;
              t1.setAttribute("data-qa-focus-invoker", "1");
              t2.setAttribute("data-qa-focus-invoker", "2");
              const r1 = t1.getBoundingClientRect();
              const r2 = t2.getBoundingClientRect();
              const labelOf = (el) =>
                (
                  el.textContent ||
                  el.getAttribute("aria-label") ||
                  el.tagName.toLowerCase()
                )
                  .trim()
                  .slice(0, 60);
              return {
                found: true,
                t1x: r1.x + r1.width / 2,
                t1y: r1.y + r1.height / 2,
                t1Text: labelOf(t1),
                t2x: r2.x + r2.width / 2,
                t2y: r2.y + r2.height / 2,
                t2Text: labelOf(t2),
              };
            }, { component: cfg.component });

            if (!pairInfo.found) {
              out.behavioral.push({
                probe: "focus-return",
                slug,
                kind: scenario,
                scenario,
                invokerFound: false,
                overlayOpened: false,
                returnedToInvoker: false,
                expectedText: "",
              });
              continue;
            }

            const expectedText =
              scenario === "trigger-switch-close" ? pairInfo.t2Text : pairInfo.t1Text;

            await page.mouse.move(pairInfo.t1x, pairInfo.t1y);
            await page.mouse.click(pairInfo.t1x, pairInfo.t1y);
            const opened1 = await waitForOverlayState(overlaySel, true, 1000);
            if (!opened1) {
              await page.evaluate(() => {
                for (const el of document.querySelectorAll("[data-qa-focus-invoker]")) {
                  el.removeAttribute("data-qa-focus-invoker");
                }
              });
              out.behavioral.push({
                probe: "focus-return",
                slug,
                kind: scenario,
                scenario,
                invokerFound: true,
                overlayOpened: false,
                returnedToInvoker: false,
                expectedText,
              });
              continue;
            }
            await wait(0.2);

            if (scenario === "trigger-switch-close") {
              await page.mouse.move(pairInfo.t2x, pairInfo.t2y);
              await page.mouse.click(pairInfo.t2x, pairInfo.t2y);
              await wait(0.35);
              const opened2 = await waitForOverlayState(overlaySel, true, 1000);
              if (!opened2) {
                await page.evaluate(() => {
                  for (const el of document.querySelectorAll("[data-qa-focus-invoker]")) {
                    el.removeAttribute("data-qa-focus-invoker");
                  }
                });
                out.behavioral.push({
                  probe: "focus-return",
                  slug,
                  kind: scenario,
                  scenario,
                  invokerFound: true,
                  overlayOpened: false,
                  returnedToInvoker: false,
                  expectedText,
                });
                continue;
              }
              await wait(0.15);

              let dismissTargetFound = true;
              if (cfg.component === "menu") {
                const itemBox = await page.evaluate(({ sel }) => {
                  const overlays = Array.from(document.querySelectorAll(sel)).filter((el) => {
                    if (
                      el.hasAttribute("hidden") ||
                      el.getAttribute("data-state") === "closed" ||
                      el.hasAttribute("data-closed")
                    ) {
                      return false;
                    }
                    const r = el.getBoundingClientRect();
                    return r.width > 0 && r.height > 0;
                  });
                  const scope = overlays[overlays.length - 1] || document;
                  const item = Array.from(
                    scope.querySelectorAll(
                      "[role='menuitem']:not([disabled]):not([aria-disabled='true']):not([data-disabled]):not([aria-haspopup='menu'])"
                    )
                  ).find((el) => {
                    const r = el.getBoundingClientRect();
                    return r.width > 0 && r.height > 0;
                  });
                  if (!item) return null;
                  const r = item.getBoundingClientRect();
                  return { cx: r.x + r.width / 2, cy: r.y + r.height / 2 };
                }, { sel: overlaySel });
                if (itemBox) {
                  await page.mouse.move(itemBox.cx, itemBox.cy);
                  await page.mouse.click(itemBox.cx, itemBox.cy);
                } else {
                  dismissTargetFound = false;
                }
              } else {
                await page.keyboard.press("Escape");
              }

              const closed = dismissTargetFound
                ? await waitForOverlayState(overlaySel, false, 1000)
                : false;
              await wait(0.25);

              const focusCheck = await page.evaluate(() => {
                const t1 = document.querySelector("[data-qa-focus-invoker='1']");
                const t2 = document.querySelector("[data-qa-focus-invoker='2']");
                const active = document.activeElement;
                const returnedToInvoker = Boolean(t2 && active === t2);
                const focusVisible = Boolean(
                  active && typeof active.matches === "function" && active.matches(":focus-visible")
                );
                const activeTag = active ? active.tagName.toLowerCase() : null;
                const activeText = active ? (active.textContent || "").trim().slice(0, 60) : null;
                if (t1) t1.removeAttribute("data-qa-focus-invoker");
                if (t2) t2.removeAttribute("data-qa-focus-invoker");
                return { returnedToInvoker, focusVisible, activeTag, activeText };
              });

              out.behavioral.push({
                probe: "focus-return",
                slug,
                kind: scenario,
                scenario,
                invokerFound: true,
                overlayOpened: true,
                overlayClosed: closed,
                expectFocusVisible: null,
                expectedText,
                ...focusCheck,
              });

              if (!closed) {
                await page.keyboard.press("Escape");
                await wait(0.25);
              }
              continue;
            }

            // scenario === "modal-inactive-trigger-dismiss"
            const t2BlockedInfo = await page.evaluate(({ x, y }) => {
              const t2 = document.querySelector("[data-qa-focus-invoker='2']");
              if (!t2) return { blocked: false };
              const pointerEvents = getComputedStyle(t2).pointerEvents;
              const inert = Boolean(t2.inert || t2.closest("[inert]"));
              const hit = document.elementFromPoint(x, y);
              const hitSame = Boolean(hit && (hit === t2 || t2.contains(hit)));
              const blocked = pointerEvents === "none" || inert || !hitSame;
              return { blocked, pointerEvents, inert, hitSame };
            }, { x: pairInfo.t2x, y: pairInfo.t2y });

            await page.mouse.move(pairInfo.t2x, pairInfo.t2y);
            await page.mouse.click(pairInfo.t2x, pairInfo.t2y);
            const closed = await waitForOverlayState(overlaySel, false, 1000);
            await wait(0.25);

            const focusCheck = await page.evaluate(() => {
              const t1 = document.querySelector("[data-qa-focus-invoker='1']");
              const t2 = document.querySelector("[data-qa-focus-invoker='2']");
              const active = document.activeElement;
              const returnedToInvoker = Boolean(t1 && active === t1);
              const focusVisible = Boolean(
                active && typeof active.matches === "function" && active.matches(":focus-visible")
              );
              const activeTag = active ? active.tagName.toLowerCase() : null;
              const activeText = active ? (active.textContent || "").trim().slice(0, 60) : null;
              if (t1) t1.removeAttribute("data-qa-focus-invoker");
              if (t2) t2.removeAttribute("data-qa-focus-invoker");
              return { returnedToInvoker, focusVisible, activeTag, activeText };
            });

            out.behavioral.push({
              probe: "focus-return",
              slug,
              kind: scenario,
              scenario,
              invokerFound: true,
              overlayOpened: true,
              overlayClosed: closed,
              inactiveTriggerBlocked: t2BlockedInfo.blocked,
              expectFocusVisible: null,
              expectedText,
              ...focusCheck,
            });

            if (!closed) {
              await page.keyboard.press("Escape");
              await wait(0.25);
            }
            continue;
          }

          // Real-pointer scenarios: hover-leave, item-click, close-btn-click, trigger-reclick, outside-click, escape
          const overlaySel = getFocusOverlaySel(cfg.component, scenario);
          // Reset neutral focus on <body> before each scenario
          await page.mouse.move(5, 5);
          await page.mouse.click(5, 5);
          await wait(0.15);

          const invokerInfo = await page.evaluate(({ component }) => {
            const existing = document.querySelector("[data-qa-focus-invoker='1']");
            if (existing) existing.removeAttribute("data-qa-focus-invoker");

            const stage =
              document.querySelector("[data-story-stage]") ||
              document.querySelector("[data-slot='preview']") ||
              document.querySelector("main") ||
              document.body;

            const isVisibleBox = (el) => {
              if (!el || el.disabled || el.getAttribute("aria-disabled") === "true") return false;
              const r = el.getBoundingClientRect();
              return r.width > 0 && r.height > 0;
            };

            const pickFirst = (sel, root = document) =>
              Array.from(root.querySelectorAll(sel)).find(isVisibleBox) || null;

            let invoker = null;
            if (component === "combobox") {
              invoker = pickFirst("input[role='combobox']") || pickFirst("[data-combobox-input]");
            } else if (component === "select" || component === "toolbar") {
              invoker = pickFirst(${JSON.stringify(SELECT_TRIGGER_SELECTOR)});
            } else if (component === "menubar") {
              invoker =
                pickFirst(${JSON.stringify(MENUBAR_TRIGGER_SELECTOR)}) ||
                pickFirst("[role='menubar'] button:not([disabled])");
            } else if (component === "navigation-menu") {
              invoker =
                pickFirst(${JSON.stringify(NAVIGATION_MENU_TRIGGER_SELECTOR)}) ||
                pickFirst("nav button:not([disabled])", stage);
            } else if (component === "menu") {
              invoker =
                pickFirst(${JSON.stringify(MENU_TRIGGER_SELECTOR)}) ||
                pickFirst("button:not([disabled])", stage);
            } else if (component === "popover") {
              invoker =
                pickFirst("[data-monoxus-popover-trigger]:not([disabled])") ||
                pickFirst("button:not([disabled])", stage);
            } else if (component === "dialog") {
              invoker =
                pickFirst("[data-monoxus-dialog-trigger]:not([disabled])") ||
                pickFirst("button:not([disabled])", stage);
            } else if (component === "alert-dialog") {
              invoker =
                pickFirst("[data-monoxus-alert-dialog-trigger]:not([disabled])") ||
                pickFirst("button:not([disabled])", stage);
            } else if (component === "drawer") {
              invoker =
                pickFirst("[data-monoxus-drawer-trigger]:not([disabled])") ||
                pickFirst("button:not([disabled])", stage);
            } else if (component === "preview-card") {
              invoker =
                pickFirst("[data-monoxus-preview-card-trigger]") ||
                pickFirst("a[href], button:not([disabled])", stage);
            } else if (component === "date-picker" || component === "date-range-picker") {
              invoker =
                pickFirst(${JSON.stringify(DATE_PICKER_TRIGGER_SELECTOR)}, stage) ||
                pickFirst("button:not([disabled])", stage);
            } else {
              invoker = pickFirst("button:not([disabled])", stage);
            }

            if (!invoker) {
              return { invokerFound: false, expectedText: "", cx: 0, cy: 0 };
            }
            invoker.setAttribute("data-qa-focus-invoker", "1");
            const r = invoker.getBoundingClientRect();
            const expectedText = (
              invoker.textContent ||
              invoker.getAttribute("aria-label") ||
              invoker.getAttribute("placeholder") ||
              invoker.tagName.toLowerCase()
            )
              .trim()
              .slice(0, 60);
            return {
              invokerFound: true,
              expectedText,
              cx: r.x + r.width / 2,
              cy: r.y + r.height / 2,
            };
          }, { component: cfg.component });

          if (!invokerInfo.invokerFound) {
            out.behavioral.push({
              probe: "focus-return",
              slug,
              kind: scenario,
              scenario,
              invokerFound: false,
              overlayOpened: false,
              returnedToInvoker: false,
              expectedText: "",
            });
            continue;
          }

          if (scenario === "hover-leave") {
            await page.mouse.move(invokerInfo.cx, invokerInfo.cy);
            const opened = await waitForOverlayState(overlaySel, true, 1500);
            if (!opened) {
              await page.evaluate(() => {
                const el = document.querySelector("[data-qa-focus-invoker='1']");
                if (el) el.removeAttribute("data-qa-focus-invoker");
              });
              out.behavioral.push({
                probe: "focus-return",
                slug,
                kind: scenario,
                scenario,
                expectFocusStolen: false,
                invokerFound: true,
                overlayOpened: false,
                returnedToInvoker: false,
                expectedText: invokerInfo.expectedText,
              });
              continue;
            }
            await wait(0.2);
            await page.mouse.move(5, 5);
            const closed = await waitForOverlayState(overlaySel, false, 1500);
            await wait(0.25);
            const focusCheck = await page.evaluate(() => {
              const invoker = document.querySelector("[data-qa-focus-invoker='1']");
              const active = document.activeElement;
              const returnedToInvoker = Boolean(invoker && active === invoker);
              const focusVisible = Boolean(
                active && typeof active.matches === "function" && active.matches(":focus-visible")
              );
              const activeTag = active ? active.tagName.toLowerCase() : null;
              const activeText = active ? (active.textContent || "").trim().slice(0, 60) : null;
              if (invoker) invoker.removeAttribute("data-qa-focus-invoker");
              return { returnedToInvoker, focusVisible, activeTag, activeText };
            });
            out.behavioral.push({
              probe: "focus-return",
              slug,
              kind: scenario,
              scenario,
              expectFocusStolen: false,
              invokerFound: true,
              overlayOpened: true,
              overlayClosed: closed,
              expectedText: invokerInfo.expectedText,
              ...focusCheck,
            });
            continue;
          }

          // Open via real pointer click
          await page.mouse.move(invokerInfo.cx, invokerInfo.cy);
          await page.mouse.click(invokerInfo.cx, invokerInfo.cy);
          const opened = await waitForOverlayState(overlaySel, true, 1000);
          if (!opened) {
            await page.evaluate(() => {
              const el = document.querySelector("[data-qa-focus-invoker='1']");
              if (el) el.removeAttribute("data-qa-focus-invoker");
            });
            out.behavioral.push({
              probe: "focus-return",
              slug,
              kind: scenario,
              scenario,
              invokerFound: true,
              overlayOpened: false,
              returnedToInvoker: false,
              expectedText: invokerInfo.expectedText,
            });
            continue;
          }
          await wait(0.2);

          let dismissTargetFound = true;
          if (scenario === "item-click") {
            const targetBox = await page.evaluate(({ component, sel }) => {
              const overlays = Array.from(document.querySelectorAll(sel)).filter((el) => {
                if (el.hasAttribute("hidden") || el.getAttribute("data-state") === "closed" || el.hasAttribute("data-closed")) {
                  return false;
                }
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0;
              });
              const scope = overlays[overlays.length - 1] || document;
              const itemSel =
                component === "menu" || component === "menubar"
                  ? "[role='menuitem']:not([disabled]):not([aria-disabled='true']):not([data-disabled]):not([aria-haspopup='menu'])"
                  : component === "date-picker"
                    ? "[data-calendar-day]:not([data-disabled]):not([data-outside-month]):not([data-selected])"
                    : "[role='option']:not([disabled]):not([aria-disabled='true']):not([data-disabled])";
              const item = Array.from(scope.querySelectorAll(itemSel)).find((el) => {
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0;
              });
              if (!item) return null;
              const r = item.getBoundingClientRect();
              return { cx: r.x + r.width / 2, cy: r.y + r.height / 2 };
            }, { component: cfg.component, sel: overlaySel });
            if (targetBox) {
              await page.mouse.move(targetBox.cx, targetBox.cy);
              await page.mouse.click(targetBox.cx, targetBox.cy);
            } else {
              dismissTargetFound = false;
            }
          } else if (scenario === "close-btn-click") {
            const targetBox = await page.evaluate(({ sel }) => {
              const overlays = Array.from(document.querySelectorAll(sel)).filter((el) => {
                if (el.hasAttribute("hidden") || el.getAttribute("data-state") === "closed" || el.hasAttribute("data-closed")) {
                  return false;
                }
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0;
              });
              const scope = overlays[overlays.length - 1] || document;
              const isVisibleBtn = (b) => {
                if (!b || b.disabled || b.getAttribute("aria-disabled") === "true") return false;
                const r = b.getBoundingClientRect();
                return r.width > 0 && r.height > 0;
              };
              const btn =
                Array.from(
                  scope.querySelectorAll(
                    "[data-monoxus-dialog-close], [data-monoxus-alert-dialog-close], [data-monoxus-drawer-close], [data-monoxus-popover-close], button[aria-label*='close' i]"
                  )
                ).find(isVisibleBtn) ||
                Array.from(scope.querySelectorAll("button")).find(
                  (b) => isVisibleBtn(b) && /^(close|cancel|done|dismiss)$/i.test((b.textContent || "").trim())
                ) ||
                Array.from(scope.querySelectorAll("button")).find(isVisibleBtn);
              if (!btn) return null;
              const r = btn.getBoundingClientRect();
              return { cx: r.x + r.width / 2, cy: r.y + r.height / 2 };
            }, { sel: overlaySel });
            if (targetBox) {
              await page.mouse.move(targetBox.cx, targetBox.cy);
              await page.mouse.click(targetBox.cx, targetBox.cy);
            } else {
              dismissTargetFound = false;
            }
          } else if (scenario === "trigger-reclick") {
            if (cfg.component === "navigation-menu") {
              // Wait past PATIENT_CLICK_THRESHOLD_MS (500ms) so hover+click open can toggle closed.
              await wait(0.55);
            }
            const targetBox = await page.evaluate(() => {
              const invoker = document.querySelector("[data-qa-focus-invoker='1']");
              if (!invoker) return null;
              const r = invoker.getBoundingClientRect();
              return r.width > 0 && r.height > 0
                ? { cx: r.x + r.width / 2, cy: r.y + r.height / 2 }
                : null;
            });
            if (targetBox) {
              await page.mouse.move(targetBox.cx, targetBox.cy);
              await page.mouse.click(targetBox.cx, targetBox.cy);
            } else {
              dismissTargetFound = false;
            }
          } else if (scenario === "outside-click") {
            await page.mouse.move(5, 5);
            await page.mouse.click(5, 5);
          } else if (scenario === "escape") {
            await page.keyboard.press("Escape");
          }

          const closed = dismissTargetFound
            ? await waitForOverlayState(overlaySel, false, 1000)
            : false;
          await wait(0.25);

          const focusCheck = await page.evaluate(() => {
            const invoker = document.querySelector("[data-qa-focus-invoker='1']");
            const active = document.activeElement;
            const returnedToInvoker = Boolean(invoker && active === invoker);
            const focusVisible = Boolean(
              active && typeof active.matches === "function" && active.matches(":focus-visible")
            );
            const activeTag = active ? active.tagName.toLowerCase() : null;
            const activeText = active ? (active.textContent || "").trim().slice(0, 60) : null;
            if (invoker) invoker.removeAttribute("data-qa-focus-invoker");
            return { returnedToInvoker, focusVisible, activeTag, activeText };
          });

          out.behavioral.push({
            probe: "focus-return",
            slug,
            kind: scenario,
            scenario,
            expectFocusStolen:
              cfg.component === "navigation-menu" && scenario === "outside-click" ? false : null,
            invokerFound: true,
            overlayOpened: true,
            overlayClosed: closed,
            expectFocusVisible: scenario === "escape" ? true : null,
            expectedText: invokerInfo.expectedText,
            ...focusCheck,
          });

          if (!closed) {
            await page.keyboard.press("Escape");
            await wait(0.25);
          }
        }
      }

      // Probe 6: Hover-Gap Bridge (off-arrow narrower-element stall-free safePolygon trough)
      if (needProbeHoverGapBridge) {
        const overlaySel = getFocusOverlaySel(cfg.component, "hover-gap-bridge");
        await resetHoverProbeState(overlaySel);
        const trig = await locateHoverTrigger(cfg.component, "data-qa-hover-trigger");
        if (!trig.found) {
          out.behavioral.push({
            probe: "hover-gap-bridge",
            slug,
            triggerFound: false,
            overlayOpened: false,
          });
        } else {
          await page.mouse.move(trig.cx, trig.cy);
          const overlayOpened = await waitForOverlayState(overlaySel, true, 1500, 25);
          if (!overlayOpened) {
            await page.evaluate(() => {
              const el = document.querySelector("[data-qa-hover-trigger='1']");
              if (el) el.removeAttribute("data-qa-hover-trigger");
            });
            out.behavioral.push({
              probe: "hover-gap-bridge",
              slug,
              triggerFound: true,
              overlayOpened: false,
            });
          } else {
            await wait(0.15);
            const gapPoint = await page.evaluate(({ sel }) => {
              const trigger = document.querySelector("[data-qa-hover-trigger='1']");
              const popup = Array.from(document.querySelectorAll(sel)).find((el) => {
                if (
                  el.hasAttribute("hidden") ||
                  el.getAttribute("data-state") === "closed" ||
                  el.hasAttribute("data-closed")
                ) {
                  return false;
                }
                const r = el.getBoundingClientRect();
                return r.width > 0 && r.height > 0;
              });
              if (!trigger || !popup) return null;
              const tr = trigger.getBoundingClientRect();
              const pr = popup.getBoundingClientRect();
              if (pr.top >= tr.bottom) {
                const gapPx = pr.top - tr.bottom;
                const minX = Math.max(tr.left, pr.left);
                const maxX = Math.min(tr.right, pr.right);
                const x =
                  maxX > minX
                    ? minX + Math.min(2, Math.max(0.5, (maxX - minX) / 4))
                    : tr.left + 2;
                const y = tr.bottom + Math.min(4, Math.max(1, gapPx / 2));
                return {
                  x: Number(x.toFixed(2)),
                  y: Number(y.toFixed(2)),
                  gapPx: Number(gapPx.toFixed(2)),
                  side: "bottom",
                };
              }
              if (pr.bottom <= tr.top) {
                const gapPx = tr.top - pr.bottom;
                const minX = Math.max(tr.left, pr.left);
                const maxX = Math.min(tr.right, pr.right);
                const x =
                  maxX > minX
                    ? minX + Math.min(2, Math.max(0.5, (maxX - minX) / 4))
                    : tr.left + 2;
                const y = tr.top - Math.min(4, Math.max(1, gapPx / 2));
                return {
                  x: Number(x.toFixed(2)),
                  y: Number(y.toFixed(2)),
                  gapPx: Number(gapPx.toFixed(2)),
                  side: "top",
                };
              }
              if (pr.left >= tr.right) {
                const gapPx = pr.left - tr.right;
                const minY = Math.max(tr.top, pr.top);
                const maxY = Math.min(tr.bottom, pr.bottom);
                const x = tr.right + Math.min(4, Math.max(1, gapPx / 2));
                const y =
                  maxY > minY
                    ? minY + Math.min(2, Math.max(0.5, (maxY - minY) / 4))
                    : tr.top + 2;
                return {
                  x: Number(x.toFixed(2)),
                  y: Number(y.toFixed(2)),
                  gapPx: Number(gapPx.toFixed(2)),
                  side: "right",
                };
              }
              if (pr.right <= tr.left) {
                const gapPx = tr.left - pr.right;
                const minY = Math.max(tr.top, pr.top);
                const maxY = Math.min(tr.bottom, pr.bottom);
                const x = tr.left - Math.min(4, Math.max(1, gapPx / 2));
                const y =
                  maxY > minY
                    ? minY + Math.min(2, Math.max(0.5, (maxY - minY) / 4))
                    : tr.top + 2;
                return {
                  x: Number(x.toFixed(2)),
                  y: Number(y.toFixed(2)),
                  gapPx: Number(gapPx.toFixed(2)),
                  side: "left",
                };
              }
              return {
                x: Number((tr.left + 2).toFixed(2)),
                y: Number((tr.bottom + 4).toFixed(2)),
                gapPx: 0,
                side: "bottom",
              };
            }, { sel: overlaySel });

            let stayedOpenInGap = false;
            let closedOnExit = false;
            if (gapPoint) {
              await page.mouse.move(gapPoint.x, gapPoint.y);
              await wait(0.6);
              stayedOpenInGap = await isOverlayVisible(overlaySel);
              await page.mouse.move(5, 5);
              closedOnExit = await waitForOverlayState(overlaySel, false, 1500, 25);
            }
            await page.evaluate(() => {
              const el = document.querySelector("[data-qa-hover-trigger='1']");
              if (el) el.removeAttribute("data-qa-hover-trigger");
            });
            await resetHoverProbeState(overlaySel);
            out.behavioral.push({
              probe: "hover-gap-bridge",
              slug,
              triggerFound: true,
              overlayOpened: true,
              gapPoint,
              stayedOpenInGap,
              closedOnExit,
            });
          }
        }
      }

      // Probe 7: Hover-Click Stick-If-Open (<500ms fast click sticks & survives leave; >=500ms patient click closes)
      if (needProbeHoverClickStick) {
        const overlaySel = getFocusOverlaySel(cfg.component, "hover-click-stick");
        await resetHoverProbeState(overlaySel);
        const trig = await locateHoverTrigger(cfg.component, "data-qa-hover-trigger");
        if (!trig.found) {
          out.behavioral.push({
            probe: "hover-click-stick",
            slug,
            triggerFound: false,
            fastOpened: false,
          });
        } else {
          // Sub-check A: <500ms fast click promotes hover-open to click-owned stick
          await page.mouse.move(trig.cx, trig.cy);
          const fastOpened = await waitForOverlayState(overlaySel, true, 1500, 20);
          const fastOpenDetectedAt = Date.now();
          let fastElapsedMs = null;
          let stuckAfterFastClick = false;
          let survivedLeaveAfterFastClick = false;
          let closedOnSecondClick = false;

          if (fastOpened) {
            await page.mouse.click(trig.cx, trig.cy);
            fastElapsedMs = Date.now() - fastOpenDetectedAt;
            await wait(0.2);
            stuckAfterFastClick = await isOverlayVisible(overlaySel);
            await page.mouse.move(5, 5);
            await wait(0.6);
            survivedLeaveAfterFastClick = await isOverlayVisible(overlaySel);
            await page.mouse.move(trig.cx, trig.cy);
            await page.mouse.click(trig.cx, trig.cy);
            closedOnSecondClick = await waitForOverlayState(overlaySel, false, 1500, 25);
          }

          // Clean closed + neutral focus reset between sub-checks
          await page.mouse.move(5, 5);
          await page.mouse.click(5, 5);
          const resetClosed = await waitForOverlayState(overlaySel, false, 1500, 25);
          if (!resetClosed) {
            await page.keyboard.press("Escape");
            await waitForOverlayState(overlaySel, false, 1000, 25);
          }
          await wait(0.2);

          // Sub-check B: >=500ms patient click closes cleanly
          await page.mouse.move(trig.cx, trig.cy);
          const patientOpened = await waitForOverlayState(overlaySel, true, 1500, 20);
          let patientClosedOnClick = false;
          if (patientOpened) {
            await wait(0.6);
            await page.mouse.click(trig.cx, trig.cy);
            patientClosedOnClick = await waitForOverlayState(overlaySel, false, 1500, 25);
          }

          await page.evaluate(() => {
            const el = document.querySelector("[data-qa-hover-trigger='1']");
            if (el) el.removeAttribute("data-qa-hover-trigger");
          });
          await resetHoverProbeState(overlaySel);
          out.behavioral.push({
            probe: "hover-click-stick",
            slug,
            triggerFound: true,
            fastOpened,
            fastElapsedMs,
            stuckAfterFastClick,
            survivedLeaveAfterFastClick,
            closedOnSecondClick,
            resetClosed,
            patientOpened,
            patientClosedOnClick,
          });
        }
      }

      // Probe 8: PreviewCard Trigger Click (temporary preventDefault guard on <a target="_blank"> stays open)
      if (needProbePreviewCardTriggerClick) {
        const overlaySel = getFocusOverlaySel(cfg.component, "preview-card-trigger-click");
        await resetHoverProbeState(overlaySel);
        const trig = await locateHoverTrigger(cfg.component, "data-qa-pc-trigger");
        if (!trig.found) {
          out.behavioral.push({
            probe: "preview-card-trigger-click",
            slug,
            triggerFound: false,
            overlayOpened: false,
          });
        } else {
          await page.evaluate(() => {
            const el = document.querySelector("[data-qa-pc-trigger='1']");
            if (!el) return;
            const state = { prevented: false, handler: null };
            state.handler = (e) => {
              e.preventDefault();
              state.prevented = true;
            };
            el.addEventListener("click", state.handler);
            window.__qaPreviewCardClickGuard = state;
          });

          let overlayOpened = false;
          let stayedOpenAfterClick = false;
          let clickPrevented = false;
          let closedOnLeave = false;
          try {
            await page.mouse.move(trig.cx, trig.cy);
            overlayOpened = await waitForOverlayState(overlaySel, true, 1500, 25);
            if (overlayOpened) {
              await wait(0.15);
              await page.mouse.click(trig.cx, trig.cy);
              await wait(0.35);
              stayedOpenAfterClick = await isOverlayVisible(overlaySel);
            }
          } finally {
            clickPrevented = await page.evaluate(() => {
              const el = document.querySelector("[data-qa-pc-trigger='1']");
              const state = window.__qaPreviewCardClickGuard || null;
              if (el && state && state.handler) {
                el.removeEventListener("click", state.handler);
              }
              if (el) el.removeAttribute("data-qa-pc-trigger");
              delete window.__qaPreviewCardClickGuard;
              return Boolean(state && state.prevented);
            });
          }

          await page.mouse.move(5, 5);
          closedOnLeave = await waitForOverlayState(overlaySel, false, 1500, 25);
          await resetHoverProbeState(overlaySel);
          out.behavioral.push({
            probe: "preview-card-trigger-click",
            slug,
            triggerFound: true,
            overlayOpened,
            clickPrevented,
            stayedOpenAfterClick,
            closedOnLeave,
          });
        }
      }

      // Probe 9: Nested-Submenu Clipping/Snap + Real-Pointer Hover-Bridge
      if (needProbeNestedSubmenuHover) {
        await page.mouse.move(5, 5);
        await wait(0.25);

        const outerTrig = await page.evaluate(() => {
          const el = document.querySelector(
            "[data-monoxus-navigation-menu-trigger]:not([disabled]), [data-navigation-menu-trigger]:not([disabled])"
          );
          if (!el) return { found: false };
          const r = el.getBoundingClientRect();
          if (r.width <= 0 || r.height <= 0) return { found: false };
          return {
            found: true,
            cx: Number((r.left + r.width / 2).toFixed(2)),
            cy: Number((r.top + r.height / 2).toFixed(2)),
          };
        });

        if (!outerTrig.found) {
          out.behavioral.push({
            probe: "nested-submenu-hover",
            slug,
            outerTriggerFound: false,
          });
        } else {
          await page.mouse.move(outerTrig.cx, outerTrig.cy);

          const waitForOpenPositioners = async (minCount, timeoutMs = 1200) => {
            const deadline = Date.now() + timeoutMs;
            while (Date.now() < deadline) {
              const ids = await page.evaluate(() => {
                return Array.from(document.querySelectorAll("div[data-open][data-side]"))
                  .filter((el) => {
                    if (!el.querySelector("[data-monoxus-navigation-menu-viewport]")) return false;
                    const r = el.getBoundingClientRect();
                    return r.width > 0 && r.height > 0;
                  })
                  .map((el) => el.id || "");
              });
              if (ids.length >= minCount) return ids;
              await wait(0.025);
            }
            return [];
          };

          const outerIds = await waitForOpenPositioners(1, 1200);
          if (outerIds.length < 1) {
            out.behavioral.push({
              probe: "nested-submenu-hover",
              slug,
              outerTriggerFound: true,
              outerOpened: false,
            });
          } else {
            const outerPosId = outerIds[0];
            await wait(0.2);
            const nestedTrig = await page.evaluate(({ posId }) => {
              const outerPos = posId ? document.getElementById(posId) : null;
              if (!outerPos) return { found: false };
              const el = outerPos.querySelector(
                "[data-monoxus-navigation-menu-trigger]:not([disabled]), [data-navigation-menu-trigger]:not([disabled])"
              );
              if (!el) return { found: false };
              const r = el.getBoundingClientRect();
              if (r.width <= 0 || r.height <= 0) return { found: false };
              return {
                found: true,
                cx: Number((r.left + r.width / 2).toFixed(2)),
                cy: Number((r.top + r.height / 2).toFixed(2)),
              };
            }, { posId: outerPosId });

            if (!nestedTrig.found) {
              out.behavioral.push({
                probe: "nested-submenu-hover",
                slug,
                outerTriggerFound: true,
                outerOpened: true,
                nestedTriggerFound: false,
              });
            } else {
              await page.mouse.move(nestedTrig.cx, nestedTrig.cy);
              const bothIds = await waitForOpenPositioners(2, 1200);
              const nestedPosId = bothIds.find((id) => id && id !== outerPosId) || "";
              if (!nestedPosId) {
                out.behavioral.push({
                  probe: "nested-submenu-hover",
                  slug,
                  outerTriggerFound: true,
                  outerOpened: true,
                  nestedTriggerFound: true,
                  nestedOpened: false,
                });
              } else {
                await wait(0.15);
                const snap150 = await page.evaluate(({ outerId, nestedId }) => {
                  const outerPos = document.getElementById(outerId);
                  const nestedPos = document.getElementById(nestedId);
                  if (!outerPos || !nestedPos) return null;
                  const outerVp = outerPos.querySelector("[data-monoxus-navigation-menu-viewport]");
                  const nestedVp = nestedPos.querySelector("[data-monoxus-navigation-menu-viewport]");
                  const nestedContent = nestedPos.querySelector("[data-monoxus-navigation-menu-content]");
                  const nestedPopup = nestedPos.querySelector("nav[data-open][data-side]") || nestedVp;
                  const vpRect = nestedVp ? nestedVp.getBoundingClientRect() : null;
                  const cRect = nestedContent ? nestedContent.getBoundingClientRect() : null;
                  const pRect = nestedPopup ? nestedPopup.getBoundingClientRect() : null;
                  return {
                    nestedOffsetParentOutsideOuterViewport: Boolean(
                      outerVp &&
                        nestedPos.offsetParent !== outerVp &&
                        !outerVp.contains(nestedPos.offsetParent)
                    ),
                    nestedPositionerOutsideOuterPositioner: Boolean(!outerPos.contains(nestedPos)),
                    contentRight: cRect ? Number(cRect.right.toFixed(2)) : NaN,
                    viewportRight: vpRect ? Number(vpRect.right.toFixed(2)) : NaN,
                    width: nestedPopup ? Number(nestedPopup.offsetWidth.toFixed(2)) : NaN,
                  };
                }, { outerId: outerPosId, nestedId: nestedPosId });

                await wait(0.35);
                const snap500 = await page.evaluate(({ outerId, nestedId }) => {
                  const outerPos = document.getElementById(outerId);
                  const nestedPos = document.getElementById(nestedId);
                  if (!outerPos || !nestedPos) return null;
                  const nestedVp = nestedPos.querySelector("[data-monoxus-navigation-menu-viewport]");
                  const nestedContent = nestedPos.querySelector("[data-monoxus-navigation-menu-content]");
                  const nestedPopup = nestedPos.querySelector("nav[data-open][data-side]") || nestedVp;
                  const vpRect = nestedVp ? nestedVp.getBoundingClientRect() : null;
                  const cRect = nestedContent ? nestedContent.getBoundingClientRect() : null;
                  const posRect = nestedPos.getBoundingClientRect();
                  const trigEl = outerPos.querySelector(
                    "[data-monoxus-navigation-menu-trigger]:not([disabled]), [data-navigation-menu-trigger]:not([disabled])"
                  );
                  const tRect = trigEl ? trigEl.getBoundingClientRect() : null;
                  return {
                    contentRight: cRect ? Number(cRect.right.toFixed(2)) : NaN,
                    viewportRight: vpRect ? Number(vpRect.right.toFixed(2)) : NaN,
                    width: nestedPopup ? Number(nestedPopup.offsetWidth.toFixed(2)) : NaN,
                    nestedCx: Number((posRect.left + posRect.width / 2).toFixed(2)),
                    nestedCy: Number((posRect.top + posRect.height / 2).toFixed(2)),
                    trigCx: tRect ? Number((tRect.left + tRect.width / 2).toFixed(2)) : NaN,
                    trigCy: tRect ? Number((tRect.top + tRect.height / 2).toFixed(2)) : NaN,
                  };
                }, { outerId: outerPosId, nestedId: nestedPosId });

                let bothOpenAfterPointerTransit = false;
                let bothClosedAfterBlankLeave = false;
                if (snap500 && Number.isFinite(snap500.nestedCx) && Number.isFinite(snap500.nestedCy)) {
                  if (Number.isFinite(snap500.trigCx) && Number.isFinite(snap500.trigCy)) {
                    await page.mouse.move(snap500.trigCx, snap500.trigCy);
                  }
                  await page.mouse.move(snap500.nestedCx, snap500.nestedCy);
                  await wait(0.3);
                  bothOpenAfterPointerTransit = await page.evaluate(({ outerId, nestedId }) => {
                    const o = document.getElementById(outerId);
                    const n = document.getElementById(nestedId);
                    const isOpen = (el) =>
                      Boolean(
                        el &&
                          el.hasAttribute("data-open") &&
                          el.getBoundingClientRect().width > 0
                      );
                    return isOpen(o) && isOpen(n);
                  }, { outerId: outerPosId, nestedId: nestedPosId });

                  await page.mouse.move(5, 5);
                  await wait(0.3);
                  bothClosedAfterBlankLeave = await page.evaluate(({ outerId, nestedId }) => {
                    const o = document.getElementById(outerId);
                    const n = document.getElementById(nestedId);
                    const isClosed = (el) => !el || !el.hasAttribute("data-open");
                    return isClosed(o) && isClosed(n);
                  }, { outerId: outerPosId, nestedId: nestedPosId });
                }

                // Report worst right-edge clipping across t=150ms and t=500ms samples
                const overflow150 =
                  snap150 && Number.isFinite(snap150.contentRight) && Number.isFinite(snap150.viewportRight)
                    ? snap150.contentRight - snap150.viewportRight
                    : -Infinity;
                const overflow500 =
                  snap500 && Number.isFinite(snap500.contentRight) && Number.isFinite(snap500.viewportRight)
                    ? snap500.contentRight - snap500.viewportRight
                    : -Infinity;
                const worstSnap = overflow150 >= overflow500 ? snap150 : snap500;

                out.behavioral.push({
                  probe: "nested-submenu-hover",
                  slug,
                  outerTriggerFound: true,
                  outerOpened: true,
                  nestedTriggerFound: true,
                  nestedOpened: true,
                  nestedOffsetParentOutsideOuterViewport: Boolean(
                    snap150 && snap150.nestedOffsetParentOutsideOuterViewport
                  ),
                  nestedPositionerOutsideOuterPositioner: Boolean(
                    snap150 && snap150.nestedPositionerOutsideOuterPositioner
                  ),
                  contentRight: worstSnap ? worstSnap.contentRight : NaN,
                  viewportRight: worstSnap ? worstSnap.viewportRight : NaN,
                  widthAt150ms: snap150 ? snap150.width : NaN,
                  widthAt500ms: snap500 ? snap500.width : NaN,
                  bothOpenAfterPointerTransit,
                  bothClosedAfterBlankLeave,
                });
              }
            }
          }
        }
      }
      // Probe 10: Wave 9 Forms & Selection Behavioral Probes
      if (needProbeCheckbox) {
        const cbSample = await page.evaluate(async ({ storySlug }) => {
          const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
          const cbs = Array.from(document.querySelectorAll("[role='checkbox']"));
          if (cbs.length === 0) {
            return { probe: "checkbox-interaction", slug: storySlug, found: false, checks: {} };
          }
          const checks = {};
          if (storySlug === "checkbox") {
            const cb = cbs[0];
            checks.initialChecked = cb.getAttribute("aria-checked") === "true" && cb.hasAttribute("data-checked");
            checks.initialIndicator = Boolean(cb.querySelector("[data-checkbox-indicator]"));
            cb.click();
            await sleep(80);
            checks.afterClickUnchecked =
              cb.getAttribute("aria-checked") === "false" &&
              cb.hasAttribute("data-unchecked") &&
              !cb.hasAttribute("data-checked");
            checks.afterClickNoIndicator = !cb.querySelector("[data-checkbox-indicator]");
            cb.focus();
            cb.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true }));
            await sleep(50);
            checks.enterDoesNotToggle = cb.getAttribute("aria-checked") === "false";
            cb.click();
            await sleep(80);
            checks.restoredChecked = cb.getAttribute("aria-checked") === "true";
          } else if (storySlug === "checkbox-group") {
            const group = document.querySelector("[role='group']");
            checks.hasGroupAndLabel = Boolean(group && group.getAttribute("aria-labelledby"));
            checks.initialOneChecked = cbs.filter((el) => el.getAttribute("aria-checked") === "true").length === 1;
            if (cbs[1]) {
              cbs[1].click();
              await sleep(80);
            }
            checks.afterClickTwoChecked = cbs.filter((el) => el.getAttribute("aria-checked") === "true").length === 2;
          } else if (storySlug === "checkbox-parent") {
            const parent = document.querySelector("[role='checkbox'][data-parent]");
            const children = cbs.filter((el) => !el.hasAttribute("data-parent"));
            checks.hasParentAndControls = Boolean(parent && parent.getAttribute("aria-controls") && children.length === 3);
            if (children[0] && parent) {
              children[0].click();
              await sleep(80);
              checks.partialIndeterminate =
                parent.getAttribute("aria-checked") === "mixed" &&
                parent.hasAttribute("data-indeterminate") &&
                !parent.hasAttribute("data-checked") &&
                !parent.hasAttribute("data-unchecked");
              parent.click();
              await sleep(80);
              checks.parentChecksAll =
                parent.getAttribute("aria-checked") === "true" &&
                parent.hasAttribute("data-checked") &&
                children.every((el) => el.getAttribute("aria-checked") === "true");
              parent.click();
              await sleep(80);
              checks.parentUnchecksAll =
                parent.getAttribute("aria-checked") === "false" &&
                parent.hasAttribute("data-unchecked") &&
                children.every((el) => el.getAttribute("aria-checked") === "false");
              parent.click();
              await sleep(80);
              checks.parentRestoresMixed = parent.getAttribute("aria-checked") === "mixed";
            }
          } else if (storySlug === "checkbox-nested-parent") {
            const parents = Array.from(document.querySelectorAll("[role='checkbox'][data-parent]"));
            const children = cbs.filter((el) => !el.hasAttribute("data-parent"));
            checks.hasTwoParents = parents.length === 2 && children.length >= 6;
            const innerChild = children[2];
            if (innerChild && parents.length === 2) {
              innerChild.click();
              await sleep(80);
              checks.bothParentsMixed =
                parents[0].getAttribute("aria-checked") === "mixed" &&
                parents[1].getAttribute("aria-checked") === "mixed";
              parents[1].click();
              await sleep(80);
              checks.innerParentChecksAll = parents[1].getAttribute("aria-checked") === "true";
              parents[0].click();
              await sleep(80);
              checks.outerParentChecksAll = parents[0].getAttribute("aria-checked") === "true";
            }
          }
          return { probe: "checkbox-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(cbSample);
      }

      if (needProbeRadioGroup) {
        const rgSample = await page.evaluate(async ({ storySlug }) => {
          const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
          const group = document.querySelector("[role='radiogroup']");
          const items = Array.from(document.querySelectorAll("[role='radio']"));
          if (!group || items.length < 3) {
            return { probe: "radio-group-interaction", slug: storySlug, found: false, checks: {} };
          }
          const checks = {
            hasAriaLabelledby: Boolean(group.getAttribute("aria-labelledby")),
            initialCheckedFirst:
              items[0].getAttribute("aria-checked") === "true" &&
              items[0].hasAttribute("data-checked"),
            singleTabStop: items.filter((el) => el.getAttribute("tabindex") === "0").length === 1,
          };
          items[1].click();
          await sleep(80);
          checks.clickSelectsSecond =
            items[1].getAttribute("aria-checked") === "true" &&
            items[0].getAttribute("aria-checked") === "false" &&
            items[0].hasAttribute("data-unchecked");
          items[1].focus();
          items[1].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true, cancelable: true }));
          await sleep(80);
          checks.arrowDownSelectsThird = items[2].getAttribute("aria-checked") === "true";
          items[2].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true, cancelable: true }));
          await sleep(80);
          checks.arrowDownWrapsFirst = items[0].getAttribute("aria-checked") === "true";
          return { probe: "radio-group-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(rgSample);
      }

      if (needProbeSwitch) {
        const swSample = await page.evaluate(async ({ storySlug }) => {
          const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
          const sw = document.querySelector("[role='switch']");
          const thumb = sw ? sw.querySelector("[data-switch-thumb]") : null;
          if (!sw || !thumb) {
            return { probe: "switch-interaction", slug: storySlug, found: false, checks: {} };
          }
          const leftChecked = thumb.getBoundingClientRect().left;
          const checks = {
            initialChecked:
              sw.getAttribute("aria-checked") === "true" &&
              sw.hasAttribute("data-checked") &&
              thumb.hasAttribute("data-checked"),
          };
          sw.click();
          await sleep(220);
          const leftUnchecked = thumb.getBoundingClientRect().left;
          checks.afterClickUnchecked =
            sw.getAttribute("aria-checked") === "false" &&
            sw.hasAttribute("data-unchecked") &&
            thumb.hasAttribute("data-unchecked");
          checks.thumbTranslatedLeft = leftUnchecked < leftChecked;
          sw.click();
          await sleep(220);
          checks.restoredChecked = sw.getAttribute("aria-checked") === "true";
          return { probe: "switch-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(swSample);
      }

      if (needProbeToggle) {
        const tgSample = await page.evaluate(async ({ storySlug }) => {
          const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
          const btn = document.querySelector("[data-toggle-root], button[aria-pressed]");
          if (!btn) {
            return { probe: "toggle-interaction", slug: storySlug, found: false, checks: {} };
          }
          const checks = {
            initialUnpressed:
              btn.getAttribute("aria-pressed") === "false" && !btn.hasAttribute("data-pressed"),
          };
          btn.click();
          await sleep(80);
          checks.afterClickPressed =
            btn.getAttribute("aria-pressed") === "true" && btn.hasAttribute("data-pressed");
          btn.click();
          await sleep(80);
          checks.afterSecondClickUnpressed =
            btn.getAttribute("aria-pressed") === "false" && !btn.hasAttribute("data-pressed");
          return { probe: "toggle-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(tgSample);
      }

      if (needProbeToggleGroup) {
        const tggSample = await page.evaluate(async ({ storySlug }) => {
          const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
          const group = document.querySelector("[role='group']");
          const btns = group ? Array.from(group.querySelectorAll("button[aria-pressed]")) : [];
          if (!group || btns.length < 3) {
            return { probe: "toggle-group-interaction", slug: storySlug, found: false, checks: {} };
          }
          const checks = {
            baseUiGroupSemantics:
              !group.hasAttribute("aria-orientation") &&
              btns.every((b) => b.getAttribute("role") !== "radio" && !b.hasAttribute("aria-checked")),
            singleTabStop: btns.filter((b) => b.getAttribute("tabindex") === "0").length === 1,
          };
          if (storySlug === "toggle-group") {
            checks.notMultiple = !group.hasAttribute("data-multiple");
            checks.initialFirstPressed =
              btns[0].getAttribute("aria-pressed") === "true" && btns[0].hasAttribute("data-pressed");
            btns[1].click();
            await sleep(80);
            checks.clickSecondSwitches =
              btns[1].getAttribute("aria-pressed") === "true" &&
              btns[0].getAttribute("aria-pressed") === "false";
            btns[1].click();
            await sleep(80);
            checks.clickSecondDeselects = btns.every((b) => b.getAttribute("aria-pressed") === "false");
          } else {
            checks.hasDataMultiple = group.hasAttribute("data-multiple");
            checks.initialTwoPressed =
              btns[0].getAttribute("aria-pressed") === "true" &&
              btns[1].getAttribute("aria-pressed") === "true" &&
              btns[2].getAttribute("aria-pressed") === "false";
            btns[2].click();
            await sleep(80);
            checks.clickThirdAllPressed = btns.every((b) => b.getAttribute("aria-pressed") === "true");
            btns[0].click();
            await sleep(80);
            checks.clickFirstUnpressesOnlyFirst =
              btns[0].getAttribute("aria-pressed") === "false" &&
              btns[1].getAttribute("aria-pressed") === "true" &&
              btns[2].getAttribute("aria-pressed") === "true";
          }
          return { probe: "toggle-group-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(tggSample);
      }

      if (needProbeField) {
        if (slug === "field") {
          const pre = await page.evaluate(() => {
            const label = document.querySelector("[data-monoxus-field-label]");
            const input = document.querySelector("[data-monoxus-field-control]");
            const desc = document.querySelector("[data-monoxus-field-description]");
            if (!label || !input || !desc) {
              return { found: false };
            }
            const rect = input.getBoundingClientRect();
            return {
              found: true,
              cx: rect.left + rect.width / 2,
              cy: rect.top + rect.height / 2,
              checks: {
                labelForMatchesInputId: label.getAttribute("for") === input.id && Boolean(input.id),
                initialDescribedByHasDescOnly:
                  (input.getAttribute("aria-describedby") || "").includes(desc.id) &&
                  !document.querySelector("[data-monoxus-field-error]"),
              },
            };
          });
          if (!pre.found) {
            out.behavioral.push({ probe: "field-interaction", slug, found: false, checks: {} });
          } else {
            // Use real pointer focus + outside click so Chromium fires native focus/blur even in background tabs.
            await page.mouse.move(pre.cx, pre.cy);
            await page.mouse.click(pre.cx, pre.cy);
            await page.waitForTimeout(80);
            await page.mouse.move(5, 5);
            await page.mouse.click(5, 5);
            await page.waitForTimeout(150);
            const errorAppearsOnEmptyBlur = await page.evaluate(() => {
              const input = document.querySelector("[data-monoxus-field-control]");
              const err = document.querySelector("[data-monoxus-field-error]");
              return Boolean(
                input &&
                  err &&
                  err.textContent.includes("Please enter your name") &&
                  input.getAttribute("aria-invalid") === "true" &&
                  (input.getAttribute("aria-describedby") || "").includes(err.id)
              );
            });
            out.behavioral.push({
              probe: "field-interaction",
              slug,
              found: true,
              checks: { ...pre.checks, errorAppearsOnEmptyBlur },
            });
          }
        } else {
          const fldSample = await page.evaluate(({ storySlug }) => {
            const fieldset = document.querySelector("fieldset[data-monoxus-field-set]");
            const legend = document.querySelector("[data-monoxus-field-legend]");
            const inputs = Array.from(document.querySelectorAll("[data-monoxus-field-control]"));
            if (!fieldset || !legend || inputs.length < 2) {
              return { probe: "field-interaction", slug: storySlug, found: false, checks: {} };
            }
            const checks = {
              fieldsetLabelledByLegend:
                Boolean(legend.id) && fieldset.getAttribute("aria-labelledby") === legend.id,
              distinctInputIds: Boolean(inputs[0].id && inputs[1].id && inputs[0].id !== inputs[1].id),
            };
            return { probe: "field-interaction", slug: storySlug, found: true, checks };
          }, { storySlug: slug });
          out.behavioral.push(fldSample);
        }
      }

      if (needProbeLabel) {
        const lblSample = await page.evaluate(async ({ storySlug }) => {
          const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
          const label = document.querySelector("[data-label-root]");
          const input = document.getElementById("label-demo-input");
          if (!label || !input) {
            return { probe: "label-interaction", slug: storySlug, found: false, checks: {} };
          }
          const checks = {
            forMatchesInputId: label.getAttribute("for") === "label-demo-input",
          };
          label.click();
          await sleep(60);
          checks.clickFocusesInput = document.activeElement === input;
          return { probe: "label-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(lblSample);
      }

      if (needProbeSlider) {
        const pre = await page.evaluate(({ storySlug }) => {
          const thumbs = Array.from(document.querySelectorAll("[role='slider']"));
          const track = document.querySelector("[data-monoxus-slider-track]");
          const indicator = document.querySelector("[data-monoxus-slider-indicator]");
          if (thumbs.length === 0 || !track) {
            return { found: false };
          }
          const thumbRect = thumbs[0].getBoundingClientRect();
          const trackRect = track.getBoundingClientRect();
          return {
            found: true,
            storySlug,
            thumbCount: thumbs.length,
            thumbCx: thumbRect.left + thumbRect.width / 2,
            thumbCy: thumbRect.top + thumbRect.height / 2,
            trackLeft: trackRect.left,
            trackRight: trackRect.right,
            trackWidth: trackRect.width,
            trackTop: trackRect.top,
            trackBottom: trackRect.bottom,
            trackHeight: trackRect.height,
            hasIndicator: Boolean(indicator),
            initialNow: Number(thumbs[0].getAttribute("aria-valuenow")),
            initialMin: Number(thumbs[0].getAttribute("aria-valuemin")),
            initialMax: Number(thumbs[0].getAttribute("aria-valuemax")),
            initialLeft: thumbRect.left,
            initialTop: thumbRect.top,
            orientation: thumbs[0].getAttribute("aria-orientation") || "horizontal",
          };
        }, { storySlug: slug });

        if (!pre.found) {
          out.behavioral.push({ probe: "slider-interaction", slug, found: false, checks: {} });
        } else if (slug === "slider") {
          const checks = {
            initialValueIs25: pre.initialNow === 25,
            boundsZeroToHundred: pre.initialMin === 0 && pre.initialMax === 100,
            indicatorRendered: pre.hasIndicator,
          };
          // Focus thumb and test keyboard stepping
          await page.mouse.click(pre.thumbCx, pre.thumbCy);
          await page.waitForTimeout(80);
          await page.keyboard.press("ArrowRight");
          await page.waitForTimeout(80);
          const afterArrowRight = await page.evaluate(() => {
            const t = document.querySelector("[role='slider']");
            return { now: Number(t?.getAttribute("aria-valuenow")), left: t?.getBoundingClientRect().left ?? 0 };
          });
          checks.arrowRightIncrements = afterArrowRight.now === 26 && afterArrowRight.left >= pre.initialLeft;
          await page.keyboard.press("Home");
          await page.waitForTimeout(80);
          const afterHome = await page.evaluate(() => Number(document.querySelector("[role='slider']")?.getAttribute("aria-valuenow")));
          checks.homeJumpsToMin = afterHome === 0;
          await page.keyboard.press("End");
          await page.waitForTimeout(80);
          const afterEnd = await page.evaluate(() => Number(document.querySelector("[role='slider']")?.getAttribute("aria-valuenow")));
          checks.endJumpsToMax = afterEnd === 100;
          // Real mouse drag to middle of track
          const startX = pre.trackRight - 2;
          const midX = pre.trackLeft + pre.trackWidth * 0.5;
          const cy = pre.trackTop + pre.trackHeight / 2;
          await page.mouse.move(startX, cy);
          await page.mouse.down();
          await page.mouse.move(midX, cy, { steps: 6 });
          await page.mouse.up();
          await page.waitForTimeout(100);
          const afterDrag = await page.evaluate(() => Number(document.querySelector("[role='slider']")?.getAttribute("aria-valuenow")));
          checks.mouseDragUpdatesValue = Number.isFinite(afterDrag) && afterDrag >= 35 && afterDrag <= 65;
          out.behavioral.push({ probe: "slider-interaction", slug, found: true, checks });
        } else if (slug === "slider-range-slider") {
          const sample = await page.evaluate(() => {
            const thumbs = Array.from(document.querySelectorAll("[role='slider']"));
            const indicator = document.querySelector("[data-monoxus-slider-indicator]");
            if (thumbs.length !== 2 || !indicator) return { ok: false };
            const v0 = Number(thumbs[0].getAttribute("aria-valuenow"));
            const v1 = Number(thumbs[1].getAttribute("aria-valuenow"));
            const r0 = thumbs[0].getBoundingClientRect();
            const r1 = thumbs[1].getBoundingClientRect();
            const indRect = indicator.getBoundingClientRect();
            return {
              ok: true,
              checks: {
                twoThumbsPresent: thumbs.length === 2,
                initialValues25And45: v0 === 25 && v1 === 45,
                secondThumbRightOfFirst: r1.left > r0.left,
                indicatorPositiveWidth: indRect.width > 0,
              },
            };
          });
          out.behavioral.push({
            probe: "slider-interaction",
            slug,
            found: Boolean(sample.ok),
            checks: sample.checks || {},
          });
        } else if (slug === "slider-steps") {
          await page.mouse.click(pre.thumbCx, pre.thumbCy);
          await page.waitForTimeout(80);
          await page.keyboard.press("ArrowRight");
          await page.waitForTimeout(80);
          const afterStep = await page.evaluate(() => ({
            now: Number(document.querySelector("[role='slider']")?.getAttribute("aria-valuenow")),
            valueText: (document.querySelector("[data-monoxus-slider-value]")?.textContent || "").trim(),
          }));
          await page.keyboard.press("PageUp");
          await page.waitForTimeout(80);
          const afterLarge = await page.evaluate(() => ({
            now: Number(document.querySelector("[role='slider']")?.getAttribute("aria-valuenow")),
            valueText: (document.querySelector("[data-monoxus-slider-value]")?.textContent || "").trim(),
          }));
          out.behavioral.push({
            probe: "slider-interaction",
            slug,
            found: true,
            checks: {
              initialValue400: pre.initialNow === 400,
              bounds100To900: pre.initialMin === 100 && pre.initialMax === 900,
              arrowRightAdds100: afterStep.now === 500 && afterStep.valueText === "500",
              pageUpAddsLargeStep200: afterLarge.now === 700 && afterLarge.valueText === "700",
            },
          });
        } else if (slug === "slider-marks") {
          const sample = await page.evaluate(() => {
            const marks = Array.from(document.querySelectorAll("[data-monoxus-slider-mark]"));
            const markLefts = marks.map((m) => Math.round(m.getBoundingClientRect().left));
            const uniqueMarkLefts = new Set(markLefts);
            const marksAriaHidden = marks.every((m) => m.getAttribute("aria-hidden") === "true");
            const labels = Array.from(document.querySelectorAll("[data-monoxus-slider-mark-label]"));
            const labelLefts = labels.map((l) => Math.round(l.getBoundingClientRect().left));
            const uniqueLabelLefts = new Set(labelLefts);
            return {
              found: marks.length === 5 && labels.length === 5,
              checks: {
                fiveMarksRendered: marks.length === 5,
                distinctMarkPositions: uniqueMarkLefts.size === 5,
                marksAriaHidden,
                fiveMarkLabelsRendered: labels.length === 5,
                distinctMarkLabelPositions: uniqueLabelLefts.size === 5,
              },
            };
          });
          out.behavioral.push({
            probe: "slider-interaction",
            slug,
            found: sample.found,
            checks: sample.checks,
          });
        } else if (slug === "slider-edge-alignment") {
          await page.mouse.click(pre.thumbCx, pre.thumbCy);
          await page.waitForTimeout(80);
          await page.keyboard.press("Home");
          await page.waitForTimeout(80);
          const atMin = await page.evaluate(() => {
            const t = document.querySelector("[role='slider']")?.getBoundingClientRect();
            const tr = document.querySelector("[data-monoxus-slider-track]")?.getBoundingClientRect();
            return Boolean(t && tr && t.left >= tr.left - 2);
          });
          await page.keyboard.press("End");
          await page.waitForTimeout(80);
          const atMax = await page.evaluate(() => {
            const t = document.querySelector("[role='slider']")?.getBoundingClientRect();
            const tr = document.querySelector("[data-monoxus-slider-track]")?.getBoundingClientRect();
            return Boolean(t && tr && t.right <= tr.right + 2);
          });
          out.behavioral.push({
            probe: "slider-interaction",
            slug,
            found: true,
            checks: {
              thumbContainedAtMin: atMin,
              thumbContainedAtMax: atMax,
            },
          });
        } else if (slug === "slider-vertical") {
          await page.mouse.click(pre.thumbCx, pre.thumbCy);
          await page.waitForTimeout(80);
          await page.keyboard.press("ArrowUp");
          await page.waitForTimeout(80);
          const afterUp = await page.evaluate(() => {
            const t = document.querySelector("[role='slider']");
            return {
              now: Number(t?.getAttribute("aria-valuenow")),
              top: t?.getBoundingClientRect().top ?? 0,
              dataOrient: t?.getAttribute("data-orientation") || "",
            };
          });
          out.behavioral.push({
            probe: "slider-interaction",
            slug,
            found: true,
            checks: {
              verticalOrientation: pre.orientation === "vertical" && afterUp.dataOrient === "vertical",
              initialValue35: pre.initialNow === 35,
              arrowUpIncreasesAndMovesUp: afterUp.now === 36 && afterUp.top <= pre.initialTop,
            },
          });
        }
      }

      if (needProbeOtpField) {
        const pre = await page.evaluate(() => {
          const root = document.querySelector("[data-monoxus-otp-field-root]");
          const input = root ? root.querySelector("input") : null;
          const cells = Array.from(document.querySelectorAll("[data-monoxus-otp-field-cell]"));
          const label = document.querySelector("label[for]");
          if (!root || !input || cells.length !== 6) {
            return { found: false };
          }
          const rect = cells[0].getBoundingClientRect();
          const labelRect = label ? label.getBoundingClientRect() : null;
          return {
            found: true,
            cellCx: rect.left + rect.width / 2,
            cellCy: rect.top + rect.height / 2,
            labelCx: labelRect ? labelRect.left + labelRect.width / 2 : null,
            labelCy: labelRect ? labelRect.top + labelRect.height / 2 : null,
            labelForMatchesInput: Boolean(label && label.getAttribute("for") === input.id),
            hasAriaDescribedBy: Boolean(input.getAttribute("aria-describedby")),
            hasSeparator: Boolean(document.querySelector("[data-monoxus-otp-field-separator]")),
          };
        });
        if (!pre.found) {
          out.behavioral.push({ probe: "otp-field-interaction", slug, found: false, checks: {} });
        } else if (slug === "otp-field") {
          const checks = {
            sixSlotsRendered: true,
            labelForMatchesInput: pre.labelForMatchesInput,
            hasAriaDescribedBy: pre.hasAriaDescribedBy,
          };
          if (pre.labelCx !== null && pre.labelCy !== null) {
            await page.mouse.click(pre.labelCx, pre.labelCy);
            await page.waitForTimeout(80);
            checks.labelClickFocusesInput = await page.evaluate(() => {
              const inp = document.querySelector("[data-monoxus-otp-field-root] input");
              return document.activeElement === inp;
            });
          }
          await page.mouse.click(pre.cellCx, pre.cellCy);
          await page.waitForTimeout(80);
          await page.keyboard.type("123456");
          await page.waitForTimeout(100);
          const afterType = await page.evaluate(() => {
            const cells = Array.from(document.querySelectorAll("[data-monoxus-otp-field-cell]"));
            return cells.map((c) => (c.textContent || "").trim()).join("");
          });
          checks.typingFillsSixSlots = afterType === "123456";
          await page.keyboard.press("Backspace");
          await page.waitForTimeout(80);
          const afterBackspace = await page.evaluate(() => {
            const cells = Array.from(document.querySelectorAll("[data-monoxus-otp-field-cell]"));
            return cells.map((c) => (c.textContent || "").trim()).join("");
          });
          checks.backspaceDeletesLastChar = afterBackspace === "12345";
          out.behavioral.push({ probe: "otp-field-interaction", slug, found: true, checks });
        } else if (slug === "otp-field-alphanumeric") {
          await page.mouse.click(pre.cellCx, pre.cellCy);
          await page.waitForTimeout(80);
          await page.keyboard.type("A7!C9@XZ");
          await page.waitForTimeout(100);
          const text = await page.evaluate(() =>
            Array.from(document.querySelectorAll("[data-monoxus-otp-field-cell]"))
              .map((c) => (c.textContent || "").trim())
              .join("")
          );
          out.behavioral.push({
            probe: "otp-field-interaction",
            slug,
            found: true,
            checks: {
              sixSlotsRendered: true,
              acceptsAlphanumericAndRejectsSymbols: text === "A7C9XZ",
            },
          });
        } else if (slug === "otp-field-grouped") {
          const sepPresent = await page.evaluate(() => {
            const sep = document.querySelector("[data-monoxus-otp-field-separator]");
            return Boolean(sep && sep.getAttribute("role") === "separator");
          });
          out.behavioral.push({
            probe: "otp-field-interaction",
            slug,
            found: true,
            checks: {
              sixSlotsRendered: true,
              separatorPresentBetweenGroups: pre.hasSeparator && sepPresent,
            },
          });
        } else if (slug === "otp-field-custom-sanitize") {
          await page.mouse.click(pre.cellCx, pre.cellCy);
          await page.waitForTimeout(80);
          await page.keyboard.type("ab12");
          await page.waitForTimeout(100);
          const upperText = await page.evaluate(() =>
            Array.from(document.querySelectorAll("[data-monoxus-otp-field-cell]"))
              .map((c) => (c.textContent || "").trim())
              .join("")
          );
          await page.keyboard.type("!");
          await page.waitForTimeout(100);
          const invalidFeedback = await page.evaluate(() => {
            const root = document.querySelector("[data-monoxus-otp-field-root]");
            const status = document.querySelector("[role='status'][aria-live='polite']");
            return {
              hasInvalidAttr: Boolean(root && root.hasAttribute("data-invalid")),
              hasFeedbackText: Boolean(status && (status.textContent || "").trim().length > 0),
            };
          });
          out.behavioral.push({
            probe: "otp-field-interaction",
            slug,
            found: true,
            checks: {
              normalizesToUppercase: upperText === "AB12",
              invalidCharSurfacesFeedback:
                invalidFeedback.hasInvalidAttr && invalidFeedback.hasFeedbackText,
            },
          });
        } else if (slug === "otp-field-password") {
          await page.mouse.click(pre.cellCx, pre.cellCy);
          await page.waitForTimeout(80);
          await page.keyboard.type("123");
          await page.waitForTimeout(100);
          const maskedText = await page.evaluate(() =>
            Array.from(document.querySelectorAll("[data-monoxus-otp-field-cell]"))
              .map((c) => (c.textContent || "").trim())
              .join("")
          );
          out.behavioral.push({
            probe: "otp-field-interaction",
            slug,
            found: true,
            checks: {
              sixSlotsRendered: true,
              obscuresEnteredCharacters: maskedText === "•••" && !maskedText.includes("1"),
            },
          });
        }
      }

      if (needProbeMeter) {
        const meterSample = await page.evaluate(({ storySlug }) => {
          const root = document.querySelector("[role='meter']");
          const label = document.querySelector("[data-meter-label]");
          const value = document.querySelector("[data-meter-value]");
          const track = document.querySelector("[data-meter-track]");
          const indicator = document.querySelector("[data-meter-indicator]");
          if (!root || !label || !value || !track || !indicator) {
            return { probe: "meter-interaction", slug: storySlug, found: false, checks: {} };
          }
          const trRect = track.getBoundingClientRect();
          const indRect = indicator.getBoundingClientRect();
          const checks = {
            ariaBoundsAndValue:
              root.getAttribute("aria-valuenow") === "24" &&
              root.getAttribute("aria-valuemin") === "0" &&
              root.getAttribute("aria-valuemax") === "100",
            labelLinkedViaAriaLabelledBy:
              Boolean(label.id) &&
              root.getAttribute("aria-labelledby") === label.id &&
              (label.textContent || "").includes("Storage Used"),
            valueDisplays24Percent: (value.textContent || "").trim() === "24%",
            indicatorWidthProportional: indRect.width > 0 && indRect.width < trRect.width,
          };
          return { probe: "meter-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(meterSample);
      }

      if (needProbeProgress) {
        const progSample = await page.evaluate(({ storySlug }) => {
          const root = document.querySelector("[role='progressbar']");
          const label = document.querySelector("[data-progress-label]");
          const value = document.querySelector("[data-progress-value]");
          const track = document.querySelector("[data-progress-track]");
          const indicator = document.querySelector("[data-progress-indicator]");
          if (!root || !label || !value || !track || !indicator) {
            return { probe: "progress-interaction", slug: storySlug, found: false, checks: {} };
          }
          const now = Number(root.getAttribute("aria-valuenow"));
          const trRect = track.getBoundingClientRect();
          const indRect = indicator.getBoundingClientRect();
          const checks = {
            ariaBoundsAndNumericValue:
              root.getAttribute("aria-valuemin") === "0" &&
              root.getAttribute("aria-valuemax") === "100" &&
              Number.isFinite(now) &&
              now >= 0 &&
              now <= 100,
            labelLinkedViaAriaLabelledBy:
              Boolean(label.id) &&
              root.getAttribute("aria-labelledby") === label.id &&
              (label.textContent || "").includes("Export data"),
            valueMatchesPercentage: (value.textContent || "").trim().endsWith("%"),
            indicatorWidthPositive: indRect.width > 0 && indRect.width <= trRect.width + 1,
          };
          return { probe: "progress-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(progSample);
      }

      if (needProbeAvatar) {
        const avatarSample = await page.evaluate(({ storySlug }) => {
          const roots = Array.from(document.querySelectorAll("[data-avatar-root]"));
          if (roots.length < 2) {
            return { probe: "avatar-interaction", slug: storySlug, found: false, checks: {} };
          }
          const r0 = roots[0].getBoundingClientRect();
          const r1 = roots[1].getBoundingClientRect();
          const img = roots[0].querySelector("img");
          const checks = {
            twoEqualCircularAvatars:
              r0.width > 0 &&
              Math.abs(r0.width - r0.height) <= 1 &&
              Math.abs(r0.width - r1.width) <= 1 &&
              Math.abs(r1.width - r1.height) <= 1,
            firstAvatarImageLoaded: Boolean(img && img.complete && img.naturalWidth > 0),
            secondAvatarRendersInitials: (roots[1].textContent || "").trim().length >= 2,
          };
          return { probe: "avatar-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(avatarSample);
      }

      if (needProbeSeparator) {
        const sepSample = await page.evaluate(({ storySlug }) => {
          const sep = document.querySelector("[role='separator']");
          const links = Array.from(document.querySelectorAll("nav a"));
          if (!sep || links.length < 6) {
            return { probe: "separator-interaction", slug: storySlug, found: false, checks: {} };
          }
          const sepRect = sep.getBoundingClientRect();
          const firstTop = links[0].getBoundingClientRect().top;
          const singleRow = links.every((a) => Math.abs(a.getBoundingClientRect().top - firstTop) <= 4);
          const checks = {
            verticalSemanticSeparator:
              sep.getAttribute("aria-orientation") === "vertical" &&
              sep.getAttribute("data-orientation") === "vertical",
            visibleBoundingBox: sepRect.width >= 1 && sepRect.height > 0,
            sixLinksOnSingleHorizontalRow: links.length === 6 && singleRow,
          };
          return { probe: "separator-interaction", slug: storySlug, found: true, checks };
        }, { storySlug: slug });
        out.behavioral.push(sepSample);
      }

      if (needProbeCommand) {
        if (slug === "command-dialog") {
          const trigger = await page.evaluate(() => {
            const btn = document.querySelector("main button, [data-slot='preview'] button, button");
            if (!btn) return null;
            const r = btn.getBoundingClientRect();
            return { cx: r.left + r.width / 2, cy: r.top + r.height / 2 };
          });
          if (!trigger) {
            out.behavioral.push({ probe: "command-interaction", slug, found: false, checks: {} });
          } else {
            await page.mouse.click(trigger.cx, trigger.cy);
            await page.waitForTimeout(250);
            const openState = await page.evaluate(() => {
              const dialog = document.querySelector("[data-command-dialog], [role='dialog']");
              const input = document.querySelector("[data-command-input]");
              return {
                dialogMounted: Boolean(dialog),
                inputFocused: Boolean(input && document.activeElement === input),
              };
            });
            await page.keyboard.type("prof");
            await page.waitForTimeout(120);
            const filteredCount = await page.evaluate(() =>
              Array.from(document.querySelectorAll("[data-command-item]")).filter(
                (el) => getComputedStyle(el).display !== "none" && !el.hidden
              ).length
            );
            await page.keyboard.press("Escape");
            await page.waitForTimeout(200);
            const closedAfterEsc = await page.evaluate(
              () => !document.querySelector("[data-command-dialog]")
            );
            out.behavioral.push({
              probe: "command-interaction",
              slug,
              found: openState.dialogMounted,
              checks: {
                dialogOpensOnTriggerClick: openState.dialogMounted,
                autoFocusesInput: openState.inputFocused,
                typingFiltersItems: filteredCount >= 1 && filteredCount < 4,
                escapeClosesDialog: closedAfterEsc,
              },
            });
          }
        } else {
          const pre = await page.evaluate(() => {
            const root = document.querySelector("[data-command-root]");
            const input = document.querySelector("[data-command-input]");
            const list = document.querySelector("[data-command-list]");
            const items = Array.from(document.querySelectorAll("[data-command-item]"));
            if (!root || !input || !list || items.length < 2) return { found: false };
            const r = input.getBoundingClientRect();
            return {
              found: true,
              cx: r.left + r.width / 2,
              cy: r.top + r.height / 2,
              rootRole: root.getAttribute("role") === "application",
              inputRoleAndControls:
                input.getAttribute("role") === "combobox" &&
                Boolean(input.getAttribute("aria-controls")),
              listRole: list.getAttribute("role") === "listbox",
              initialCount: items.length,
              initialSelected: document.querySelector("[data-command-item][data-selected]")?.getAttribute("data-value") || "",
            };
          });
          if (!pre.found) {
            out.behavioral.push({ probe: "command-interaction", slug, found: false, checks: {} });
          } else {
            await page.mouse.click(pre.cx, pre.cy);
            await page.waitForTimeout(80);
            await page.keyboard.press("ArrowDown");
            await page.waitForTimeout(80);
            const afterDown = await page.evaluate(() => ({
              selected: document.querySelector("[data-command-item][data-selected]")?.getAttribute("data-value") || "",
              activeDesc: document.querySelector("[data-command-input]")?.getAttribute("aria-activedescendant") || "",
            }));
            await page.keyboard.type("calc");
            await page.waitForTimeout(120);
            const afterFilter = await page.evaluate(() =>
              Array.from(document.querySelectorAll("[data-command-item]")).filter(
                (el) => getComputedStyle(el).display !== "none" && !el.hidden
              ).length
            );
            await page.keyboard.type("zzzzzz");
            await page.waitForTimeout(120);
            const emptyVisible = await page.evaluate(() => Boolean(document.querySelector("[data-command-empty]")));
            out.behavioral.push({
              probe: "command-interaction",
              slug,
              found: true,
              checks: {
                ariaRolesAndControls: pre.rootRole && pre.inputRoleAndControls && pre.listRole,
                arrowDownMovesSelection:
                  Boolean(afterDown.selected) &&
                  afterDown.selected !== pre.initialSelected &&
                  Boolean(afterDown.activeDesc),
                typingFiltersOptions: afterFilter >= 1 && afterFilter < pre.initialCount,
                unmatchedShowsEmptyState: emptyVisible,
              },
            });
          }
        }
      }

      if (needProbeCarousel) {
        const pre = await page.evaluate(() => {
          const region = document.querySelector("[role='region'][aria-roledescription='carousel']");
          const slides = Array.from(document.querySelectorAll("[role='group'][aria-roledescription='slide']"));
          const tabs = Array.from(document.querySelectorAll("[role='tablist'] [role='tab']"));
          const nextBtn = document.querySelector("button[aria-label='Next slide']");
          const playToggle = document.querySelector("button[data-playing], button[data-paused]");
          if (!region || slides.length < 2 || tabs.length < 2 || !nextBtn) {
            return { found: false };
          }
          const nr = nextBtn.getBoundingClientRect();
          const tr = tabs[tabs.length - 1].getBoundingClientRect();
          const pr = playToggle ? playToggle.getBoundingClientRect() : null;
          return {
            found: true,
            initialActiveIsZero: slides[0].hasAttribute("data-active"),
            offscreenSlideInert:
              slides[1].hasAttribute("inert") || slides[1].getAttribute("aria-hidden") === "true",
            nextCx: nr.left + nr.width / 2,
            nextCy: nr.top + nr.height / 2,
            lastTabCx: tr.left + tr.width / 2,
            lastTabCy: tr.top + tr.height / 2,
            playCx: pr ? pr.left + pr.width / 2 : null,
            playCy: pr ? pr.top + pr.height / 2 : null,
            lastIdx: slides.length - 1,
          };
        });
        if (!pre.found) {
          out.behavioral.push({ probe: "carousel-interaction", slug, found: false, checks: {} });
        } else {
          let afterToggle = null;
          if (pre.playCx !== null && pre.playCy !== null) {
            await page.mouse.click(pre.playCx, pre.playCy);
            await page.waitForTimeout(100);
            afterToggle = await page.evaluate(() => {
              const btn = Array.from(document.querySelectorAll("button")).find((b) =>
                (b.textContent || "").includes("Autoplay")
              );
              return Boolean(btn && !btn.hasAttribute("data-playing"));
            });
          }
          await page.mouse.click(pre.nextCx, pre.nextCy);
          await page.waitForTimeout(150);
          const afterNext = await page.evaluate(() => {
            const slides = Array.from(document.querySelectorAll("[role='group'][aria-roledescription='slide']"));
            const tabs = Array.from(document.querySelectorAll("[role='tablist'] [role='tab']"));
            return {
              slide1Active: Boolean(slides[1] && slides[1].hasAttribute("data-active")),
              tab1Selected: Boolean(tabs[1] && tabs[1].getAttribute("aria-selected") === "true"),
            };
          });
          await page.mouse.click(pre.lastTabCx, pre.lastTabCy);
          await page.waitForTimeout(150);
          const afterTab = await page.evaluate((idx) => {
            const slides = Array.from(document.querySelectorAll("[role='group'][aria-roledescription='slide']"));
            return Boolean(slides[idx] && slides[idx].hasAttribute("data-active"));
          }, pre.lastIdx);
          const checks = {
            initialSlideAndInert: pre.initialActiveIsZero && pre.offscreenSlideInert,
            nextAdvancesSlideAndTab: afterNext.slide1Active && afterNext.tab1Selected,
            indicatorClickJumpsSlide: afterTab,
          };
          if (afterToggle !== null) {
            checks.playToggleStopsAutoplay = afterToggle;
          }
          out.behavioral.push({ probe: "carousel-interaction", slug, found: true, checks });
        }
      }

      if (needProbePagination) {
        const pre = await page.evaluate(() => {
          const root = document.querySelector("nav[data-monoxus-pagination-root][role='navigation']");
          const prev = document.querySelector("[data-monoxus-pagination-prev]");
          const next = document.querySelector("[data-monoxus-pagination-next]");
          const pages = Array.from(document.querySelectorAll("[data-monoxus-pagination-page]"));
          const active = document.querySelector("[data-monoxus-pagination-page][aria-current='page']");
          if (!root || !prev || !next || pages.length < 3 || !active) return { found: false };
          const nr = next.getBoundingClientRect();
          const p1 = pages[0].getBoundingClientRect();
          return {
            found: true,
            initialPage: Number(active.getAttribute("data-value")),
            nextCx: nr.left + nr.width / 2,
            nextCy: nr.top + nr.height / 2,
            firstPageCx: p1.left + p1.width / 2,
            firstPageCy: p1.top + p1.height / 2,
          };
        });
        if (!pre.found) {
          out.behavioral.push({ probe: "pagination-interaction", slug, found: false, checks: {} });
        } else {
          await page.mouse.click(pre.nextCx, pre.nextCy);
          await page.waitForTimeout(120);
          const afterNext = await page.evaluate(() =>
            Number(
              document
                .querySelector("[data-monoxus-pagination-page][aria-current='page']")
                ?.getAttribute("data-value") || "0"
            )
          );
          await page.mouse.click(pre.firstPageCx, pre.firstPageCy);
          await page.waitForTimeout(120);
          const atFirst = await page.evaluate(() => {
            const active = document.querySelector("[data-monoxus-pagination-page][aria-current='page']");
            const prev = document.querySelector("[data-monoxus-pagination-prev]");
            return {
              isPageOne: active?.getAttribute("data-value") === "1",
              prevDisabled: Boolean(
                prev &&
                  (prev.disabled ||
                    prev.hasAttribute("data-disabled") ||
                    prev.getAttribute("aria-disabled") === "true")
              ),
            };
          });
          out.behavioral.push({
            probe: "pagination-interaction",
            slug,
            found: true,
            checks: {
              nextIncrementsPage: afterNext === pre.initialPage + 1,
              firstPageDisablesPrev: atFirst.isPageOne && atFirst.prevDisabled,
            },
          });
        }
      }

      if (needProbeRatingGroup) {
        const pre = await page.evaluate(() => {
          const root = document.querySelector("[data-rating-group-root][role='slider']");
          const items = Array.from(document.querySelectorAll("[data-rating-group-item]"));
          if (!root || items.length < 5) return { found: false };
          const r = root.getBoundingClientRect();
          const i4 = items[3].getBoundingClientRect();
          return {
            found: true,
            initialNow: Number(root.getAttribute("aria-valuenow")),
            min: root.getAttribute("aria-valuemin"),
            max: root.getAttribute("aria-valuemax"),
            rootCx: r.left + r.width / 2,
            rootCy: r.top + r.height / 2,
            item4Cx: i4.left + i4.width * 0.75,
            item4Cy: i4.top + i4.height / 2,
          };
        });
        if (!pre.found) {
          out.behavioral.push({ probe: "rating-group-interaction", slug, found: false, checks: {} });
        } else {
          await page.evaluate(() => {
            const root = document.querySelector("[data-rating-group-root][role='slider']");
            if (root) root.focus();
          });
          await page.waitForTimeout(80);
          await page.keyboard.press("ArrowRight");
          await page.waitForTimeout(100);
          const afterArrow = await page.evaluate(() =>
            Number(
              document.querySelector("[data-rating-group-root][role='slider']")?.getAttribute("aria-valuenow") || "0"
            )
          );
          await page.keyboard.press("End");
          await page.waitForTimeout(100);
          const afterEnd = await page.evaluate(() =>
            Number(
              document.querySelector("[data-rating-group-root][role='slider']")?.getAttribute("aria-valuenow") || "0"
            )
          );
          await page.mouse.click(pre.item4Cx, pre.item4Cy);
          await page.waitForTimeout(100);
          const afterClick = await page.evaluate(() =>
            Number(
              document.querySelector("[data-rating-group-root][role='slider']")?.getAttribute("aria-valuenow") || "0"
            )
          );
          out.behavioral.push({
            probe: "rating-group-interaction",
            slug,
            found: true,
            checks: {
              ariaSliderBounds: pre.min === "0" && pre.max === "5",
              arrowRightIncrements: afterArrow > pre.initialNow,
              endSetsMax: afterEnd === 5,
              pointerClickCommitsItem: afterClick === 4,
            },
          });
        }
      }

      if (needProbeResizable) {
        const pre = await page.evaluate(() => {
          const group = document.querySelector("[data-panel-group-direction]");
          const panels = Array.from(document.querySelectorAll("[data-panel-size]"));
          const handle = document.querySelector("[role='separator'][tabindex='0'][data-resize-handle-state]");
          if (!group || panels.length < 2 || !handle) return { found: false };
          const dir = group.getAttribute("data-panel-group-direction");
          const hRect = handle.getBoundingClientRect();
          return {
            found: true,
            dir,
            ariaOrientation: handle.getAttribute("aria-orientation"),
            initialPrimarySize: Number(panels[0].getAttribute("data-panel-size")),
            hx: hRect.left + hRect.width / 2,
            hy: hRect.top + hRect.height / 2,
          };
        });
        if (!pre.found) {
          out.behavioral.push({ probe: "resizable-interaction", slug, found: false, checks: {} });
        } else {
          await page.evaluate(() => {
            const h = document.querySelector("[role='separator'][tabindex='0'][data-resize-handle-state]");
            if (h) h.focus();
          });
          await page.waitForTimeout(80);
          await page.keyboard.press(pre.dir === "vertical" ? "ArrowDown" : "ArrowRight");
          await page.waitForTimeout(120);
          const afterKey = await page.evaluate(() => {
            const p0 = document.querySelector("[data-panel-size]");
            const h = document.querySelector("[role='separator'][tabindex='0'][data-resize-handle-state]");
            const hRect = h ? h.getBoundingClientRect() : null;
            return {
              size: Number(p0?.getAttribute("data-panel-size") || "0"),
              hx: hRect ? hRect.left + hRect.width / 2 : null,
              hy: hRect ? hRect.top + hRect.height / 2 : null,
            };
          });
          const dragStartX = afterKey.hx ?? pre.hx;
          const dragStartY = afterKey.hy ?? pre.hy;
          const dx = pre.dir === "vertical" ? 0 : 28;
          const dy = pre.dir === "vertical" ? 28 : 0;
          await page.mouse.move(dragStartX, dragStartY);
          await page.mouse.down();
          await page.mouse.move(dragStartX + dx, dragStartY + dy, { steps: 6 });
          await page.mouse.up();
          await page.waitForTimeout(120);
          const afterDrag = await page.evaluate(() => {
            const p0 = document.querySelector("[data-panel-size]");
            const h = document.querySelector("[role='separator'][tabindex='0'][data-resize-handle-state]");
            return {
              size: Number(p0?.getAttribute("data-panel-size") || "0"),
              draggingCleared: Boolean(h && !h.hasAttribute("data-dragging")),
            };
          });
          out.behavioral.push({
            probe: "resizable-interaction",
            slug,
            found: true,
            checks: {
              perpendicularAriaOrientation:
                (pre.dir === "horizontal" && pre.ariaOrientation === "vertical") ||
                (pre.dir === "vertical" && pre.ariaOrientation === "horizontal"),
              keyboardResizesPanel: afterKey.size > pre.initialPrimarySize,
              pointerDragResizesAndClearsDragging:
                afterDrag.size > afterKey.size && afterDrag.draggingCleared,
            },
          });
        }
      }

      if (needProbeAccessibleIcon) {
        const aiSample = await page.evaluate(({ storySlug }) => {
          const btn = document.querySelector("main button, [data-slot='preview'] button, button");
          const svg = btn ? btn.querySelector("svg") : null;
          const vh = btn ? btn.querySelector("[data-visually-hidden-root]") : null;
          if (!btn || !svg || !vh) {
            return { probe: "accessible-icon-interaction", slug: storySlug, found: false, checks: {} };
          }
          const btnRect = btn.getBoundingClientRect();
          const vhRect = vh.getBoundingClientRect();
          return {
            probe: "accessible-icon-interaction",
            slug: storySlug,
            found: true,
            checks: {
              svgHiddenAndNonFocusable:
                svg.getAttribute("aria-hidden") === "true" &&
                svg.getAttribute("focusable") === "false",
              visuallyHiddenLabelClipped:
                (vh.textContent || "").trim().length > 0 && vhRect.width <= 1 && vhRect.height <= 1,
              enclosingButtonVisible: btnRect.width > 0 && btnRect.height > 0,
            },
          };
        }, { storySlug: slug });
        out.behavioral.push(aiSample);
      }

      if (needProbeAspectRatio) {
        const arSample = await page.evaluate(({ storySlug }) => {
          const wrapper = document.querySelector("[data-aspect-ratio-wrapper]");
          const root = document.querySelector("[data-aspect-ratio-root]");
          if (!wrapper || !root) {
            return { probe: "aspect-ratio-interaction", slug: storySlug, found: false, checks: {} };
          }
          const r = root.getBoundingClientRect();
          const expected = storySlug === "aspect-ratio-square" ? 1.0 : 16.0 / 9.0;
          const actual = r.height > 0 ? r.width / r.height : 0;
          return {
            probe: "aspect-ratio-interaction",
            slug: storySlug,
            found: true,
            checks: {
              positiveBoundingBox: r.width > 0 && r.height > 0,
              ratioMatchesConfigured: Math.abs(actual - expected) <= 0.05,
            },
          };
        }, { storySlug: slug });
        out.behavioral.push(arSample);
      }

      if (needProbeVisuallyHidden) {
        const vhSample = await page.evaluate(({ storySlug }) => {
          const vh = document.querySelector("[data-visually-hidden-root]");
          if (!vh) {
            return { probe: "visually-hidden-interaction", slug: storySlug, found: false, checks: {} };
          }
          const cs = getComputedStyle(vh);
          const r = vh.getBoundingClientRect();
          return {
            probe: "visually-hidden-interaction",
            slug: storySlug,
            found: true,
            checks: {
              hasAccessibleText: (vh.textContent || "").trim().length > 0,
              clippedAndScreenReaderVisible:
                cs.position === "absolute" &&
                cs.overflow === "hidden" &&
                cs.display !== "none" &&
                cs.visibility !== "hidden" &&
                r.width <= 1 &&
                r.height <= 1,
            },
          };
        }, { storySlug: slug });
        out.behavioral.push(vhSample);
      }

      if (needProbeCalendar) {
        const calInit = await page.evaluate(() => {
          const root = document.querySelector("[data-calendar-root][role='application']");
          const grid = root ? root.querySelector("table[role='grid']") : null;
          const days = root ? Array.from(root.querySelectorAll("[data-calendar-day][data-value]")) : [];
          const heading = root ? root.querySelector("[data-calendar-heading]") : null;
          const selected = root ? root.querySelector("[data-calendar-day][data-selected]") : null;
          const targetDay = root
            ? root.querySelector("[data-calendar-day][data-value='2026-05-20']:not([data-disabled])")
            : null;
          const nextBtn = root ? root.querySelector("[data-calendar-next-button]") : null;
          const prevBtn = root ? root.querySelector("[data-calendar-prev-button]") : null;
          const monthSelect = root ? root.querySelector("[data-calendar-month-select]") : null;
          const rectOf = (el) => {
            if (!el) return null;
            const r = el.getBoundingClientRect();
            return { cx: r.x + r.width / 2, cy: r.y + r.height / 2 };
          };
          return {
            found: Boolean(root && grid && days.length >= 28),
            initialHeading: heading ? (heading.textContent || "").trim() : "",
            initialSelected: selected ? selected.getAttribute("data-value") : "",
            targetRect: rectOf(targetDay),
            nextRect: rectOf(nextBtn),
            prevRect: rectOf(prevBtn),
            hasMonthSelect: Boolean(monthSelect),
          };
        });
        if (!calInit.found) {
          out.behavioral.push({ probe: "calendar-interaction", slug, found: false, checks: {} });
        } else {
          let dayClickUpdatesSelection = false;
          let keyboardArrowNavMovesFocus = false;
          if (calInit.targetRect) {
            await page.mouse.click(calInit.targetRect.cx, calInit.targetRect.cy);
            await wait(0.15);
            dayClickUpdatesSelection = await page.evaluate(() => {
              const d = document.querySelector("[data-calendar-day][data-value='2026-05-20']");
              return Boolean(d && d.hasAttribute("data-selected"));
            });
            await page.evaluate(() => {
              const d = document.querySelector("[data-calendar-day][data-value='2026-05-20']");
              if (d) d.focus();
            });
            await page.keyboard.press("ArrowRight");
            await wait(0.1);
            const afterRight = await page.evaluate(() =>
              document.activeElement ? document.activeElement.getAttribute("data-value") : "",
            );
            await page.keyboard.press("ArrowDown");
            await wait(0.1);
            const afterDown = await page.evaluate(() =>
              document.activeElement ? document.activeElement.getAttribute("data-value") : "",
            );
            keyboardArrowNavMovesFocus = afterRight === "2026-05-21" && afterDown === "2026-05-28";
          }
          let nextPrevMonthNavChangesHeading = true;
          if (calInit.nextRect && calInit.prevRect) {
            await page.mouse.click(calInit.nextRect.cx, calInit.nextRect.cy);
            await wait(0.15);
            const nextHeading = await page.evaluate(() => {
              const h = document.querySelector("[data-calendar-heading]");
              return h ? (h.textContent || "").trim() : "";
            });
            await page.mouse.click(calInit.prevRect.cx, calInit.prevRect.cy);
            await wait(0.15);
            const prevHeading = await page.evaluate(() => {
              const h = document.querySelector("[data-calendar-heading]");
              return h ? (h.textContent || "").trim() : "";
            });
            nextPrevMonthNavChangesHeading =
              nextHeading !== calInit.initialHeading && prevHeading === calInit.initialHeading;
          } else if (calInit.hasMonthSelect) {
            nextPrevMonthNavChangesHeading = await page.evaluate(() => {
              const sel = document.querySelector("[data-calendar-month-select]");
              return Boolean(sel && sel.options && sel.options.length === 12);
            });
          }
          out.behavioral.push({
            probe: "calendar-interaction",
            slug,
            found: true,
            checks: {
              initialGridAndSelection: Boolean(calInit.initialSelected),
              dayClickUpdatesSelection,
              keyboardArrowNavMovesFocus,
              nextPrevMonthNavChangesHeading,
            },
          });
        }
      }

      if (needProbeRangeCalendar) {
        const rcInit = await page.evaluate(() => {
          const root = document.querySelector("[data-range-calendar-root][role='application']");
          const startEl = root ? root.querySelector("[data-selection-start]") : null;
          const endEl = root ? root.querySelector("[data-selection-end]") : null;
          const midCount = root ? root.querySelectorAll("[data-range-middle]").length : 0;
          const heading = root ? root.querySelector("[data-calendar-heading], [data-range-calendar-heading]") : null;
          const rectOf = (sel) => {
            const el = root ? root.querySelector(sel) : null;
            if (!el) return null;
            const r = el.getBoundingClientRect();
            return { cx: r.x + r.width / 2, cy: r.y + r.height / 2 };
          };
          const isNavDisabled = (sel) => {
            const el = root ? root.querySelector(sel) : null;
            if (!el) return false;
            return Boolean(el.disabled || el.getAttribute("aria-disabled") === "true");
          };
          return {
            found: Boolean(root),
            initialRangeRendered: Boolean(startEl && endEl && midCount >= 3),
            initialHeading: heading ? (heading.textContent || "").trim() : "",
            day18: rectOf("[data-range-calendar-day][data-value='2026-05-18']:not([data-disabled])"),
            day22: rectOf("[data-range-calendar-day][data-value='2026-05-22']:not([data-disabled])"),
            day05: rectOf("[data-range-calendar-day][data-value='2026-05-05']:not([data-disabled])"),
            nextBtn: rectOf("[data-calendar-next-button], [data-range-calendar-next-button]"),
            prevBtn: rectOf("[data-calendar-prev-button], [data-range-calendar-prev-button]"),
            nextBtnDisabled: isNavDisabled("[data-calendar-next-button], [data-range-calendar-next-button]"),
            prevBtnDisabled: isNavDisabled("[data-calendar-prev-button], [data-range-calendar-prev-button]"),
          };
        });
        if (!rcInit.found) {
          out.behavioral.push({ probe: "range-calendar-interaction", slug, found: false, checks: {} });
        } else {
          let hoverPreviewAndRangeSelection = false;
          if (rcInit.day18 && rcInit.day22) {
            await page.mouse.click(rcInit.day18.cx, rcInit.day18.cy);
            await wait(0.1);
            await page.mouse.move(rcInit.day22.cx, rcInit.day22.cy);
            await wait(0.1);
            const previewCount = await page.evaluate(
              () => document.querySelectorAll("[data-range-calendar-day][data-highlighted]").length,
            );
            await page.mouse.click(rcInit.day22.cx, rcInit.day22.cy);
            await wait(0.15);
            const committed = await page.evaluate(() => {
              const s = document.querySelector("[data-range-calendar-day][data-selection-start]");
              const e = document.querySelector("[data-range-calendar-day][data-selection-end]");
              const m = document.querySelectorAll("[data-range-calendar-day][data-range-middle]").length;
              return Boolean(
                s && s.getAttribute("data-value") === "2026-05-18" &&
                e && e.getAttribute("data-value") === "2026-05-22" &&
                m >= 3,
              );
            });
            hoverPreviewAndRangeSelection = previewCount >= 3 && committed;
          }
          let escapeCancelsPartialRange = true;
          if (rcInit.day05) {
            await page.mouse.click(rcInit.day05.cx, rcInit.day05.cy);
            await wait(0.1);
            await page.keyboard.press("Escape");
            await wait(0.15);
            escapeCancelsPartialRange = await page.evaluate(() => {
              const s = document.querySelector("[data-range-calendar-day][data-selection-start]");
              const e = document.querySelector("[data-range-calendar-day][data-selection-end]");
              return !s && !e;
            });
          }
          let monthNavWorks = true;
          if (rcInit.nextBtn && rcInit.prevBtn) {
            await page.mouse.click(rcInit.nextBtn.cx, rcInit.nextBtn.cy);
            await wait(0.15);
            const nextH = await page.evaluate(() => {
              const h = document.querySelector("[data-calendar-heading], [data-range-calendar-heading]");
              return h ? (h.textContent || "").trim() : "";
            });
            await page.mouse.click(rcInit.prevBtn.cx, rcInit.prevBtn.cy);
            await wait(0.15);
            const prevH = await page.evaluate(() => {
              const h = document.querySelector("[data-calendar-heading], [data-range-calendar-heading]");
              return h ? (h.textContent || "").trim() : "";
            });
            if (rcInit.nextBtnDisabled && rcInit.prevBtnDisabled) {
              monthNavWorks = nextH === rcInit.initialHeading && prevH === rcInit.initialHeading;
            } else {
              monthNavWorks = nextH !== rcInit.initialHeading && prevH === rcInit.initialHeading;
            }
          }
          out.behavioral.push({
            probe: "range-calendar-interaction",
            slug,
            found: true,
            checks: {
              initialRangeRendered: rcInit.initialRangeRendered,
              hoverPreviewAndRangeSelection,
              escapeCancelsPartialRange,
              monthNavWorks,
            },
          });
        }
      }

      if (needProbeDateField) {
        const dfInit = await page.evaluate(() => {
          const input = document.querySelector("[data-date-field-input][role='group']");
          const label = document.querySelector("[data-date-field-label]");
          const segs = Array.from(document.querySelectorAll("[data-date-field-segment][role='spinbutton']"));
          const labelRect = label ? label.getBoundingClientRect() : null;
          return {
            found: Boolean(input && segs.length >= 3),
            groupAndSpinbuttonAria: Boolean(
              input &&
                input.getAttribute("aria-labelledby") &&
                segs.length >= 3 &&
                segs.every((s) => s.hasAttribute("aria-valuenow") && s.hasAttribute("aria-valuemin") && s.hasAttribute("aria-valuemax")),
            ),
            labelRect: labelRect ? { cx: labelRect.x + labelRect.width / 2, cy: labelRect.y + labelRect.height / 2 } : null,
            firstSegKind: segs[0] ? segs[0].getAttribute("data-segment") : "",
            firstVal: segs[0] ? Number(segs[0].getAttribute("aria-valuenow")) : NaN,
          };
        });
        if (!dfInit.found) {
          out.behavioral.push({ probe: "date-field-interaction", slug, found: false, checks: {} });
        } else {
          let labelClickFocusesFirstSegment = false;
          if (dfInit.labelRect) {
            await page.mouse.click(dfInit.labelRect.cx, dfInit.labelRect.cy);
            await wait(0.1);
            labelClickFocusesFirstSegment = await page.evaluate(
              (expectedKind) =>
                Boolean(
                  document.activeElement &&
                    document.activeElement.getAttribute("data-segment") === expectedKind,
                ),
              dfInit.firstSegKind,
            );
          }
          await page.keyboard.press("ArrowUp");
          await wait(0.1);
          const afterUp = await page.evaluate(() =>
            Number(document.activeElement ? document.activeElement.getAttribute("aria-valuenow") : NaN),
          );
          await page.keyboard.press("ArrowDown");
          await wait(0.1);
          const afterDown = await page.evaluate(() =>
            Number(document.activeElement ? document.activeElement.getAttribute("aria-valuenow") : NaN),
          );
          const arrowUpDownStepsSegment = afterUp !== dfInit.firstVal && afterDown === dfInit.firstVal;
          await page.keyboard.press("ArrowRight");
          await wait(0.1);
          const nextSegKind = await page.evaluate(() =>
            document.activeElement ? document.activeElement.getAttribute("data-segment") : "",
          );
          const arrowRightNavigatesSegments = Boolean(nextSegKind && nextSegKind !== dfInit.firstSegKind);
          await page.keyboard.type("25");
          await wait(0.15);
          const digitCheck = await page.evaluate((segKind) => {
            const target = document.querySelector("[data-date-field-segment][data-segment='" + segKind + "']");
            const activeKind = document.activeElement ? document.activeElement.getAttribute("data-segment") : "";
            return {
              val: target ? Number(target.getAttribute("aria-valuenow")) : NaN,
              advanced: Boolean(activeKind && activeKind !== segKind),
            };
          }, nextSegKind);
          out.behavioral.push({
            probe: "date-field-interaction",
            slug,
            found: true,
            checks: {
              groupAndSpinbuttonAria: dfInit.groupAndSpinbuttonAria,
              labelClickFocusesFirstSegment,
              arrowUpDownStepsSegment,
              arrowRightNavigatesSegments,
              digitTypingUpdatesAndAutoAdvances: digitCheck.val === 25 && digitCheck.advanced,
            },
          });
        }
      }

      if (needProbeTimeField) {
        const tfInit = await page.evaluate(() => {
          const input = document.querySelector("[data-time-field-input][role='group']");
          const segs = Array.from(document.querySelectorAll("[data-time-field-segment][role='spinbutton']"));
          const hourSeg = segs.find((s) => s.getAttribute("data-segment") === "hour");
          const hasDayPeriod = segs.some((s) => s.getAttribute("data-segment") === "dayPeriod");
          return {
            found: Boolean(input && hourSeg && segs.length >= 2),
            groupAndSpinbuttonAria: Boolean(
              input &&
                input.getAttribute("aria-labelledby") &&
                hourSeg &&
                hourSeg.hasAttribute("aria-valuenow"),
            ),
            initialHour: hourSeg ? Number(hourSeg.getAttribute("aria-valuenow")) : NaN,
            hasDayPeriod,
          };
        });
        if (!tfInit.found) {
          out.behavioral.push({ probe: "time-field-interaction", slug, found: false, checks: {} });
        } else {
          await page.evaluate(() => {
            const h = document.querySelector("[data-time-field-segment][data-segment='hour']");
            if (h) h.focus();
          });
          await page.keyboard.press("ArrowUp");
          await wait(0.1);
          const afterUp = await page.evaluate(() => {
            const h = document.querySelector("[data-time-field-segment][data-segment='hour']");
            return h ? Number(h.getAttribute("aria-valuenow")) : NaN;
          });
          await page.keyboard.press("ArrowDown");
          await wait(0.1);
          const afterDown = await page.evaluate(() => {
            const h = document.querySelector("[data-time-field-segment][data-segment='hour']");
            return h ? Number(h.getAttribute("aria-valuenow")) : NaN;
          });
          const arrowUpDownStepsHour = afterUp !== tfInit.initialHour && afterDown === tfInit.initialHour;
          await page.keyboard.press("ArrowRight");
          await wait(0.1);
          await page.keyboard.type("45");
          await wait(0.15);
          const minuteVal = await page.evaluate(() => {
            const m = document.querySelector("[data-time-field-segment][data-segment='minute']");
            return m ? Number(m.getAttribute("aria-valuenow")) : NaN;
          });
          let dayPeriodKeyToggle = true;
          if (tfInit.hasDayPeriod) {
            await page.evaluate(() => {
              const dp = document.querySelector("[data-time-field-segment][data-segment='dayPeriod']");
              if (dp) dp.focus();
            });
            await page.keyboard.press("p");
            await wait(0.1);
            const pmText = await page.evaluate(() => {
              const dp = document.querySelector("[data-time-field-segment][data-segment='dayPeriod']");
              return dp ? (dp.textContent || "").trim().toUpperCase() : "";
            });
            await page.keyboard.press("a");
            await wait(0.1);
            const amText = await page.evaluate(() => {
              const dp = document.querySelector("[data-time-field-segment][data-segment='dayPeriod']");
              return dp ? (dp.textContent || "").trim().toUpperCase() : "";
            });
            dayPeriodKeyToggle = pmText === "PM" && amText === "AM";
          }
          out.behavioral.push({
            probe: "time-field-interaction",
            slug,
            found: true,
            checks: {
              groupAndSpinbuttonAria: tfInit.groupAndSpinbuttonAria,
              arrowUpDownStepsHour,
              arrowRightNavigatesToMinuteAndDigitTypes: minuteVal === 45,
              dayPeriodKeyToggle,
            },
          });
        }
      }

      if (needProbeDateRangeField) {
        const drfInit = await page.evaluate(() => {
          const root = document.querySelector("[data-date-range-field-root][role='group']");
          const startGroup = root ? root.querySelector("[data-range-field-part='start']") : null;
          const endGroup = root ? root.querySelector("[data-range-field-part='end']") : null;
          const startSegs = startGroup
            ? Array.from(startGroup.querySelectorAll("[data-date-field-segment][role='spinbutton']"))
            : [];
          const endSegs = endGroup
            ? Array.from(endGroup.querySelectorAll("[data-date-field-segment][role='spinbutton']"))
            : [];
          return {
            found: Boolean(root && startGroup && endGroup && startSegs.length >= 3 && endSegs.length >= 3),
          };
        });
        if (!drfInit.found) {
          out.behavioral.push({ probe: "date-range-field-interaction", slug, found: false, checks: {} });
        } else {
          await page.evaluate(() => {
            const startSegs = document.querySelectorAll(
              "[data-range-field-part='start'] [data-date-field-segment][role='spinbutton']",
            );
            const lastStart = startSegs[startSegs.length - 1];
            if (lastStart) lastStart.focus();
          });
          await page.keyboard.press("ArrowRight");
          await wait(0.1);
          const enteredEnd = await page.evaluate(() =>
            Boolean(document.activeElement && document.activeElement.closest("[data-range-field-part='end']")),
          );
          await page.keyboard.press("ArrowLeft");
          await wait(0.1);
          const returnedStart = await page.evaluate(() =>
            Boolean(document.activeElement && document.activeElement.closest("[data-range-field-part='start']")),
          );
          const endDayBefore = await page.evaluate(() => {
            const d = document.querySelector("[data-range-field-part='end'] [data-segment='day']");
            if (d) d.focus();
            return d ? Number(d.getAttribute("aria-valuenow")) : NaN;
          });
          await page.keyboard.press("ArrowUp");
          await wait(0.1);
          const endDayUp = await page.evaluate(() => {
            const d = document.querySelector("[data-range-field-part='end'] [data-segment='day']");
            return d ? Number(d.getAttribute("aria-valuenow")) : NaN;
          });
          await page.keyboard.press("ArrowDown");
          await wait(0.1);
          const endDayDown = await page.evaluate(() => {
            const d = document.querySelector("[data-range-field-part='end'] [data-segment='day']");
            return d ? Number(d.getAttribute("aria-valuenow")) : NaN;
          });
          // Step end year down to trigger chronological invalidation, then restore.
          await page.evaluate(() => {
            const y = document.querySelector("[data-range-field-part='end'] [data-segment='year']");
            if (y) y.focus();
          });
          await page.keyboard.press("ArrowDown");
          await wait(0.15);
          const invalidSet = await page.evaluate(() => {
            const root = document.querySelector("[data-date-range-field-root]");
            return Boolean(root && root.hasAttribute("data-invalid"));
          });
          await page.keyboard.press("ArrowUp");
          await wait(0.15);
          const invalidCleared = await page.evaluate(() => {
            const root = document.querySelector("[data-date-range-field-root]");
            return Boolean(root && !root.hasAttribute("data-invalid"));
          });
          out.behavioral.push({
            probe: "date-range-field-interaction",
            slug,
            found: true,
            checks: {
              dualEndpointGroupsPresent: true,
              crossBoundaryArrowNav: enteredEnd && returnedStart,
              segmentStepUpdatesEndpoint: endDayUp !== endDayBefore && endDayDown === endDayBefore,
              chronologicalInvalidation: invalidSet && invalidCleared,
            },
          });
        }
      }

      if (needProbeTimeRangeField) {
        const trfInit = await page.evaluate(() => {
          const root = document.querySelector("[data-time-range-field-root][role='group']");
          const startGroup = root ? root.querySelector("[data-range-field-part='start']") : null;
          const endGroup = root ? root.querySelector("[data-range-field-part='end']") : null;
          const startSegs = startGroup
            ? Array.from(startGroup.querySelectorAll("[data-time-field-segment][role='spinbutton']"))
            : [];
          const endSegs = endGroup
            ? Array.from(endGroup.querySelectorAll("[data-time-field-segment][role='spinbutton']"))
            : [];
          return {
            found: Boolean(root && startGroup && endGroup && startSegs.length >= 2 && endSegs.length >= 2),
          };
        });
        if (!trfInit.found) {
          out.behavioral.push({ probe: "time-range-field-interaction", slug, found: false, checks: {} });
        } else {
          await page.evaluate(() => {
            const startSegs = document.querySelectorAll(
              "[data-range-field-part='start'] [data-time-field-segment][role='spinbutton']",
            );
            const lastStart = startSegs[startSegs.length - 1];
            if (lastStart) lastStart.focus();
          });
          await page.keyboard.press("ArrowRight");
          await wait(0.1);
          const enteredEnd = await page.evaluate(() =>
            Boolean(document.activeElement && document.activeElement.closest("[data-range-field-part='end']")),
          );
          await page.keyboard.press("ArrowLeft");
          await wait(0.1);
          const returnedStart = await page.evaluate(() =>
            Boolean(document.activeElement && document.activeElement.closest("[data-range-field-part='start']")),
          );
          const endHourBefore = await page.evaluate(() => {
            const h = document.querySelector("[data-range-field-part='end'] [data-segment='hour']");
            if (h) h.focus();
            return h ? Number(h.getAttribute("aria-valuenow")) : NaN;
          });
          await page.keyboard.press("ArrowUp");
          await wait(0.1);
          const endHourUp = await page.evaluate(() => {
            const h = document.querySelector("[data-range-field-part='end'] [data-segment='hour']");
            return h ? Number(h.getAttribute("aria-valuenow")) : NaN;
          });
          await page.keyboard.press("ArrowDown");
          await wait(0.1);
          const endHourDown = await page.evaluate(() => {
            const h = document.querySelector("[data-range-field-part='end'] [data-segment='hour']");
            return h ? Number(h.getAttribute("aria-valuenow")) : NaN;
          });
          await page.keyboard.press("ArrowRight");
          await wait(0.1);
          await page.keyboard.type("45");
          await wait(0.15);
          const endMinTyped = await page.evaluate(() => {
            const m = document.querySelector("[data-range-field-part='end'] [data-segment='minute']");
            return m ? Number(m.getAttribute("aria-valuenow")) : NaN;
          });
          out.behavioral.push({
            probe: "time-range-field-interaction",
            slug,
            found: true,
            checks: {
              dualEndpointTimeGroupsPresent: true,
              crossBoundaryArrowNav: enteredEnd && returnedStart,
              segmentStepAndDigitEntry:
                endHourUp !== endHourBefore && endHourDown === endHourBefore && endMinTyped === 45,
            },
          });
        }
      }

      if (needProbeDatePicker) {
        const dpInit = await page.evaluate(() => {
          const trigger = document.querySelector("button[data-segment='trigger']:not([disabled])");
          const input = document.querySelector("[data-date-field-input]");
          if (!trigger || !input) return { found: false };
          const r = trigger.getBoundingClientRect();
          return { found: true, triggerRect: { cx: r.x + r.width / 2, cy: r.y + r.height / 2 } };
        });
        if (!dpInit.found) {
          out.behavioral.push({ probe: "date-picker-interaction", slug, found: false, checks: {} });
        } else {
          await page.mouse.click(dpInit.triggerRect.cx, dpInit.triggerRect.cy);
          await wait(0.3);
          const openCheck = await page.evaluate(() => {
            const content = document.querySelector("[data-date-picker-content][role='dialog']");
            const day20 = document.querySelector("[data-calendar-day][data-value='2026-05-20']:not([data-disabled])");
            if (!content) return { opened: false, dayRect: null };
            const r = content.getBoundingClientRect();
            const dr = day20 ? day20.getBoundingClientRect() : null;
            return {
              opened:
                content.getAttribute("data-state") === "open" &&
                r.width > 0 &&
                r.height > 0 &&
                Boolean(content.getAttribute("data-side")),
              dayRect: dr ? { cx: dr.x + dr.width / 2, cy: dr.y + dr.height / 2 } : null,
            };
          });
          let daySelectionSyncsInputAndCloses = false;
          if (openCheck.opened && openCheck.dayRect) {
            await page.mouse.click(openCheck.dayRect.cx, openCheck.dayRect.cy);
            await wait(0.3);
            daySelectionSyncsInputAndCloses = await page.evaluate(() => {
              const content = document.querySelector("[data-date-picker-content][data-state='open']");
              const daySeg = document.querySelector("[data-date-field-input] [data-segment='day']");
              const trigger = document.querySelector("button[data-segment='trigger']");
              return Boolean(
                !content &&
                  daySeg &&
                  daySeg.getAttribute("aria-valuenow") === "20" &&
                  document.activeElement === trigger,
              );
            });
          }
          await page.evaluate(() => {
            const yearSeg = document.querySelector("[data-date-field-input] [data-segment='year']");
            if (yearSeg) yearSeg.focus();
          });
          await page.keyboard.press("ArrowRight");
          await wait(0.1);
          const fieldSegmentArrowReachesTrigger = await page.evaluate(() => {
            const trigger = document.querySelector("button[data-segment='trigger']");
            return Boolean(trigger && document.activeElement === trigger);
          });
          await page.mouse.click(dpInit.triggerRect.cx, dpInit.triggerRect.cy);
          await wait(0.25);
          await page.keyboard.press("Escape");
          await wait(0.25);
          const escClosed = await page.evaluate(() => {
            const content = document.querySelector("[data-date-picker-content][data-state='open']");
            const trigger = document.querySelector("button[data-segment='trigger']");
            return Boolean(!content && document.activeElement === trigger);
          });
          await page.mouse.click(dpInit.triggerRect.cx, dpInit.triggerRect.cy);
          await wait(0.25);
          await page.mouse.click(5, 5);
          await wait(0.25);
          const outClosed = await page.evaluate(() => {
            const content = document.querySelector("[data-date-picker-content][data-state='open']");
            return Boolean(!content);
          });
          out.behavioral.push({
            probe: "date-picker-interaction",
            slug,
            found: true,
            checks: {
              triggerOpensFloatingDialog: openCheck.opened,
              daySelectionSyncsInputAndCloses,
              fieldSegmentArrowReachesTrigger,
              escapeAndOutsideDismissReturnFocus: escClosed && outClosed,
            },
          });
        }
      }

      if (needProbeDateRangePicker) {
        const drpInit = await page.evaluate(() => {
          const trigger = document.querySelector("button[data-segment='trigger']:not([disabled])");
          const root = document.querySelector("[data-date-range-field-root]");
          if (!trigger || !root) return { found: false };
          const r = trigger.getBoundingClientRect();
          return { found: true, triggerRect: { cx: r.x + r.width / 2, cy: r.y + r.height / 2 } };
        });
        if (!drpInit.found) {
          out.behavioral.push({ probe: "date-range-picker-interaction", slug, found: false, checks: {} });
        } else {
          await page.mouse.click(drpInit.triggerRect.cx, drpInit.triggerRect.cy);
          await wait(0.3);
          const openCheck = await page.evaluate(() => {
            const content = document.querySelector("[data-date-range-picker-content][role='dialog']");
            const day18 = document.querySelector("[data-range-calendar-day][data-value='2026-05-18']:not([data-disabled])");
            if (!content) return { opened: false, day18: null };
            const r = content.getBoundingClientRect();
            const d18 = day18 ? day18.getBoundingClientRect() : null;
            return {
              opened:
                content.getAttribute("data-state") === "open" &&
                r.width > 0 &&
                r.height > 0 &&
                Boolean(content.getAttribute("data-side")),
              day18: d18 ? { cx: d18.x + d18.width / 2, cy: d18.y + d18.height / 2 } : null,
            };
          });
          let escapeLayeredCancelThenClose = false;
          if (openCheck.opened && openCheck.day18) {
            await page.mouse.click(openCheck.day18.cx, openCheck.day18.cy);
            await wait(0.15);
            await page.keyboard.press("Escape");
            await wait(0.2);
            const stillOpenAfterFirstEsc = await page.evaluate(() =>
              Boolean(document.querySelector("[data-date-range-picker-content][data-state='open']")),
            );
            await page.keyboard.press("Escape");
            await wait(0.25);
            const closedAfterSecondEsc = await page.evaluate(() => {
              const content = document.querySelector("[data-date-range-picker-content][data-state='open']");
              const trigger = document.querySelector("button[data-segment='trigger']");
              return Boolean(!content && document.activeElement === trigger);
            });
            escapeLayeredCancelThenClose = stillOpenAfterFirstEsc && closedAfterSecondEsc;
          }
          await page.mouse.click(drpInit.triggerRect.cx, drpInit.triggerRect.cy);
          await wait(0.3);
          const daysRects = await page.evaluate(() => {
            const d18 = document.querySelector("[data-range-calendar-day][data-value='2026-05-18']:not([data-disabled])");
            const d22 = document.querySelector("[data-range-calendar-day][data-value='2026-05-22']:not([data-disabled])");
            const toPt = (el) => {
              if (!el) return null;
              const r = el.getBoundingClientRect();
              return { cx: r.x + r.width / 2, cy: r.y + r.height / 2 };
            };
            return { d18: toPt(d18), d22: toPt(d22) };
          });
          let twoClickRangeSelectionSyncsFieldsAndCloses = false;
          if (daysRects.d18 && daysRects.d22) {
            await page.mouse.click(daysRects.d18.cx, daysRects.d18.cy);
            await wait(0.15);
            await page.mouse.click(daysRects.d22.cx, daysRects.d22.cy);
            await wait(0.3);
            twoClickRangeSelectionSyncsFieldsAndCloses = await page.evaluate(() => {
              const content = document.querySelector("[data-date-range-picker-content][data-state='open']");
              const sDay = document.querySelector("[data-range-field-part='start'] [data-segment='day']");
              const eDay = document.querySelector("[data-range-field-part='end'] [data-segment='day']");
              const trigger = document.querySelector("button[data-segment='trigger']");
              return Boolean(
                !content &&
                  sDay && sDay.getAttribute("aria-valuenow") === "18" &&
                  eDay && eDay.getAttribute("aria-valuenow") === "22" &&
                  document.activeElement === trigger,
              );
            });
          }
          await page.mouse.click(drpInit.triggerRect.cx, drpInit.triggerRect.cy);
          await wait(0.25);
          await page.mouse.click(5, 5);
          await wait(0.25);
          const outsideClickDismissesAndReturnsFocus = await page.evaluate(
            () => !document.querySelector("[data-date-range-picker-content][data-state='open']"),
          );
          out.behavioral.push({
            probe: "date-range-picker-interaction",
            slug,
            found: true,
            checks: {
              triggerOpensFloatingRangeDialog: openCheck.opened,
              escapeLayeredCancelThenClose,
              twoClickRangeSelectionSyncsFieldsAndCloses,
              outsideClickDismissesAndReturnsFocus,
            },
          });
        }
      }
    }
  }
} catch (err) {
  out.errors.push(String(err && err.stack ? err.stack : err));
} finally {
  if (task) {
    await task.finish({ keep: [] });
  }
  console.log(${JSON.stringify(RESULT_MARKER)} + JSON.stringify(out));
}
`;
}

function runEgoBrowser(script) {
  const proc = spawnSync("ego-browser", ["nodejs"], {
    input: script,
    encoding: "utf8",
    maxBuffer: 20 * 1024 * 1024,
  });

  if (proc.error) {
    throw new Error(`Failed to spawn ego-browser: ${proc.error.message}`);
  }

  const combined = `${proc.stdout || ""}\n${proc.stderr || ""}`;
  const lines = combined.split(/\r?\n/);
  let payload = null;
  for (let i = lines.length - 1; i >= 0; i -= 1) {
    const idx = lines[i].indexOf(RESULT_MARKER);
    if (idx !== -1) {
      payload = JSON.parse(lines[i].slice(idx + RESULT_MARKER.length));
      break;
    }
  }

  if (!payload) {
    throw new Error(
      `ego-browser did not emit result payload (exit ${proc.status}):\nstdout: ${proc.stdout}\nstderr: ${proc.stderr}`,
    );
  }

  return payload;
}

function runGuiDiff(opts) {
  const results = [];
  if (!opts.guiDiffRef) {
    return results;
  }

  for (const theme of opts.themes) {
    const baseRun = opts.runName || `qa-${opts.component}`;
    const runName = sanitizeRunName(
      opts.themes.length > 1 ? `${baseRun}-${theme}` : baseRun,
    );
    const args = buildGuiDiffArgs({
      baseUrl: opts.baseUrl,
      component: opts.component,
      refUrl: opts.guiDiffRef,
      target: opts.guiDiffTarget,
      selector: opts.guiDiffSelector,
      trigger: opts.guiDiffTrigger,
      actions: opts.guiDiffActions,
      localActions: opts.guiDiffLocalActions,
      refActions: opts.guiDiffRefActions,
      captureSelector: opts.guiDiffCapture,
      colorScheme: theme,
      runName,
    });

    const proc = spawnSync("gui-diff", args, {
      encoding: "utf8",
      maxBuffer: 20 * 1024 * 1024,
    });

    const runDir = path.join(os.tmpdir(), "gui-diff", runName);
    results.push({
      theme,
      runName,
      runDir,
      args,
      status: proc.status ?? 1,
      ok: !proc.error && proc.status === 0,
      stdout: (proc.stdout || "").trim(),
      stderr: (proc.stderr || "").trim(),
      error: proc.error ? proc.error.message : null,
    });
  }

  return results;
}

export async function main(argv = process.argv.slice(2)) {
  let opts;
  try {
    opts = parseArgs(argv);
  } catch (err) {
    console.error(`Error: ${err.message}`);
    console.error(formatHelp());
    return 1;
  }

  if (opts.help) {
    console.log(formatHelp());
    return 0;
  }

  if (opts.modes.includes("screenshots")) {
    fs.mkdirSync(path.resolve(opts.outDir), { recursive: true });
  }

  const summary = {
    component: opts.component,
    baseUrl: opts.baseUrl,
    modes: opts.modes,
    ok: true,
    checks: {
      raf: [],
      overlap: [],
      occlusion: [],
      screenshots: [],
      behavioral: [],
      guiDiff: [],
    },
    errors: [],
  };

  const needsBrowser = opts.modes.some((m) => m !== "gui-diff");
  if (needsBrowser) {
    try {
      const browserOut = runEgoBrowser(buildBrowserScript(opts));
      if (browserOut.errors && browserOut.errors.length > 0) {
        summary.errors.push(...browserOut.errors);
        summary.ok = false;
      }

      if (opts.modes.includes("raf")) {
        for (const item of browserOut.raf || []) {
          for (const run of item.runs || []) {
            if (run.skipped || !run.frames || run.frames.length === 0) {
              summary.checks.raf.push({
                slug: item.slug,
                attempt: run.attempt,
                skipped: true,
                ok: true,
                reason: "no overlay mounted",
              });
              continue;
            }
            const analysis = analyzeMonotonicTrajectory(
              run.frames,
              resolveRafTrajectoryOptions(opts.component, item.slug),
            );
            if (!analysis.ok) summary.ok = false;
            summary.checks.raf.push({
              slug: item.slug,
              attempt: run.attempt,
              ...analysis,
            });
          }
        }
      }

      if (opts.modes.includes("overlap")) {
        for (const item of browserOut.overlap || []) {
          const evaluated = evaluateOverlapSnapshot(item);
          if (!evaluated.ok) summary.ok = false;
          summary.checks.overlap.push(evaluated);
        }
      }

      if (opts.modes.includes("occlusion")) {
        for (const item of browserOut.occlusion || []) {
          const res = checkScopedOcclusion(item.primaryRect, item.overlayRect);
          if (!res.ok) summary.ok = false;
          summary.checks.occlusion.push({
            label: item.label,
            ...res,
          });
        }
      }

      if (opts.modes.includes("screenshots")) {
        summary.checks.screenshots = browserOut.screenshots || [];
      }

      if (opts.modes.includes("behavioral")) {
        for (const item of browserOut.behavioral || []) {
          const evaluated = evaluateBehavioralProbe(item);
          if (!evaluated.ok) summary.ok = false;
          summary.checks.behavioral.push(evaluated);
        }
      }
    } catch (err) {
      summary.errors.push(err.message);
      summary.ok = false;
    }
  }

  if (opts.modes.includes("gui-diff")) {
    if (!opts.guiDiffRef) {
      summary.errors.push("gui-diff mode enabled without --gui-diff-ref <url>");
      summary.ok = false;
    } else {
      const gdResults = runGuiDiff(opts);
      for (const r of gdResults) {
        if (!r.ok) summary.ok = false;
      }
      summary.checks.guiDiff = gdResults;
    }
  }

  for (const s of summary.checks.screenshots) {
    console.log(`[screenshot] ${s.theme}: ${s.path}`);
  }
  for (const r of summary.checks.raf) {
    console.log(
      `[raf] ${r.slug}#${r.attempt}: ${r.ok ? "PASS" : "FAIL"} (${r.reason})`,
    );
  }
  for (const o of summary.checks.overlap) {
    console.log(
      `[overlap] ${o.slug}: ${o.ok ? "PASS" : "FAIL"} (${o.overlaps.length} overlaps)`,
    );
  }
  for (const c of summary.checks.occlusion) {
    console.log(
      `[occlusion] ${c.label}: ${c.ok ? "PASS" : "FAIL"} (gap=${c.gapPx}px, area=${c.intersectionArea})`,
    );
  }
  for (const b of summary.checks.behavioral) {
    console.log(
      `[behavioral:${b.probe}] ${b.slug || opts.component}: ${b.ok ? "PASS" : "FAIL"} (${b.reason})`,
    );
  }
  for (const g of summary.checks.guiDiff) {
    console.log(
      `[gui-diff] ${g.theme} (${g.runName}): ${g.ok ? "PASS" : "FAIL"} -> ${g.runDir}`,
    );
  }
  for (const e of summary.errors) {
    console.error(`[error] ${e}`);
  }

  console.log(JSON.stringify(summary, null, 2));
  return summary.ok ? 0 : 1;
}

const isDirectRun =
  typeof process.argv[1] === "string" &&
  import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;

if (isDirectRun) {
  main().then((code) => {
    process.exitCode = code;
  });
}
