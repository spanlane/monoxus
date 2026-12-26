import assert from "node:assert/strict";
import test from "node:test";
import vm from "node:vm";

import {
  DEFAULT_GUI_DIFF_CAPTURE,
  DEFAULT_MODES,
  ENABLED_CONTROL_SELECTOR,
  analyzeMonotonicTrajectory,
  buildBrowserScript,
  buildGuiDiffArgs,
  checkScopedOcclusion,
  computeOffArrowGapPoint,
  detectElementOverlaps,
  evaluateApiReferenceCollapsibleProbe,
  evaluateBehavioralProbe,
  evaluateCodeblockScrollAnchorProbe,
  evaluateDisclosureSettledClose,
  evaluateEnabledControlCursor,
  evaluateFocusReturn,
  evaluateHoverClickStick,
  evaluateHoverGapBridge,
  evaluateMultiTriggerSwitch,
  evaluateNestedSubmenuHover,
  evaluateOverlapSnapshot,
  evaluatePreviewCardTriggerClick,
  evaluateStickyTocProbe,
  evaluateTabsInteraction,
  evaluateToolbarInteraction,
  extractStorySlugsFromHrefs,
  isAnimatingStory,
  isComboboxComponent,
  isContextMenuComponent,
  isDialogTargetStory,
  isDisclosureComponent,
  isFocusReturnComponent,
  isHiddenUntilFoundSlug,
  isHoverClickStickStory,
  isHoverGapBridgeStory,
  isHoverOverlayComponent,
  isMenuComponent,
  isMenubarComponent,
  isMultiTriggerStory,
  isNavigationMenuComponent,
  isCheckboxComponent,
  isRadioGroupComponent,
  isSwitchComponent,
  isToggleComponent,
  isToggleGroupComponent,
  isFieldComponent,
  isLabelComponent,
  isSliderComponent,
  isOtpFieldComponent,
  isMeterComponent,
  isProgressComponent,
  isAvatarComponent,
  isSeparatorComponent,
  isCommandComponent,
  isCarouselComponent,
  isPaginationComponent,
  isRatingGroupComponent,
  isResizableComponent,
  isAccessibleIconComponent,
  isAspectRatioComponent,
  isVisuallyHiddenComponent,
  isCalendarComponent,
  isRangeCalendarComponent,
  isDateFieldComponent,
  isTimeFieldComponent,
  isDateRangeFieldComponent,
  isTimeRangeFieldComponent,
  isDatePickerComponent,
  isDateRangePickerComponent,
  evaluateCheckboxInteraction,
  evaluateRadioGroupInteraction,
  evaluateSwitchInteraction,
  evaluateToggleInteraction,
  evaluateToggleGroupInteraction,
  evaluateFieldInteraction,
  evaluateLabelInteraction,
  evaluateSliderInteraction,
  evaluateOtpFieldInteraction,
  evaluateMeterInteraction,
  evaluateProgressInteraction,
  evaluateAvatarInteraction,
  evaluateSeparatorInteraction,
  evaluateCommandInteraction,
  evaluateCarouselInteraction,
  evaluatePaginationInteraction,
  evaluateRatingGroupInteraction,
  evaluateResizableInteraction,
  evaluateAccessibleIconInteraction,
  evaluateAspectRatioInteraction,
  evaluateVisuallyHiddenInteraction,
  evaluateCalendarInteraction,
  evaluateRangeCalendarInteraction,
  evaluateDateFieldInteraction,
  evaluateTimeFieldInteraction,
  evaluateDateRangeFieldInteraction,
  evaluateTimeRangeFieldInteraction,
  evaluateDatePickerInteraction,
  evaluateDateRangePickerInteraction,
  isNestedSubmenuHoverStory,
  isPreviewCardTriggerClickStory,
  isScrollAreaComponent,
  isSelectComponent,
  isTabsComponent,
  isToastComponent,
  isToolbarComponent,
  matchesComponentSlug,
  parseArgs,
  pickDialogMenuItem,
  resolveDefaultGuiDiffActions,
  resolveDefaultGuiDiffCapture,
  resolveDefaultGuiDiffLocalActions,
  resolveDefaultGuiDiffRefActions,
  resolveDefaultGuiDiffTrigger,
  resolveFocusReturnKind,
  resolveFocusReturnScenarios,
  resolveOverlaySelector,
  resolveRafTrajectoryOptions,
  sanitizeRunName,
} from "./qa_stories.mjs";

test("parseArgs parses defaults and required --component", () => {
  const opts = parseArgs(["--component", "drawer"]);
  assert.equal(opts.component, "drawer");
  assert.equal(opts.baseUrl, "http://127.0.0.1:8080");
  assert.equal(opts.outDir, "/tmp/monoxus-qa/drawer");
  assert.deepEqual(opts.modes, [
    "raf",
    "overlap",
    "occlusion",
    "screenshots",
    "behavioral",
  ]);
  assert.deepEqual(DEFAULT_MODES, [
    "raf",
    "overlap",
    "occlusion",
    "screenshots",
    "behavioral",
  ]);
  assert.deepEqual(opts.themes, ["light", "dark"]);
  assert.equal(opts.guiDiffCapture, "[role='dialog'], [role='alertdialog']");
  assert.equal(DEFAULT_GUI_DIFF_CAPTURE, "[role='dialog'], [role='alertdialog']");

  const alertOpts = parseArgs(["--component", "alert-dialog", "--modes", "gui-diff"]);
  assert.equal(alertOpts.guiDiffCapture, "[role='dialog'], [role='alertdialog']");
});

test("parseArgs allows --help without --component and rejects missing --component otherwise", () => {
  const helpOpts = parseArgs(["--help"]);
  assert.equal(helpOpts.help, true);

  assert.throws(() => parseArgs([]), /Missing required option: --component/);
  assert.throws(
    () => parseArgs(["--component", "drawer", "--modes", "unknown"]),
    /Invalid mode: unknown/,
  );
});

test("parseArgs parses custom flags and sanitizes --run-name", () => {
  const opts = parseArgs([
    "--component=drawer",
    "--base-url",
    "http://localhost:8080/",
    "--out-dir",
    "/tmp/custom-qa",
    "--modes",
    "raf,gui-diff",
    "--stories",
    "drawer-default,drawer-snap-points",
    "--gui-diff-ref",
    "https://base-ui.com/react/components/drawer",
    "--gui-diff-target",
    "Snap points",
    "--gui-diff-selector",
    "[data-slot='preview']",
    "--gui-diff-trigger",
    "click:button",
    "--gui-diff-capture",
    "[role='dialog']",
    "--run-name",
    "../qa/drawer run!@#",
    "--themes",
    "dark",
  ]);

  assert.equal(opts.baseUrl, "http://localhost:8080");
  assert.equal(opts.outDir, "/tmp/custom-qa");
  assert.deepEqual(opts.modes, ["raf", "gui-diff"]);
  assert.deepEqual(opts.stories, ["drawer-default", "drawer-snap-points"]);
  assert.equal(opts.runName, "qa-drawer-run");
  assert.deepEqual(opts.themes, ["dark"]);
});

test("analyzeMonotonicTrajectory passes on monotonic upward motion", () => {
  const frames = [
    { f: 0, top: 800, left: 0, starting: true },
    { f: 1, top: 680, left: 0, starting: false },
    { f: 2, top: 540, left: 0, starting: false },
    { f: 3, top: 420, left: 0, starting: false },
    { f: 4, top: 420, left: 0, starting: false },
  ];
  const res = analyzeMonotonicTrajectory(frames, {
    axis: "top",
    direction: "up",
    tolerancePx: 2,
  });
  assert.equal(res.ok, true);
  assert.equal(res.count, 5);
  assert.equal(res.first, 800);
  assert.equal(res.last, 420);
  assert.equal(res.maxReversePx, 0);
});

test("analyzeMonotonicTrajectory fails on mid-screen downward jump and respects tolerance", () => {
  const jumpFrames = [
    { f: 0, top: 760 },
    { f: 1, top: 520 },
    { f: 2, top: 610 },
    { f: 3, top: 440 },
  ];
  const failRes = analyzeMonotonicTrajectory(jumpFrames, {
    axis: "top",
    direction: "up",
    tolerancePx: 2,
  });
  assert.equal(failRes.ok, false);
  assert.equal(failRes.maxReversePx, 90);

  const jitterFrames = [
    { f: 0, top: 760 },
    { f: 1, top: 520 },
    { f: 2, top: 521.5 },
    { f: 3, top: 440 },
  ];
  const tolRes = analyzeMonotonicTrajectory(jitterFrames, {
    axis: "top",
    direction: "up",
    tolerancePx: 2,
  });
  assert.equal(tolRes.ok, true);
  assert.equal(tolRes.maxReversePx, 1.5);
});

test("detectElementOverlaps passes cleanly, detects X button overlapping 'view.' text, and ignores own label", () => {
  const cleanControls = [
    { id: 1, label: "Close", left: 420, top: 20, right: 452, bottom: 52 },
  ];
  const cleanTexts = [
    { label: "Drawer Title", left: 24, top: 24, right: 300, bottom: 50 },
    { label: "Own label", left: 424, top: 24, right: 448, bottom: 48, isDescendant: true },
  ];
  const cleanRes = detectElementOverlaps(cleanControls, cleanTexts);
  assert.equal(cleanRes.ok, true);
  assert.equal(cleanRes.overlaps.length, 0);

  const collidingControls = [
    { id: 2, label: "X", left: 360, top: 48, right: 388, bottom: 76 },
  ];
  const collidingTexts = [
    { label: "This content stays inside the view.", left: 24, top: 52, right: 380, bottom: 74 },
  ];
  const failRes = detectElementOverlaps(collidingControls, collidingTexts);
  assert.equal(failRes.ok, false);
  assert.equal(failRes.overlaps.length, 1);
  assert.equal(failRes.overlaps[0].control, "X");
  assert.match(failRes.overlaps[0].text, /view\./);
  assert.equal(failRes.overlaps[0].overlapWidth, 20);
  assert.equal(failRes.overlaps[0].overlapHeight, 22);
});

test("checkScopedOcclusion passes with 50px clearance and fails when occluded", () => {
  const primary = { left: 100, top: 100, right: 500, bottom: 160 };
  const clearOverlay = { left: 100, top: 210, right: 500, bottom: 460 };
  const passRes = checkScopedOcclusion(primary, clearOverlay);
  assert.equal(passRes.ok, true);
  assert.equal(passRes.gapPx, 50);
  assert.equal(passRes.intersectionArea, 0);

  const occludedOverlay = { left: 100, top: 130, right: 500, bottom: 460 };
  const failRes = checkScopedOcclusion(primary, occludedOverlay);
  assert.equal(failRes.ok, false);
  assert.equal(failRes.gapPx, -30);
  assert.equal(failRes.intersectionArea, 400 * 30);

  // Top-placed non-overlapping overlay (e.g. Tooltip default side="top")
  const topClearOverlay = { left: 120, top: 40, right: 480, bottom: 89 };
  const topPassRes = checkScopedOcclusion(primary, topClearOverlay, { minGapPx: 4 });
  assert.equal(topPassRes.ok, true);
  assert.equal(topPassRes.intersectionArea, 0);

  // Top-placed overlay violating minGapPx
  const topTooCloseOverlay = { left: 120, top: 40, right: 480, bottom: 98 };
  const topCloseFailRes = checkScopedOcclusion(primary, topTooCloseOverlay, { minGapPx: 4 });
  assert.equal(topCloseFailRes.ok, false);
});

test("buildGuiDiffArgs sanitizes --run-name, forbids --out-dir, and wires --filmstrip, --trigger, --color-scheme", () => {
  const args = buildGuiDiffArgs({
    baseUrl: "http://127.0.0.1:8080/",
    component: "drawer",
    refUrl: "https://base-ui.com/react/components/drawer",
    target: "Snap points",
    selector: "[data-slot='preview']",
    trigger: "click:button",
    captureSelector: "[role='dialog']",
    colorScheme: "dark",
    runName: "../unsafe/run name!",
    filmstrip: "0,150,350,650",
  });

  assert.equal(args[0], "compare");
  assert.equal(args.includes("--out-dir"), false);
  assert.equal(args[args.indexOf("--local") + 1], "http://127.0.0.1:8080/docs/components/drawer");
  assert.equal(args[args.indexOf("--reference") + 1], "https://base-ui.com/react/components/drawer");
  assert.equal(args[args.indexOf("--match-by") + 1], "heading");
  assert.equal(args[args.indexOf("--target-filter") + 1], "Snap points");
  assert.equal(args[args.indexOf("--trigger") + 1], "click:button");
  assert.equal(args[args.indexOf("--capture-selector") + 1], "[role='dialog']");
  assert.equal(args[args.indexOf("--filmstrip") + 1], "0,150,350,650");
  assert.equal(args[args.indexOf("--color-scheme") + 1], "dark");
  assert.equal(args[args.indexOf("--run-name") + 1], sanitizeRunName("../unsafe/run name!"));
  assert.match(args[args.indexOf("--run-name") + 1], /^[A-Za-z0-9._-]+$/);
});

test("buildGuiDiffArgs emits default --action click:button when captureSelector is set without action/trigger", () => {
  const args = buildGuiDiffArgs({
    baseUrl: "http://127.0.0.1:8080",
    component: "drawer",
    refUrl: "https://base-ui.com/react/components/drawer",
    target: "Snap points",
    captureSelector: "[role='dialog']",
    colorScheme: "light",
    runName: "qa-dogfood-drawer",
  });

  assert.equal(args.includes("--action"), true);
  assert.equal(args[args.indexOf("--action") + 1], "click:button");
  assert.equal(args.includes("--trigger"), false);
  assert.equal(args[args.indexOf("--capture-selector") + 1], "[role='dialog']");
});

test("matchesComponentSlug and extractStorySlugsFromHrefs isolate dialog from alert-dialog and reject unrelated slugs even when < 20", () => {
  assert.equal(matchesComponentSlug("dialog", "dialog"), true);
  assert.equal(matchesComponentSlug("dialog-default", "dialog"), true);
  assert.equal(matchesComponentSlug("dialog-open-from-menu", "dialog"), true);
  assert.equal(matchesComponentSlug("alert-dialog", "dialog"), false);
  assert.equal(matchesComponentSlug("alert-dialog-default", "dialog"), false);
  assert.equal(matchesComponentSlug("dialogic-demo", "dialog"), false);
  assert.equal(matchesComponentSlug("popover-default", "dialog"), false);

  assert.equal(matchesComponentSlug("drawer", "drawer"), true);
  assert.equal(matchesComponentSlug("drawer-snap-points", "drawer"), true);
  assert.equal(matchesComponentSlug("alert-dialog", "alert-dialog"), true);
  assert.equal(matchesComponentSlug("alert-dialog-default", "alert-dialog"), true);

  const hrefs = [
    "/storybooxus/dialog",
    "/storybooxus/dialog-default",
    "/storybooxus/dialog-open-from-menu?theme=dark",
    "/storybooxus/dialog-default#section",
    "/storybooxus/alert-dialog",
    "/storybooxus/alert-dialog-default",
    "/storybooxus/popover-default",
    "/storybooxus/drawer-snap-points",
    "/docs/components/dialog",
  ];

  assert.deepEqual(extractStorySlugsFromHrefs(hrefs, "dialog"), [
    "dialog",
    "dialog-default",
    "dialog-open-from-menu",
  ]);
  assert.deepEqual(extractStorySlugsFromHrefs(hrefs, "alert-dialog"), [
    "alert-dialog",
    "alert-dialog-default",
  ]);
  assert.deepEqual(extractStorySlugsFromHrefs(hrefs, "drawer"), [
    "drawer-snap-points",
  ]);
});

test("resolveOverlaySelector and pickDialogMenuItem handle open-from-menu dialog chaining", () => {
  assert.equal(isDialogTargetStory("dialog", "dialog-default"), true);
  assert.equal(isDialogTargetStory("alert-dialog", "alert-dialog-default"), true);
  assert.equal(isDialogTargetStory("menu", "menu-open-from-menu"), true);
  assert.equal(isDialogTargetStory("menu", "menu-default"), false);

  assert.equal(
    resolveOverlaySelector("dialog", "dialog-open-from-menu"),
    "[role='dialog'], [role='alertdialog']",
  );
  assert.equal(
    resolveOverlaySelector("alert-dialog", "alert-dialog-default"),
    "[role='dialog'], [role='alertdialog']",
  );
  assert.equal(
    resolveOverlaySelector("menu", "menu-open-from-menu"),
    "[role='dialog'], [role='alertdialog']",
  );
  assert.equal(
    resolveOverlaySelector("menu", "menu-default"),
    "[role='dialog'], [role='alertdialog'], [role='menu'], [role='listbox'], [data-monoxus-preview-card-popup], [role='tooltip']",
  );
  assert.equal(
    resolveOverlaySelector("preview-card", "preview-card"),
    "[role='dialog'], [role='alertdialog'], [role='menu'], [role='listbox'], [data-monoxus-preview-card-popup], [role='tooltip']",
  );
  assert.equal(
    resolveOverlaySelector("tooltip", "tooltip"),
    "[role='dialog'], [role='alertdialog'], [role='menu'], [role='listbox'], [data-monoxus-preview-card-popup], [role='tooltip']",
  );

  // Prefers enabled menuitem matching dialog-opening keywords
  const matchedItem = pickDialogMenuItem([
    { textContent: "Edit profile", disabled: false },
    { textContent: "Delete account", disabled: true },
    { textContent: "Discard changes", ariaDisabled: "true" },
    { textContent: "Open dialog", dataDisabled: true },
    { textContent: "Delete item", disabled: false },
    { textContent: "Sign out", disabled: false },
  ]);
  assert.equal(matchedItem?.textContent, "Delete item");

  // Falls back to the last enabled menuitem when no keyword matches
  const fallbackItem = pickDialogMenuItem([
    { textContent: "Profile", disabled: false },
    { textContent: "Settings", disabled: false },
    { textContent: "Locked", disabled: true },
  ]);
  assert.equal(fallbackItem?.textContent, "Settings");

  // Returns null when all items are disabled or empty
  assert.equal(
    pickDialogMenuItem([{ textContent: "Delete", disabled: true }]),
    null,
  );
  assert.equal(pickDialogMenuItem([]), null);
});

test("buildBrowserScript embeds strict slug filtering and open-from-menu dialog chaining", () => {
  const opts = parseArgs([
    "--component",
    "dialog",
    "--modes",
    "raf,overlap",
  ]);
  const script = buildBrowserScript(opts);
  assert.equal(script.includes("slugs.size < 20"), false);
  assert.equal(script.includes("m[1].includes(comp)"), false);
  assert.equal(
    script.includes('m[1] === comp || m[1].startsWith(comp + "-")'),
    true,
  );
  assert.equal(script.includes('slug.endsWith("-open-from-menu")'), true);
  assert.equal(script.includes("[role='menuitem']"), true);
  assert.equal(script.includes("/delete|open|dialog|account|discard/i"), true);
  // Both raf and overlap pass { comp: cfg.component, slug } into page.evaluate
  const argMatches = script.match(/\}, \{ comp: cfg\.component, slug \}\);/g) || [];
  assert.equal(argMatches.length, 2);
});

test("hover overlay support for preview-card and tooltip: parseArgs, repeatable actions, defaults, and browser script", () => {
  assert.equal(isHoverOverlayComponent("preview-card"), true);
  assert.equal(isHoverOverlayComponent("tooltip"), true);
  assert.equal(isHoverOverlayComponent("popover"), false);

  assert.equal(
    resolveDefaultGuiDiffCapture("preview-card"),
    "[data-open][data-side][tabindex='-1']",
  );
  assert.equal(
    resolveDefaultGuiDiffCapture("tooltip"),
    "[role='tooltip'], [data-open][data-side]:not([aria-hidden])",
  );
  assert.equal(resolveDefaultGuiDiffCapture("drawer"), DEFAULT_GUI_DIFF_CAPTURE);

  assert.deepEqual(resolveDefaultGuiDiffActions("preview-card"), ["hover:a", "wait:800"]);
  assert.deepEqual(resolveDefaultGuiDiffActions("tooltip"), ["hover:button", "wait:800"]);
  assert.deepEqual(resolveDefaultGuiDiffActions("drawer"), []);

  // Component-aware defaults for preview-card
  const pcOpts = parseArgs(["--component", "preview-card", "--modes", "gui-diff"]);
  assert.equal(pcOpts.guiDiffCapture, "[data-open][data-side][tabindex='-1']");
  const pcArgs = buildGuiDiffArgs({
    component: pcOpts.component,
    refUrl: "https://base-ui.com/react/components/preview-card",
    captureSelector: pcOpts.guiDiffCapture,
    colorScheme: "light",
    runName: "qa-preview-card",
  });
  assert.deepEqual(
    pcArgs.reduce((acc, v, i) => (v === "--action" ? [...acc, pcArgs[i + 1]] : acc), []),
    ["hover:a", "wait:800"],
  );
  assert.equal(
    pcArgs[pcArgs.indexOf("--capture-selector") + 1],
    "[data-open][data-side][tabindex='-1']",
  );

  // Repeatable --gui-diff-action / --gui-diff-local-action / --gui-diff-ref-action
  const customOpts = parseArgs([
    "--component",
    "preview-card",
    "--gui-diff-action",
    "hover:a",
    "--gui-diff-action",
    "wait:900",
    "--gui-diff-local-action",
    "click:button",
    "--gui-diff-ref-action",
    "wait:100",
    "--gui-diff-capture",
    "[data-custom]",
  ]);
  assert.deepEqual(customOpts.guiDiffActions, ["hover:a", "wait:900"]);
  assert.deepEqual(customOpts.guiDiffLocalActions, ["click:button"]);
  assert.deepEqual(customOpts.guiDiffRefActions, ["wait:100"]);
  assert.equal(customOpts.guiDiffCapture, "[data-custom]");

  const customArgs = buildGuiDiffArgs({
    component: customOpts.component,
    refUrl: "https://base-ui.com/react/components/preview-card",
    actions: customOpts.guiDiffActions,
    localActions: customOpts.guiDiffLocalActions,
    refActions: customOpts.guiDiffRefActions,
    captureSelector: customOpts.guiDiffCapture,
    colorScheme: "dark",
    runName: "qa-custom-pc",
  });
  assert.deepEqual(
    customArgs.reduce((acc, v, i) => (v === "--action" ? [...acc, customArgs[i + 1]] : acc), []),
    ["hover:a", "wait:900"],
  );
  assert.deepEqual(
    customArgs.reduce(
      (acc, v, i) => (v === "--local-action" ? [...acc, customArgs[i + 1]] : acc),
      [],
    ),
    ["click:button"],
  );
  assert.deepEqual(
    customArgs.reduce(
      (acc, v, i) => (v === "--ref-action" ? [...acc, customArgs[i + 1]] : acc),
      [],
    ),
    ["wait:100"],
  );

  // Browser script embeds pointerenter + 1200ms poll + preview-card/tooltip selectors
  const script = buildBrowserScript(
    parseArgs(["--component", "preview-card", "--modes", "raf,overlap,occlusion"]),
  );
  assert.equal(script.includes('new PointerEvent("pointerenter"'), true);
  assert.equal(script.includes('pointerType: "mouse"'), true);
  assert.equal(script.includes("Date.now() + 1200"), true);
  assert.equal(script.includes("[data-monoxus-preview-card-popup]"), true);
  assert.equal(script.includes("[data-monoxus-preview-card-trigger]"), true);
  assert.equal(script.includes("[role='tooltip']"), true);
});

test("disclosure support for collapsible and accordion: helpers, parseArgs, gui-diff args, height raf, and browser script", () => {
  assert.equal(isDisclosureComponent("collapsible"), true);
  assert.equal(isDisclosureComponent("accordion"), true);
  assert.equal(isDisclosureComponent("popover"), false);

  assert.equal(resolveDefaultGuiDiffCapture("collapsible"), "");
  assert.equal(resolveDefaultGuiDiffCapture("accordion"), "");
  assert.equal(resolveDefaultGuiDiffTrigger("collapsible"), "click:button");
  assert.equal(resolveDefaultGuiDiffTrigger("accordion"), "click:button");
  assert.equal(resolveDefaultGuiDiffTrigger("popover"), "");

  // parseArgs omits captureSelector and sets trigger click:button for disclosure components
  const colOpts = parseArgs(["--component", "collapsible", "--modes", "gui-diff"]);
  assert.equal(colOpts.guiDiffCapture, "");
  assert.equal(colOpts.guiDiffTrigger, "click:button");

  const accArgs = buildGuiDiffArgs({
    component: "accordion",
    refUrl: "https://base-ui.com/react/components/accordion",
    captureSelector: "",
    colorScheme: "light",
    runName: "qa-accordion",
  });
  assert.equal(accArgs.includes("--capture-selector"), false);
  assert.equal(accArgs[accArgs.indexOf("--trigger") + 1], "click:button");

  // Height-monotonic trajectory analysis for disclosure panels
  const heightFrames = [
    { f: 0, height: 0 },
    { f: 1, height: 32.5 },
    { f: 2, height: 68.0 },
    { f: 3, height: 96.0 },
  ];
  const passHeight = analyzeMonotonicTrajectory(heightFrames, {
    axis: "height",
    direction: "down",
    tolerancePx: 2,
  });
  assert.equal(passHeight.ok, true);
  assert.equal(passHeight.first, 0);
  assert.equal(passHeight.last, 96);

  const regressHeight = analyzeMonotonicTrajectory(
    [
      { f: 0, height: 0 },
      { f: 1, height: 60 },
      { f: 2, height: 40 },
      { f: 3, height: 96 },
    ],
    { axis: "height", direction: "down", tolerancePx: 2 },
  );
  assert.equal(regressHeight.ok, false);
  assert.equal(regressHeight.maxReversePx, 20);

  // Browser script embeds aria-controls panel resolution, height capture, second-click reset, and stage/leaf-text overlap
  const script = buildBrowserScript(
    parseArgs(["--component", "accordion", "--modes", "raf,overlap"]),
  );
  assert.equal(script.includes('trigger.getAttribute("aria-controls")'), true);
  assert.equal(script.includes("height: Number(r.height.toFixed(2))"), true);
  assert.equal(script.includes('document.querySelector("[data-story-stage]")'), true);
  assert.equal(script.includes('trigger?.closest("[data-orientation], [data-state]")'), true);
  assert.equal(script.includes("if (isDisclosure)"), true);
});

test("scroll-area support: helpers, gui-diff filmstrip suppression, browser scrollProbe, and failure propagation", () => {
  assert.equal(isScrollAreaComponent("scroll-area"), true);
  assert.equal(isScrollAreaComponent("accordion"), false);
  assert.equal(resolveDefaultGuiDiffCapture("scroll-area"), "");

  const opts = parseArgs(["--component", "scroll-area", "--modes", "gui-diff"]);
  assert.equal(opts.guiDiffCapture, "");
  assert.equal(opts.guiDiffTrigger, "");

  // Default buildGuiDiffArgs for scroll-area omits --capture-selector and suppresses --filmstrip
  const staticArgs = buildGuiDiffArgs({
    component: "scroll-area",
    refUrl: "https://base-ui.com/react/components/scroll-area",
    captureSelector: opts.guiDiffCapture,
    colorScheme: "light",
    runName: "qa-scroll-area",
  });
  assert.equal(staticArgs.includes("--capture-selector"), false);
  assert.equal(staticArgs.includes("--filmstrip"), false);
  assert.equal(staticArgs.includes("--trigger"), false);

  // Explicit filmstrip override is respected for scroll-area
  const explicitFilmstripArgs = buildGuiDiffArgs({
    component: "scroll-area",
    refUrl: "https://base-ui.com/react/components/scroll-area",
    captureSelector: "",
    filmstrip: "0,200",
    colorScheme: "light",
    runName: "qa-scroll-area-fs",
  });
  assert.equal(explicitFilmstripArgs[explicitFilmstripArgs.indexOf("--filmstrip") + 1], "0,200");

  // Browser script embeds scroll-area root scoping, scrollProbe, and skips Escape dismissal
  const script = buildBrowserScript(
    parseArgs(["--component", "scroll-area", "--modes", "overlap"]),
  );
  assert.equal(script.includes('document.querySelector("[data-monoxus-scroll-area-root]")'), true);
  assert.equal(script.includes('document.querySelector("[data-monoxus-scroll-area-viewport]")'), true);
  assert.equal(script.includes("--scroll-area-overflow-y-start"), true);
  assert.equal(script.includes("data-has-overflow-y"), true);
  assert.equal(script.includes("data-overflow-y-start"), true);
  assert.equal(script.includes("if (isScrollArea)"), true);

  // scrollProbe failure propagates to overlap ok=false even when 0 element overlaps
  const passEval = evaluateOverlapSnapshot({
    slug: "scroll-area",
    mounted: true,
    controls: [],
    texts: [],
    scrollProbe: {
      ok: true,
      scrollableY: true,
      hasOverflowY: true,
      overflowYStart: true,
      overflowYStartPx: 60,
      thumbMoved: true,
    },
  });
  assert.equal(passEval.ok, true);
  assert.equal(passEval.scrollProbe.overflowYStartPx, 60);

  const failEval = evaluateOverlapSnapshot({
    slug: "scroll-area",
    mounted: true,
    controls: [],
    texts: [],
    scrollProbe: {
      ok: false,
      scrollableY: true,
      hasOverflowY: false,
      overflowYStart: false,
      overflowYStartPx: 0,
      thumbMoved: false,
    },
  });
  assert.equal(failEval.ok, false);
  assert.equal(failEval.overlaps.length, 0);
  assert.equal(failEval.scrollProbe.ok, false);
});

test("toast support: isToastComponent, trajectory direction, cleanup helper, and raf skips", () => {
  assert.equal(isToastComponent("toast"), true);
  assert.equal(isToastComponent("dialog"), false);

  assert.deepEqual(resolveRafTrajectoryOptions("toast", "toast"), {
    axis: "top",
    direction: "up",
    tolerancePx: 2,
  });
  assert.deepEqual(resolveRafTrajectoryOptions("toast", "toast-custom-position"), {
    axis: "top",
    direction: "down",
    tolerancePx: 2,
  });
  assert.deepEqual(resolveRafTrajectoryOptions("accordion", "accordion"), {
    axis: "height",
    direction: "down",
    tolerancePx: 2,
  });

  const script = buildBrowserScript(
    parseArgs(["--component", "toast", "--modes", "raf,overlap"]),
  );
  assert.equal(script.includes("const cleanupToasts = async (slug) =>"), true);
  assert.equal(script.includes("[data-close-button]"), true);
  assert.equal(script.includes("[role='region']"), true);
  assert.equal(script.includes("Date.now() + 1500"), true);
  assert.equal(script.includes("Date.now() + 2000"), true);
  assert.equal(script.includes('slug === "toast-anchored" || slug === "toast-deduplicate"'), true);
  assert.equal(script.includes("!btn || !btn.disabled"), true);
});

test("menu support: isMenuComponent, gui-diff defaults, menu trigger preference, and menu-open-on-hover", () => {
  assert.equal(isMenuComponent("menu"), true);
  assert.equal(isMenuComponent("popover"), false);
  assert.equal(
    resolveDefaultGuiDiffCapture("menu"),
    "[role='menu'], [data-monoxus-menu-popup]",
  );
  assert.deepEqual(resolveDefaultGuiDiffActions("menu"), [
    "click:button",
    "wait:300",
  ]);

  const opts = parseArgs(["--component", "menu", "--modes", "gui-diff"]);
  assert.equal(opts.guiDiffCapture, "[role='menu'], [data-monoxus-menu-popup]");
  const args = buildGuiDiffArgs({
    component: "menu",
    refUrl: "https://base-ui.com/react/components/menu",
    captureSelector: opts.guiDiffCapture,
    colorScheme: "light",
    runName: "qa-menu",
  });
  assert.equal(
    args[args.indexOf("--capture-selector") + 1],
    "[role='menu'], [data-monoxus-menu-popup]",
  );
  const actions = [];
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === "--action") actions.push(args[i + 1]);
  }
  assert.deepEqual(actions, ["click:button", "wait:300"]);

  const script = buildBrowserScript(
    parseArgs(["--component", "menu", "--modes", "raf,overlap,occlusion"]),
  );
  assert.equal(script.includes('"[data-monoxus-menu-trigger]"'), true);
  assert.equal(script.includes('slug === "menu-open-on-hover"'), true);
  assert.equal(
    script.split('slug === "menu-open-on-hover"').length - 1,
    2,
    "menu-open-on-hover hover branch must exist in both raf and overlap",
  );
  assert.equal(
    script.includes('new PointerEvent("pointerleave"'),
    true,
    "hover overlays must dispatch pointerleave before Escape",
  );
  assert.equal(
    script.includes("overlay = container.querySelector(overlaySel);"),
    true,
    "occlusion must stay preview-scoped without global body query",
  );
});

test("context-menu support: isContextMenuComponent, gui-diff local/ref right-click actions, and browser script", () => {
  assert.equal(isContextMenuComponent("context-menu"), true);
  assert.equal(isContextMenuComponent("menu"), false);
  assert.equal(resolveDefaultGuiDiffCapture("context-menu"), "[role='menu']");
  assert.deepEqual(resolveDefaultGuiDiffLocalActions("context-menu"), [
    "right-click:[data-monoxus-context-menu-trigger]",
    "wait:300",
  ]);
  assert.deepEqual(resolveDefaultGuiDiffRefActions("context-menu"), [
    "right-click:div[class*='Trigger']",
    "wait:300",
  ]);
  assert.deepEqual(resolveDefaultGuiDiffLocalActions("menu"), []);
  assert.deepEqual(resolveDefaultGuiDiffRefActions("menu"), []);

  const opts = parseArgs(["--component", "context-menu", "--modes", "gui-diff"]);
  assert.equal(opts.guiDiffCapture, "[role='menu']");
  const args = buildGuiDiffArgs({
    component: "context-menu",
    refUrl: "https://base-ui.com/react/components/context-menu",
    captureSelector: opts.guiDiffCapture,
    colorScheme: "light",
    runName: "qa-context-menu",
  });
  assert.equal(args[args.indexOf("--capture-selector") + 1], "[role='menu']");
  assert.equal(args.includes("--action"), false);
  const localActions = [];
  const refActions = [];
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === "--local-action") localActions.push(args[i + 1]);
    if (args[i] === "--ref-action") refActions.push(args[i + 1]);
  }
  assert.deepEqual(localActions, [
    "right-click:[data-monoxus-context-menu-trigger]",
    "wait:300",
  ]);
  assert.deepEqual(refActions, [
    "right-click:div[class*='Trigger']",
    "wait:300",
  ]);

  const script = buildBrowserScript(
    parseArgs(["--component", "context-menu", "--modes", "raf,overlap,occlusion"]),
  );
  assert.equal(script.includes('"[data-monoxus-context-menu-trigger]"'), true);
  assert.equal(script.includes('new MouseEvent("contextmenu"'), true);
  assert.equal(
    script.includes('cfg.modes.includes("occlusion") && cfg.component !== "context-menu"'),
    true,
  );
});

test("menubar support: isMenubarComponent, gui-diff defaults, and menubar trigger preference", () => {
  assert.equal(isMenubarComponent("menubar"), true);
  assert.equal(isMenubarComponent("menu"), false);
  assert.equal(resolveDefaultGuiDiffCapture("menubar"), "[role='menu']");
  assert.deepEqual(resolveDefaultGuiDiffActions("menubar"), [
    "click:[role='menubar'] button",
    "wait:300",
  ]);

  const opts = parseArgs(["--component", "menubar", "--modes", "gui-diff"]);
  assert.equal(opts.guiDiffCapture, "[role='menu']");
  const args = buildGuiDiffArgs({
    component: "menubar",
    refUrl: "https://base-ui.com/react/components/menubar",
    captureSelector: opts.guiDiffCapture,
    colorScheme: "light",
    runName: "qa-menubar",
  });
  assert.equal(args[args.indexOf("--capture-selector") + 1], "[role='menu']");
  const actions = [];
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === "--action") actions.push(args[i + 1]);
  }
  assert.deepEqual(actions, ["click:[role='menubar'] button", "wait:300"]);

  const script = buildBrowserScript(
    parseArgs(["--component", "menubar", "--modes", "raf,overlap,occlusion"]),
  );
  assert.equal(
    script.includes("\"[role='menubar'] [role='menuitem']:not([disabled])\""),
    true,
  );
});

test("select support: isSelectComponent, gui-diff defaults, combobox trigger preference, and data-side='none' occlusion exemption", () => {
  assert.equal(isSelectComponent("select"), true);
  assert.equal(isSelectComponent("menu"), false);
  assert.equal(resolveDefaultGuiDiffCapture("select"), "[role='listbox']");
  assert.deepEqual(resolveDefaultGuiDiffActions("select"), [
    "click:button[role='combobox']",
    "wait:300",
  ]);

  const opts = parseArgs(["--component", "select", "--modes", "gui-diff"]);
  assert.equal(opts.guiDiffCapture, "[role='listbox']");
  const args = buildGuiDiffArgs({
    component: "select",
    refUrl: "https://base-ui.com/react/components/select",
    captureSelector: opts.guiDiffCapture,
    colorScheme: "light",
    runName: "qa-select",
  });
  assert.equal(args[args.indexOf("--capture-selector") + 1], "[role='listbox']");
  const actions = [];
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === "--action") actions.push(args[i + 1]);
  }
  assert.deepEqual(actions, ["click:button[role='combobox']", "wait:300"]);

  const script = buildBrowserScript(
    parseArgs(["--component", "select", "--modes", "raf,overlap,occlusion"]),
  );
  assert.equal(
    script.includes("\"button[role='combobox']:not([disabled])\""),
    true,
  );
  assert.equal(
    script.includes("overlay.closest(\"[data-side='none']\")"),
    true,
  );
});

test("combobox support: isComboboxComponent, combobox overlay selector, gui-diff defaults, and trigger preference", () => {
  assert.equal(isComboboxComponent("combobox"), true);
  assert.equal(isComboboxComponent("select"), false);
  assert.equal(
    resolveOverlaySelector("combobox", "combobox"),
    "[data-combobox-popup], [data-combobox-content], [role='listbox']",
  );
  assert.equal(resolveDefaultGuiDiffCapture("combobox"), "[role='listbox']");
  assert.deepEqual(resolveDefaultGuiDiffActions("combobox"), [
    "click:input[role='combobox']",
    "wait:300",
  ]);

  const opts = parseArgs(["--component", "combobox", "--modes", "gui-diff"]);
  assert.equal(opts.guiDiffCapture, "[role='listbox']");
  const args = buildGuiDiffArgs({
    component: "combobox",
    refUrl: "https://base-ui.com/react/components/combobox",
    captureSelector: opts.guiDiffCapture,
    colorScheme: "light",
    runName: "qa-combobox",
  });
  assert.equal(args[args.indexOf("--capture-selector") + 1], "[role='listbox']");
  const actions = [];
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === "--action") actions.push(args[i + 1]);
  }
  assert.deepEqual(actions, ["click:input[role='combobox']", "wait:300"]);

  const script = buildBrowserScript(
    parseArgs(["--component", "combobox", "--modes", "raf,overlap,occlusion"]),
  );
  assert.equal(
    script.includes("\"[data-combobox-trigger], [data-combobox-input], input[role='combobox']\""),
    true,
  );
  assert.equal(
    script.includes('if (!overlay && comp === "combobox") { overlay = document.querySelector(overlaySel); }'),
    true,
  );
});

test("buildBrowserScript emits syntactically valid async JS for ego-browser vm", () => {
  for (const comp of [
    "scroll-area",
    "collapsible",
    "combobox",
    "context-menu",
    "dialog",
    "menu",
    "menubar",
    "select",
    "toast",
  ]) {
    const script = buildBrowserScript(
      parseArgs(["--component", comp, "--modes", "raf,overlap,occlusion,screenshots"]),
    );
    assert.doesNotThrow(
      () => new vm.Script(`(async () => {\n${script}\n})()`),
      `buildBrowserScript(${comp}) must compile cleanly in node:vm`,
    );
  }
});

test("parseArgs accepts --modes behavioral standalone and includes behavioral by default", () => {
  const standalone = parseArgs(["--component", "popover", "--modes", "behavioral"]);
  assert.deepEqual(standalone.modes, ["behavioral"]);

  const combined = parseArgs(["--component", "accordion", "--modes", "raf,behavioral"]);
  assert.deepEqual(combined.modes, ["raf", "behavioral"]);
});

test("Probe 1: disclosure settled-close evaluator enforces height <= 1 and hidden='until-found'", () => {
  assert.equal(isHiddenUntilFoundSlug("accordion-hidden-until-found"), true);
  assert.equal(isHiddenUntilFoundSlug("collapsible-hidden-until-found"), true);
  assert.equal(isHiddenUntilFoundSlug("accordion-default"), false);

  // Regular disclosure closed with height 0 passes
  const passRegular = evaluateDisclosureSettledClose({
    slug: "accordion",
    triggerFound: true,
    panelFound: true,
    closedHeight: 0,
    hiddenAttr: "",
  });
  assert.equal(passRegular.ok, true);

  // Regular disclosure unmounted after close passes
  const passUnmounted = evaluateDisclosureSettledClose({
    slug: "collapsible",
    triggerFound: true,
    panelFound: false,
    closedHeight: 0,
    hiddenAttr: null,
  });
  assert.equal(passUnmounted.ok, true);

  // Settled height > 1px fails
  const failHeight = evaluateDisclosureSettledClose({
    slug: "accordion",
    triggerFound: true,
    panelFound: true,
    closedHeight: 42.5,
    hiddenAttr: null,
  });
  assert.equal(failHeight.ok, false);
  assert.match(failHeight.reason, /42\.5px > 1px/);

  // hidden-until-found requires hidden="until-found" and height <= 1
  const passHiddenUntilFound = evaluateDisclosureSettledClose({
    slug: "accordion-hidden-until-found",
    triggerFound: true,
    panelFound: true,
    closedHeight: 0,
    hiddenAttr: "until-found",
  });
  assert.equal(passHiddenUntilFound.ok, true);
  assert.equal(passHiddenUntilFound.requireHiddenUntilFound, true);

  const failWrongHidden = evaluateDisclosureSettledClose({
    slug: "accordion-hidden-until-found",
    triggerFound: true,
    panelFound: true,
    closedHeight: 0,
    hiddenAttr: "",
  });
  assert.equal(failWrongHidden.ok, false);
  assert.match(failWrongHidden.reason, /hidden="until-found"/);

  const failUnmountedHiddenUntilFound = evaluateDisclosureSettledClose({
    slug: "collapsible-hidden-until-found",
    triggerFound: true,
    panelFound: false,
  });
  assert.equal(failUnmountedHiddenUntilFound.ok, false);

  const failMissingTrigger = evaluateDisclosureSettledClose({
    slug: "accordion",
    triggerFound: false,
  });
  assert.equal(failMissingTrigger.ok, false);
});

test("Probe 2: multi-trigger switch & animating evaluator catches stuck content, instant trigger-change, and frozen width", () => {
  assert.equal(isMultiTriggerStory("popover-animating"), true);
  assert.equal(isMultiTriggerStory("menu-animating"), true);
  assert.equal(isMultiTriggerStory("popover-controlled-multiple-triggers"), true);
  assert.equal(isMultiTriggerStory("preview-card-controlled-multiple-triggers"), true);
  assert.equal(isMultiTriggerStory("tooltip-multiple-triggers"), true);
  assert.equal(isMultiTriggerStory("menu-controlled-multiple-triggers"), false);
  assert.equal(isMultiTriggerStory("tooltip-detached-triggers"), false);
  assert.equal(isMultiTriggerStory("popover"), false);

  assert.equal(isAnimatingStory("menu-animating"), true);
  assert.equal(isAnimatingStory("menu-detached-triggers"), false);

  // Controlled multi-trigger pass
  const passControlled = evaluateMultiTriggerSwitch({
    slug: "preview-card-controlled-multiple-triggers",
    triggerCount: 3,
    text1: "Typography overview",
    text2: "Industrial design overview",
    popupRect1: { x: 100, y: 200, width: 240, height: 120 },
    popupRect2: { x: 220, y: 200, width: 240, height: 120 },
  });
  assert.equal(passControlled.ok, true);
  assert.equal(passControlled.contentChanged, true);

  // Stuck on Trigger 1 fails
  const failStuck = evaluateMultiTriggerSwitch({
    slug: "preview-card-controlled-multiple-triggers",
    triggerCount: 3,
    text1: "Typography overview",
    text2: "Typography overview",
    popupRect1: { x: 100, y: 200, width: 240, height: 120 },
    popupRect2: { x: 100, y: 200, width: 240, height: 120 },
  });
  assert.equal(failStuck.ok, false);
  assert.match(failStuck.reason, /did not change/);

  // Animating full pass: content changed, positioner moved, not instant trigger-change, popup resized
  const passAnimating = evaluateMultiTriggerSwitch({
    slug: "tooltip-animating",
    triggerCount: 3,
    text1: "Bold",
    text2: "Underline text",
    popupRect1: { x: 100, y: 80, width: 52, height: 28 },
    popupRect2: { x: 160, y: 80, width: 108, height: 28 },
    positionerRect1: { x: 100, y: 80, width: 52, height: 28 },
    positionerRect2: { x: 160, y: 80, width: 108, height: 28 },
    instantDuringSwitch: null,
  });
  assert.equal(passAnimating.ok, true);
  assert.equal(passAnimating.positionerMoved, true);
  assert.equal(passAnimating.notInstantTriggerChange, true);
  assert.equal(passAnimating.popupSizeChanged, true);

  // Animating with data-instant="trigger-change" fails
  const failInstant = evaluateMultiTriggerSwitch({
    slug: "popover-animating",
    triggerCount: 3,
    text1: "Shipping options",
    text2: "Profile settings and preferences",
    popupRect1: { x: 100, y: 120, width: 200, height: 100 },
    popupRect2: { x: 240, y: 120, width: 260, height: 140 },
    positionerRect1: { x: 100, y: 120, width: 200, height: 100 },
    positionerRect2: { x: 240, y: 120, width: 260, height: 140 },
    instantDuringSwitch: "trigger-change",
  });
  assert.equal(failInstant.ok, false);
  assert.match(failInstant.reason, /data-instant/);

  // Animating with frozen popup dimensions fails when text lengths differ
  const failFrozenSize = evaluateMultiTriggerSwitch({
    slug: "menu-animating",
    triggerCount: 3,
    text1: "Library",
    text2: "Playback Queue & History Controls",
    popupRect1: { x: 100, y: 120, width: 180, height: 110 },
    popupRect2: { x: 220, y: 120, width: 180.5, height: 110.2 },
    positionerRect1: { x: 100, y: 120, width: 180, height: 110 },
    positionerRect2: { x: 220, y: 120, width: 180.5, height: 110.2 },
    instantDuringSwitch: null,
  });
  assert.equal(failFrozenSize.ok, false);
  assert.match(failFrozenSize.reason, /frozen/);

  // Animating without positioner move fails
  const failNoMove = evaluateMultiTriggerSwitch({
    slug: "popover-animating",
    triggerCount: 2,
    text1: "Short",
    text2: "Much longer content",
    popupRect1: { x: 100, y: 120, width: 120, height: 60 },
    popupRect2: { x: 100, y: 120, width: 220, height: 90 },
    positionerRect1: { x: 100, y: 120, width: 120, height: 60 },
    positionerRect2: { x: 100, y: 120, width: 220, height: 90 },
    instantDuringSwitch: null,
  });
  assert.equal(failNoMove.ok, false);
  assert.match(failNoMove.reason, /positioner did not move/);
});

test("Probe 3: focus-return invariant resolves kinds and verifies invoker restoration", () => {
  assert.equal(isFocusReturnComponent("dialog"), true);
  assert.equal(isFocusReturnComponent("alert-dialog"), true);
  assert.equal(isFocusReturnComponent("popover"), true);
  assert.equal(isFocusReturnComponent("drawer"), true);
  assert.equal(isFocusReturnComponent("menu"), true);
  assert.equal(isFocusReturnComponent("accordion"), false);

  assert.equal(
    resolveFocusReturnKind("dialog", "dialog-controlled-multiple-triggers"),
    "programmatic",
  );
  assert.equal(
    resolveFocusReturnKind("dialog", "dialog-open-from-menu"),
    "open-from-menu",
  );
  assert.equal(
    resolveFocusReturnKind("alert-dialog", "alert-dialog-open-from-menu"),
    "open-from-menu",
  );
  assert.equal(resolveFocusReturnKind("dialog", "dialog"), null);
  assert.equal(
    resolveFocusReturnKind("tooltip", "tooltip-controlled-multiple-triggers"),
    null,
  );

  const passProg = evaluateFocusReturn({
    slug: "popover-controlled-multiple-triggers",
    kind: "programmatic",
    invokerFound: true,
    overlayOpened: true,
    returnedToInvoker: true,
    activeTag: "button",
    activeText: "Open programmatically",
    expectedText: "Open programmatically",
  });
  assert.equal(passProg.ok, true);

  const failBody = evaluateFocusReturn({
    slug: "dialog-open-from-menu",
    kind: "open-from-menu",
    invokerFound: true,
    overlayOpened: true,
    returnedToInvoker: false,
    activeTag: "body",
    activeText: "",
    expectedText: "Playlist",
  });
  assert.equal(failBody.ok, false);
  assert.match(failBody.reason, /expected focus on Playlist, got <body>/);

  const failWrongTrigger = evaluateFocusReturn({
    slug: "dialog-controlled-multiple-triggers",
    kind: "programmatic",
    invokerFound: true,
    overlayOpened: true,
    returnedToInvoker: false,
    activeTag: "button",
    activeText: "Open 2",
    expectedText: "Open programmatically",
  });
  assert.equal(failWrongTrigger.ok, false);
  assert.match(failWrongTrigger.reason, /Open 2/);
});

test("Probe 4: docs sticky TOC evaluator checks position='sticky' and top in [60, 150]", () => {
  const pass = evaluateStickyTocProbe({
    slug: "popover",
    viewportWidth: 1440,
    found: true,
    position: "sticky",
    top: 103,
    scrollY: 800,
  });
  assert.equal(pass.ok, true);

  const failStatic = evaluateStickyTocProbe({
    slug: "popover",
    viewportWidth: 1440,
    found: true,
    position: "static",
    top: -697,
    scrollY: 800,
  });
  assert.equal(failStatic.ok, false);
  assert.match(failStatic.reason, /position="sticky"/);
  assert.match(failStatic.reason, /top in \[60, 150\]/);

  const skipNarrow = evaluateStickyTocProbe({
    slug: "popover",
    viewportWidth: 1024,
    found: false,
  });
  assert.equal(skipNarrow.ok, true);
  assert.equal(skipNarrow.skipped, true);
});

test("Probe 5: API reference collapsible and codeblock scroll-anchor evaluators", () => {
  const passApi = evaluateApiReferenceCollapsibleProbe({
    slug: "dialog",
    found: true,
    initialExpanded: "false",
    afterOpenExpanded: "true",
    afterCloseExpanded: "false",
  });
  assert.equal(passApi.ok, true);

  const failApi = evaluateApiReferenceCollapsibleProbe({
    slug: "dialog",
    found: true,
    initialExpanded: "false",
    afterOpenExpanded: "false",
    afterCloseExpanded: "false",
  });
  assert.equal(failApi.ok, false);
  assert.match(failApi.reason, /expanded aria-expanded="true"/);

  const skipApi = evaluateApiReferenceCollapsibleProbe({
    slug: "visually-hidden",
    skipped: true,
    reason: "component has no non-universal props",
  });
  assert.equal(skipApi.ok, true);
  assert.equal(skipApi.skipped, true);
  assert.equal(skipApi.reason, "component has no non-universal props");

  const passAnchor = evaluateCodeblockScrollAnchorProbe({
    slug: "dialog",
    foundExpand: true,
    foundCollapse: true,
    rectTopBefore: 200,
    rectTopAfter: 201.5,
  });
  assert.equal(passAnchor.ok, true);
  assert.equal(passAnchor.driftPx, 1.5);

  const failUnderHeader = evaluateCodeblockScrollAnchorProbe({
    slug: "dialog",
    foundExpand: true,
    foundCollapse: true,
    rectTopBefore: 200,
    rectTopAfter: -180,
  });
  assert.equal(failUnderHeader.ok, false);
  assert.match(failUnderHeader.reason, /< 71px/);
  assert.match(failUnderHeader.reason, /drift/);

  const failDrift = evaluateCodeblockScrollAnchorProbe({
    slug: "dialog",
    foundExpand: true,
    foundCollapse: true,
    rectTopBefore: 200,
    rectTopAfter: 215,
  });
  assert.equal(failDrift.ok, false);
  assert.match(failDrift.reason, /drift 15px > 4px/);

  const skipNoExpand = evaluateCodeblockScrollAnchorProbe({
    slug: "separator",
    foundExpand: false,
    foundCollapse: false,
  });
  assert.equal(skipNoExpand.ok, true);
  assert.equal(skipNoExpand.skipped, true);
});

test("evaluateBehavioralProbe dispatches all 6 probe types and buildBrowserScript compiles with behavioral mode", () => {
  assert.equal(
    evaluateBehavioralProbe({
      probe: "disclosure-settled-close",
      slug: "accordion-hidden-until-found",
      triggerFound: true,
      panelFound: true,
      closedHeight: 0,
      hiddenAttr: "until-found",
    }).ok,
    true,
  );
  assert.equal(
    evaluateBehavioralProbe({
      probe: "docs-sticky-toc",
      slug: "dialog",
      viewportWidth: 1440,
      found: true,
      position: "sticky",
      top: 103,
      scrollY: 800,
    }).ok,
    true,
  );
  assert.equal(evaluateBehavioralProbe({ probe: "unknown-probe" }).ok, false);

  for (const comp of [
    "accordion",
    "collapsible",
    "popover",
    "preview-card",
    "tooltip",
    "menu",
    "dialog",
    "alert-dialog",
    "drawer",
  ]) {
    const script = buildBrowserScript(
      parseArgs(["--component", comp, "--modes", "behavioral"]),
    );
    assert.equal(script.includes('cfg.modes.includes("behavioral")'), true);
    assert.equal(script.includes('aside[aria-label="On this page"]'), true);
    assert.equal(script.includes("[data-monoxus-collapsible-trigger]"), true);
    assert.equal(script.includes('probe: "disclosure-settled-close"'), true);
    assert.equal(script.includes('probe: "multi-trigger-switch"'), true);
    assert.equal(script.includes('probe: "focus-return"'), true);
    assert.equal(
      script.includes("/open programmatically|open .*\\(controlled\\)/i"),
      true,
    );
    assert.equal(script.includes('slug.endsWith("-detached-triggers")'), false);
    assert.equal(script.includes('slug.endsWith("-multiple-triggers")'), true);
    assert.equal(script.includes('probe: "codeblock-scroll-anchor"'), true);
    assert.doesNotThrow(
      () => new vm.Script(`(async () => {\n${script}\n})()`),
      `buildBrowserScript(${comp}, behavioral) must compile cleanly in node:vm`,
    );
  }
});

test("Probe 3 (Wave 7.6): resolveFocusReturnScenarios covers real-pointer matrix across all 9 overlay families", () => {
  // Expanded isFocusReturnComponent
  for (const comp of [
    "dialog",
    "alert-dialog",
    "popover",
    "drawer",
    "menu",
    "menubar",
    "select",
    "combobox",
    "context-menu",
    "preview-card",
  ]) {
    assert.equal(isFocusReturnComponent(comp), true, `${comp} should be focus-return component`);
  }
  assert.equal(isFocusReturnComponent("accordion"), false);
  assert.equal(isFocusReturnComponent("tooltip"), false);

  // Legacy resolveFocusReturnKind remains untouched
  assert.equal(resolveFocusReturnKind("dialog", "dialog"), null);
  assert.equal(resolveFocusReturnKind("menu", "menu"), null);
  assert.equal(
    resolveFocusReturnKind("popover", "popover-controlled-multiple-triggers"),
    "programmatic",
  );
  assert.equal(
    resolveFocusReturnKind("dialog", "dialog-open-from-menu"),
    "open-from-menu",
  );

  // Programmatic & open-from-menu
  assert.deepEqual(
    resolveFocusReturnScenarios("dialog", "dialog-controlled-multiple-triggers"),
    ["programmatic"],
  );
  assert.deepEqual(
    resolveFocusReturnScenarios("alert-dialog", "alert-dialog-open-from-menu"),
    ["open-from-menu"],
  );

  // Hover-leave stories
  assert.deepEqual(resolveFocusReturnScenarios("menu", "menu-open-on-hover"), [
    "hover-leave",
  ]);
  assert.deepEqual(
    resolveFocusReturnScenarios("popover", "popover-open-on-hover"),
    ["hover-leave"],
  );
  assert.deepEqual(resolveFocusReturnScenarios("preview-card", "preview-card"), [
    "hover-leave",
  ]);

  // Hero & core overlay stories
  for (const slug of [
    "menu",
    "menu-nested",
    "menu-detached-triggers",
    "menu-arrow",
  ]) {
    assert.deepEqual(resolveFocusReturnScenarios("menu", slug), [
      "item-click",
      "trigger-reclick",
      "outside-click",
      "escape",
    ]);
  }
  assert.deepEqual(resolveFocusReturnScenarios("menu", "menu-animating"), [
    "item-click",
    "trigger-reclick",
    "outside-click",
    "escape",
    "trigger-switch-close",
  ]);
  assert.deepEqual(
    resolveFocusReturnScenarios("menu", "menu-controlled-multiple-triggers"),
    ["programmatic", "modal-inactive-trigger-dismiss"],
  );
  assert.deepEqual(resolveFocusReturnScenarios("menubar", "menubar"), [
    "item-click",
    "trigger-reclick",
    "outside-click",
    "escape",
  ]);
  for (const slug of ["popover", "popover-detached-triggers"]) {
    assert.deepEqual(resolveFocusReturnScenarios("popover", slug), [
      "trigger-reclick",
      "outside-click",
      "escape",
    ]);
  }
  assert.deepEqual(resolveFocusReturnScenarios("popover", "popover-animating"), [
    "trigger-reclick",
    "outside-click",
    "escape",
    "trigger-switch-close",
  ]);
  assert.deepEqual(
    resolveFocusReturnScenarios("popover", "popover-controlled-multiple-triggers"),
    ["programmatic", "trigger-switch-close"],
  );
  for (const slug of ["select", "select-grouped"]) {
    assert.deepEqual(resolveFocusReturnScenarios("select", slug), [
      "item-click",
      "outside-click",
      "escape",
    ]);
  }
  // select-multiple explicitly excludes item-click (stays open on selection)
  assert.deepEqual(resolveFocusReturnScenarios("select", "select-multiple"), [
    "outside-click",
    "escape",
  ]);
  for (const slug of ["dialog", "dialog-detached-triggers"]) {
    assert.deepEqual(resolveFocusReturnScenarios("dialog", slug), [
      "close-btn-click",
      "outside-click",
      "escape",
    ]);
  }
  // alert-dialog excludes outside-click (pointer dismiss disabled)
  assert.deepEqual(resolveFocusReturnScenarios("alert-dialog", "alert-dialog"), [
    "close-btn-click",
    "escape",
  ]);
  for (const slug of ["drawer", "drawer-detached"]) {
    assert.deepEqual(resolveFocusReturnScenarios("drawer", slug), [
      "close-btn-click",
      "outside-click",
      "escape",
    ]);
  }
  // combobox excludes outside-click and verifies item-click + escape
  assert.deepEqual(resolveFocusReturnScenarios("combobox", "combobox"), [
    "item-click",
    "escape",
  ]);
  assert.deepEqual(resolveFocusReturnScenarios("tooltip", "tooltip"), []);
  assert.deepEqual(resolveFocusReturnScenarios("accordion", "accordion"), []);

  // Verify buildBrowserScript emits real pointer calls and submenu exclusion
  const menuScript = buildBrowserScript(
    parseArgs(["--component", "menu", "--modes", "behavioral"]),
  );
  assert.equal(menuScript.includes("page.mouse.move("), true);
  assert.equal(menuScript.includes("page.mouse.click("), true);
  assert.equal(menuScript.includes(":not([aria-haspopup='menu'])"), true);
  assert.doesNotThrow(
    () => new vm.Script(`(async () => {\n${menuScript}\n})()`),
  );
});

test("Probe 3 (Wave 7.6): evaluateFocusReturn supports scenario, expectFocusStolen, expectFocusVisible, and overlayClosed", () => {
  // hover-leave pass: focus stays on <body>
  const hoverPass = evaluateFocusReturn({
    slug: "menu-open-on-hover",
    kind: "hover-leave",
    scenario: "hover-leave",
    expectFocusStolen: false,
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: false,
    activeTag: "body",
    activeText: "",
    expectedText: "Song",
  });
  assert.equal(hoverPass.probe, "focus-return");
  assert.equal(hoverPass.ok, true);
  assert.equal(hoverPass.scenario, "hover-leave");
  assert.equal(hoverPass.returnedToInvoker, false);

  // hover-leave fail: focus stolen to trigger
  const hoverFail = evaluateFocusReturn({
    slug: "popover-open-on-hover",
    kind: "hover-leave",
    scenario: "hover-leave",
    expectFocusStolen: false,
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: true,
    activeTag: "button",
    activeText: "Notifications",
    expectedText: "Notifications",
  });
  assert.equal(hoverFail.ok, false);
  assert.match(hoverFail.reason, /hover-leave stole focus/);

  // escape requires :focus-visible === true when focusVisible is reported
  const escPass = evaluateFocusReturn({
    slug: "menu",
    kind: "escape",
    scenario: "escape",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: true,
    focusVisible: true,
    expectFocusVisible: true,
    activeTag: "button",
    activeText: "Song",
    expectedText: "Song",
  });
  assert.equal(escPass.ok, true);
  assert.equal(escPass.focusVisible, true);

  const escFailFv = evaluateFocusReturn({
    slug: "menu",
    kind: "escape",
    scenario: "escape",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: true,
    focusVisible: false,
    expectFocusVisible: true,
    activeTag: "button",
    activeText: "Song",
    expectedText: "Song",
  });
  assert.equal(escFailFv.ok, false);
  assert.match(escFailFv.reason, /:focus-visible=true/);

  // overlayClosed === false fails even if activeElement happened to be invoker
  const stillOpenFail = evaluateFocusReturn({
    slug: "popover",
    kind: "outside-click",
    scenario: "outside-click",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: false,
    returnedToInvoker: true,
    activeTag: "button",
    activeText: "Notifications",
    expectedText: "Notifications",
  });
  assert.equal(stillOpenFail.ok, false);
  assert.match(stillOpenFail.reason, /overlay remained open/);
});

test("Probe 2 & 3 (Wave 7.7): modal Probe 2 exclusion, trigger-switch-close, and modal-inactive-trigger-dismiss", () => {
  // trigger-switch-close pass (focus returns to Trigger 2)
  const switchPass = evaluateFocusReturn({
    slug: "menu-animating",
    kind: "trigger-switch-close",
    scenario: "trigger-switch-close",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: true,
    activeTag: "button",
    activeText: "Edit",
    expectedText: "Edit",
  });
  assert.equal(switchPass.ok, true);
  assert.equal(switchPass.scenario, "trigger-switch-close");

  // trigger-switch-close fail (focus mistakenly returned to Trigger 1)
  const switchFail = evaluateFocusReturn({
    slug: "popover-controlled-multiple-triggers",
    kind: "trigger-switch-close",
    scenario: "trigger-switch-close",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: false,
    activeTag: "button",
    activeText: "Trigger 1",
    expectedText: "Trigger 2",
  });
  assert.equal(switchFail.ok, false);
  assert.match(switchFail.reason, /\[trigger-switch-close\] expected focus on Trigger 2/);

  // modal-inactive-trigger-dismiss pass (Trigger 2 blocked, menu closed, focus on Trigger 1)
  const modalPass = evaluateFocusReturn({
    slug: "menu-controlled-multiple-triggers",
    kind: "modal-inactive-trigger-dismiss",
    scenario: "modal-inactive-trigger-dismiss",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    inactiveTriggerBlocked: true,
    returnedToInvoker: true,
    activeTag: "button",
    activeText: "Trigger 1",
    expectedText: "Trigger 1",
  });
  assert.equal(modalPass.ok, true);
  assert.equal(modalPass.inactiveTriggerBlocked, true);

  // modal-inactive-trigger-dismiss fail when Trigger 2 was not blocked
  const modalUnblockedFail = evaluateFocusReturn({
    slug: "menu-controlled-multiple-triggers",
    kind: "modal-inactive-trigger-dismiss",
    scenario: "modal-inactive-trigger-dismiss",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    inactiveTriggerBlocked: false,
    returnedToInvoker: true,
    activeTag: "button",
    activeText: "Trigger 1",
    expectedText: "Trigger 1",
  });
  assert.equal(modalUnblockedFail.ok, false);
  assert.match(modalUnblockedFail.reason, /inactive trigger was not blocked/);

  // modal-inactive-trigger-dismiss fail when menu stayed open
  const modalStillOpenFail = evaluateFocusReturn({
    slug: "menu-controlled-multiple-triggers",
    kind: "modal-inactive-trigger-dismiss",
    scenario: "modal-inactive-trigger-dismiss",
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: false,
    inactiveTriggerBlocked: true,
    returnedToInvoker: false,
    activeTag: "button",
    activeText: "Trigger 2",
    expectedText: "Trigger 1",
  });
  assert.equal(modalStillOpenFail.ok, false);
  assert.match(modalStillOpenFail.reason, /overlay remained open/);

  // buildBrowserScript emits modal Probe 2 exclusion and both new Probe 3 scenarios
  const script = buildBrowserScript(
    parseArgs(["--component", "menu", "--modes", "behavioral"]),
  );
  assert.equal(script.includes('slug !== "menu-controlled-multiple-triggers"'), true);
  assert.equal(script.includes('"trigger-switch-close"'), true);
  assert.equal(script.includes('"modal-inactive-trigger-dismiss"'), true);
  assert.doesNotThrow(
    () => new vm.Script(`(async () => {\n${script}\n})()`),
  );
});

test("Wave 8A navigation-menu support: predicate, gui-diff defaults, multi-trigger, focus-return matrix & browser script", () => {
  assert.equal(isNavigationMenuComponent("navigation-menu"), true);
  assert.equal(isNavigationMenuComponent("menubar"), false);
  assert.equal(
    resolveDefaultGuiDiffCapture("navigation-menu"),
    "nav[data-open][data-side][tabindex='-1']",
  );
  assert.deepEqual(resolveDefaultGuiDiffActions("navigation-menu"), [
    "hover:nav button",
    "wait:400",
  ]);
  assert.equal(
    resolveDefaultGuiDiffTrigger("navigation-menu"),
    "hover:nav button",
  );
  const navGuiArgs = buildGuiDiffArgs({
    localUrl: "http://127.0.0.1:8080/docs/components/navigation-menu",
    refUrl: "https://base-ui.com/react/components/navigation-menu",
    runName: "w8a-nav",
    colorScheme: "light",
    component: "navigation-menu",
    captureSelector: resolveDefaultGuiDiffCapture("navigation-menu"),
    trigger: resolveDefaultGuiDiffTrigger("navigation-menu"),
  });
  assert.equal(navGuiArgs.includes("--action"), true);
  assert.equal(navGuiArgs.includes("hover:nav button"), true);
  assert.equal(navGuiArgs.includes("--trigger"), true);
  assert.equal(isMultiTriggerStory("navigation-menu"), true);
  assert.equal(isMultiTriggerStory("navigation-menu-nested-inline"), true);
  assert.equal(isMultiTriggerStory("navigation-menu-nested"), false);
  assert.equal(isFocusReturnComponent("navigation-menu"), true);
  assert.deepEqual(
    resolveFocusReturnScenarios("navigation-menu", "navigation-menu"),
    ["escape", "trigger-reclick", "hover-leave", "outside-click"],
  );
  assert.deepEqual(
    resolveFocusReturnScenarios("navigation-menu", "navigation-menu-nested"),
    [],
  );

  // outside-click with expectFocusStolen: false passes when focus stays on <body>
  const outsidePass = evaluateFocusReturn({
    slug: "navigation-menu",
    kind: "outside-click",
    scenario: "outside-click",
    expectFocusStolen: false,
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: false,
    activeTag: "body",
    activeText: "",
    expectedText: "Overview",
  });
  assert.equal(outsidePass.ok, true);

  // outside-click with expectFocusStolen: false fails if focus was stolen back to invoker
  const outsideStealFail = evaluateFocusReturn({
    slug: "navigation-menu",
    kind: "outside-click",
    scenario: "outside-click",
    expectFocusStolen: false,
    invokerFound: true,
    overlayOpened: true,
    overlayClosed: true,
    returnedToInvoker: true,
    activeTag: "button",
    activeText: "Overview",
    expectedText: "Overview",
  });
  assert.equal(outsideStealFail.ok, false);
  assert.match(outsideStealFail.reason, /outside-click stole focus/);

  // buildBrowserScript compiles cleanly and embeds navigation-menu selectors & portaled occlusion lookup
  const script = buildBrowserScript(
    parseArgs([
      "--component",
      "navigation-menu",
      "--modes",
      "raf,overlap,occlusion,behavioral",
    ]),
  );
  assert.equal(script.includes("nav[data-open][data-side][tabindex='-1']"), true);
  assert.equal(script.includes("[data-monoxus-navigation-menu-trigger]:not([disabled])"), true);
  assert.equal(script.includes('storySlug === "navigation-menu-nested-inline"'), true);
  assert.doesNotThrow(
    () => new vm.Script(`(async () => {\n${script}\n})()`),
    "buildBrowserScript(navigation-menu) must compile cleanly in node:vm",
  );
});

test("Wave 8B tabs support: predicate, gui-diff defaults, raf direction, tabs-interaction probe & browser script", () => {
  assert.equal(isTabsComponent("tabs"), true);
  assert.equal(isTabsComponent("menubar"), false);
  assert.equal(resolveDefaultGuiDiffCapture("tabs"), "");
  assert.equal(resolveDefaultGuiDiffTrigger("tabs"), "click:[role='tab']:nth-of-type(2)");
  assert.deepEqual(resolveDefaultGuiDiffActions("tabs"), []);
  assert.deepEqual(resolveRafTrajectoryOptions("tabs", "tabs"), {
    axis: "left",
    direction: "right",
    tolerancePx: 2,
  });

  // analyzeMonotonicTrajectory handles direction: "right" on left axis
  const rightOk = analyzeMonotonicTrajectory(
    [
      { f: 0, left: 0 },
      { f: 1, left: 24 },
      { f: 2, left: 68 },
      { f: 3, left: 92 },
    ],
    { axis: "left", direction: "right", tolerancePx: 2 },
  );
  assert.equal(rightOk.ok, true);
  const rightJumpFail = analyzeMonotonicTrajectory(
    [
      { f: 0, left: 0 },
      { f: 1, left: 60 },
      { f: 2, left: 20 },
      { f: 3, left: 92 },
    ],
    { axis: "left", direction: "right", tolerancePx: 2 },
  );
  assert.equal(rightJumpFail.ok, false);

  // evaluateTabsInteraction passes on valid sample and catches stuck ending panel or auto-activation
  const baseTabsSample = {
    probe: "tabs-interaction",
    slug: "tabs-animated-panels",
    tabsCount: 3,
    initialTab0Selected: true,
    initialTab0Active: true,
    initialIndicatorHidden: false,
    initialIndicatorWidth: 80,
    initialIndicatorHeight: 33,
    initialIndicatorWidthDiff: 0.5,
    initialIndicatorLeftDiff: 0,
    afterClickTab1Selected: true,
    afterClickTab1Active: true,
    afterClickTab0Selected: false,
    afterClickTab0Active: false,
    afterClickDirection: "right",
    afterClickIndicatorLeftIncreased: true,
    afterClickIndicatorLeftDiff: 0.5,
    afterClickPanelSwitched: true,
    afterClickVisiblePanelCount: 1,
    afterClickStuckEndingCount: 0,
    afterBackDirection: "left",
    afterBackIndicatorReturned: true,
    arrowMovedFocusToTab1: true,
    arrowDidNotActivateTab1: true,
    enterActivatedTab1: true,
  };
  assert.equal(evaluateBehavioralProbe(baseTabsSample).ok, true);
  assert.equal(
    evaluateTabsInteraction({ ...baseTabsSample, afterClickStuckEndingCount: 1 }).ok,
    false,
  );
  assert.equal(
    evaluateTabsInteraction({ ...baseTabsSample, arrowDidNotActivateTab1: false }).ok,
    false,
  );

  // buildBrowserScript compiles cleanly for tabs
  const script = buildBrowserScript(
    parseArgs(["--component", "tabs", "--modes", "raf,overlap,behavioral"]),
  );
  assert.equal(script.includes('probe: "tabs-interaction"'), true);
  assert.equal(script.includes("[role='tablist'] [role='presentation']"), true);
  assert.doesNotThrow(
    () => new vm.Script(`(async () => {\n${script}\n})()`),
    "buildBrowserScript(tabs) must compile cleanly in node:vm",
  );
});

test("Wave 8C toolbar support: predicate, inline gui-diff & filmstrip suppression, focus-return, toolbar-interaction probe & browser script", () => {
  assert.equal(isToolbarComponent("toolbar"), true);
  assert.equal(isToolbarComponent("tabs"), false);
  assert.equal(resolveDefaultGuiDiffCapture("toolbar"), "");
  assert.deepEqual(resolveDefaultGuiDiffActions("toolbar"), []);
  assert.equal(isFocusReturnComponent("toolbar"), true);
  assert.deepEqual(resolveFocusReturnScenarios("toolbar", "toolbar"), [
    "item-click",
    "outside-click",
    "escape",
  ]);

  // buildGuiDiffArgs suppresses default filmstrip for toolbar static capture
  const guiArgs = buildGuiDiffArgs({
    component: "toolbar",
    refUrl: "https://base-ui.com/react/components/toolbar",
    captureSelector: "",
    runName: "wave8c-toolbar",
  });
  assert.equal(guiArgs.includes("--filmstrip"), false);
  assert.equal(guiArgs.includes("--capture-selector"), false);

  // evaluateToolbarInteraction passes on valid sample and catches duplicate tabindex=0 or broken roving
  const validSample = {
    probe: "toolbar-interaction",
    slug: "toolbar",
    toolbarFound: true,
    orientation: "horizontal",
    separatorOrientation: "vertical",
    tabZeroCount: 1,
    rovingSequenceOk: true,
    rovingSteps: ["Align Right", "$", "%", "combobox", "Edited 51m ago", "Align Left"],
    selectOpened: true,
    selectUpdatedToArial: true,
    selectFocusReturnedToTrigger: true,
  };
  assert.equal(evaluateBehavioralProbe(validSample).ok, true);
  assert.equal(evaluateToolbarInteraction({ ...validSample, tabZeroCount: 2 }).ok, false);
  assert.equal(
    evaluateToolbarInteraction({ ...validSample, selectFocusReturnedToTrigger: false }).ok,
    false,
  );

  // buildBrowserScript compiles cleanly for toolbar
  const script = buildBrowserScript(
    parseArgs(["--component", "toolbar", "--modes", "raf,overlap,occlusion,behavioral"]),
  );
  assert.equal(script.includes('probe: "toolbar-interaction"'), true);
  assert.equal(script.includes('if (isToolbarComp && slug !== "toolbar")'), true);
  assert.doesNotThrow(
    () => new vm.Script(`(async () => {\n${script}\n})()`),
    "buildBrowserScript(toolbar) must compile cleanly in node:vm",
  );
});

test("Wave 7.8: hover-gap-bridge scenario resolution, off-arrow gap geometry, and evaluator", () => {
  assert.equal(isHoverGapBridgeStory("menu-open-on-hover"), true);
  assert.equal(isHoverGapBridgeStory("popover-open-on-hover"), true);
  assert.equal(isHoverGapBridgeStory("preview-card"), true);
  assert.equal(isHoverGapBridgeStory("navigation-menu"), true);
  assert.equal(isHoverGapBridgeStory("menu"), false);
  assert.equal(isHoverGapBridgeStory("popover"), false);
  assert.equal(isHoverGapBridgeStory("navigation-menu-nested"), false);

  // Bottom placement where trigger is narrower than popup (popover-open-on-hover): x = trigger.left + 2, y = trigger.bottom + 4
  const bottomGap = computeOffArrowGapPoint(
    { left: 100, right: 180, top: 40, bottom: 72 },
    { left: 60, right: 260, top: 80, bottom: 200 },
  );
  assert.deepEqual(bottomGap, { x: 102, y: 76, gapPx: 8, side: "bottom" });

  // Top placement
  const topGap = computeOffArrowGapPoint(
    { left: 100, right: 180, top: 200, bottom: 232 },
    { left: 60, right: 260, top: 80, bottom: 192 },
  );
  assert.deepEqual(topGap, { x: 102, y: 196, gapPx: 8, side: "top" });

  // Right placement
  const rightGap = computeOffArrowGapPoint(
    { left: 40, right: 120, top: 100, bottom: 140 },
    { left: 128, right: 280, top: 80, bottom: 220 },
  );
  assert.deepEqual(rightGap, { x: 124, y: 102, gapPx: 8, side: "right" });

  // Left placement
  const leftGap = computeOffArrowGapPoint(
    { left: 240, right: 320, top: 100, bottom: 140 },
    { left: 80, right: 232, top: 80, bottom: 220 },
  );
  assert.deepEqual(leftGap, { x: 236, y: 102, gapPx: 8, side: "left" });

  assert.equal(computeOffArrowGapPoint(null, null), null);

  // Evaluator pass & dispatch
  const passSample = {
    probe: "hover-gap-bridge",
    slug: "popover-open-on-hover",
    triggerFound: true,
    overlayOpened: true,
    gapPoint: bottomGap,
    stayedOpenInGap: true,
    closedOnExit: true,
  };
  assert.equal(evaluateBehavioralProbe(passSample).ok, true);

  // Fails when closing inside gap
  const failGap = evaluateHoverGapBridge({
    ...passSample,
    stayedOpenInGap: false,
  });
  assert.equal(failGap.ok, false);
  assert.match(failGap.reason, /600ms in off-arrow/);

  // Fails when staying open on exit
  const failExit = evaluateHoverGapBridge({
    ...passSample,
    closedOnExit: false,
  });
  assert.equal(failExit.ok, false);
  assert.match(failExit.reason, /remained open after moving pointer outside/);

  // Fails when trigger missing or overlay never opened
  assert.equal(
    evaluateHoverGapBridge({ slug: "menu-open-on-hover", triggerFound: false }).ok,
    false,
  );
  assert.equal(
    evaluateHoverGapBridge({
      slug: "menu-open-on-hover",
      triggerFound: true,
      overlayOpened: false,
    }).ok,
    false,
  );
});

test("Wave 7.8: hover-click-stick scenario resolution and evaluator (<500ms stick vs >=500ms patient close)", () => {
  assert.equal(isHoverClickStickStory("menu-open-on-hover"), true);
  assert.equal(isHoverClickStickStory("popover-open-on-hover"), true);
  assert.equal(isHoverClickStickStory("preview-card"), false);
  assert.equal(isHoverClickStickStory("menu"), false);

  const validSample = {
    probe: "hover-click-stick",
    slug: "menu-open-on-hover",
    triggerFound: true,
    fastOpened: true,
    fastElapsedMs: 65,
    stuckAfterFastClick: true,
    survivedLeaveAfterFastClick: true,
    closedOnSecondClick: true,
    resetClosed: true,
    patientOpened: true,
    patientClosedOnClick: true,
  };
  assert.equal(evaluateBehavioralProbe(validSample).ok, true);

  // Fast click closed instead of sticking
  const failStick = evaluateHoverClickStick({
    ...validSample,
    stuckAfterFastClick: false,
  });
  assert.equal(failStick.ok, false);
  assert.match(failStick.reason, /sticking open/);

  // Fast click exceeded 500ms threshold
  const failThreshold = evaluateHoverClickStick({
    ...validSample,
    fastElapsedMs: 520,
  });
  assert.equal(failThreshold.ok, false);
  assert.match(failThreshold.reason, /exceeded 500ms/);

  // Click-promoted overlay closed on mouse leave to (5,5)
  const failLeave = evaluateHoverClickStick({
    ...validSample,
    survivedLeaveAfterFastClick: false,
  });
  assert.equal(failLeave.ok, false);
  assert.match(failLeave.reason, /neutral \(5,5\)/);

  // 2nd click did not close
  const failSecondClick = evaluateHoverClickStick({
    ...validSample,
    closedOnSecondClick: false,
  });
  assert.equal(failSecondClick.ok, false);
  assert.match(failSecondClick.reason, /second trigger click/);

  // Reset between sub-checks failed
  const failReset = evaluateHoverClickStick({
    ...validSample,
    resetClosed: false,
  });
  assert.equal(failReset.ok, false);
  assert.match(failReset.reason, /reset closed/);

  // Patient click (>=500ms) did not close
  const failPatient = evaluateHoverClickStick({
    ...validSample,
    patientClosedOnClick: false,
  });
  assert.equal(failPatient.ok, false);
  assert.match(failPatient.reason, />=500ms patient trigger click/);
});

test("Wave 7.8: preview-card-trigger-click scenario resolution, evaluator, and browser script compilation", () => {
  assert.equal(isPreviewCardTriggerClickStory("preview-card"), true);
  assert.equal(isPreviewCardTriggerClickStory("popover-open-on-hover"), false);
  assert.equal(isPreviewCardTriggerClickStory("menu-open-on-hover"), false);

  const validSample = {
    probe: "preview-card-trigger-click",
    slug: "preview-card",
    triggerFound: true,
    overlayOpened: true,
    clickPrevented: true,
    stayedOpenAfterClick: true,
    closedOnLeave: true,
  };
  assert.equal(evaluateBehavioralProbe(validSample).ok, true);

  const failClosedOnClick = evaluatePreviewCardTriggerClick({
    ...validSample,
    stayedOpenAfterClick: false,
  });
  assert.equal(failClosedOnClick.ok, false);
  assert.match(failClosedOnClick.reason, /closed when clicking its hover-opened trigger/);

  const failNoPrevent = evaluatePreviewCardTriggerClick({
    ...validSample,
    clickPrevented: false,
  });
  assert.equal(failNoPrevent.ok, false);
  assert.match(failNoPrevent.reason, /preventDefault/);

  const failLeave = evaluatePreviewCardTriggerClick({
    ...validSample,
    closedOnLeave: false,
  });
  assert.equal(failLeave.ok, false);
  assert.match(failLeave.reason, /remained open after moving pointer away/);

  // Verify buildBrowserScript embeds all 3 probes, <=25ms polling, preventDefault cleanup, and compiles cleanly
  for (const comp of ["menu", "popover", "preview-card", "navigation-menu"]) {
    const script = buildBrowserScript(
      parseArgs(["--component", comp, "--modes", "behavioral"]),
    );
    assert.equal(script.includes('probe: "hover-gap-bridge"'), true);
    assert.equal(script.includes('probe: "hover-click-stick"'), true);
    assert.equal(script.includes('probe: "preview-card-trigger-click"'), true);
    assert.equal(script.includes("waitForOverlayState(overlaySel, true, 1500, 20)"), true);
    assert.equal(script.includes("e.preventDefault()"), true);
    assert.equal(script.includes('el.removeEventListener("click", state.handler)'), true);
    assert.doesNotThrow(
      () => new vm.Script(`(async () => {\n${script}\n})()`),
      `buildBrowserScript(${comp}, behavioral) must compile cleanly in node:vm`,
    );
  }
});

test("Wave 8F: enabled-control-cursor invariant evaluator and browser script embedding", () => {
  assert.match(ENABLED_CONTROL_SELECTOR, /button/);
  assert.match(ENABLED_CONTROL_SELECTOR, /\[role="button"\]/);
  assert.match(ENABLED_CONTROL_SELECTOR, /\[role="menuitem"\]/);
  assert.match(ENABLED_CONTROL_SELECTOR, /\[role="tab"\]/);
  assert.match(ENABLED_CONTROL_SELECTOR, /\[role="option"\]/);

  const clean = evaluateBehavioralProbe({
    probe: "enabled-control-cursor",
    slug: "toolbar",
    scannedCount: 6,
    violations: [],
  });
  assert.equal(clean.ok, true);
  assert.equal(clean.scannedCount, 6);
  assert.equal(clean.violationCount, 0);

  const failing = evaluateEnabledControlCursor({
    slug: "toolbar",
    scannedCount: 6,
    violations: [
      { tag: "button", role: null, text: "$", className: "data-[focusable]:cursor-not-allowed", cursor: "not-allowed" },
      { tag: "button", role: null, text: "%", className: "data-[focusable]:cursor-not-allowed", cursor: "not-allowed" },
    ],
  });
  assert.equal(failing.ok, false);
  assert.equal(failing.violationCount, 2);
  assert.match(failing.reason, /2 enabled interactive control\(s\) computed cursor: not-allowed/);

  const skipped = evaluateEnabledControlCursor({ slug: "toolbar", skipped: true, reason: "n/a" });
  assert.equal(skipped.ok, true);
  assert.equal(skipped.skipped, true);

  const script = buildBrowserScript(parseArgs(["--component", "toolbar", "--modes", "behavioral"]));
  assert.equal(script.includes('probe: "enabled-control-cursor"'), true);
  assert.equal(script.includes('cursor === "not-allowed"'), true);
  assert.doesNotThrow(
    () => new vm.Script(`(async () => {\n${script}\n})()`),
    "buildBrowserScript(toolbar, behavioral) must compile cleanly in node:vm",
  );
});

test("Wave 8F: nested-submenu-hover predicate, evaluator, and browser script compilation", () => {
  assert.equal(isNestedSubmenuHoverStory("navigation-menu-nested"), true);
  assert.equal(isNestedSubmenuHoverStory("navigation-menu"), false);
  assert.equal(isNestedSubmenuHoverStory("navigation-menu-nested-inline"), false);
  assert.equal(isNestedSubmenuHoverStory("toolbar"), false);

  const validSample = {
    probe: "nested-submenu-hover",
    slug: "navigation-menu-nested",
    outerTriggerFound: true,
    outerOpened: true,
    nestedTriggerFound: true,
    nestedOpened: true,
    nestedOffsetParentOutsideOuterViewport: true,
    nestedPositionerOutsideOuterPositioner: true,
    contentRight: 1116,
    viewportRight: 1116,
    widthAt150ms: 418,
    widthAt500ms: 418,
    bothOpenAfterPointerTransit: true,
    bothClosedAfterBlankLeave: true,
  };
  const pass = evaluateBehavioralProbe(validSample);
  assert.equal(pass.ok, true);
  assert.equal(pass.rightOverflowPx, 0);
  assert.equal(pass.widthSnapDeltaPx, 0);

  const failPreTeleport = evaluateNestedSubmenuHover({
    ...validSample,
    nestedOffsetParentOutsideOuterViewport: false,
  });
  assert.equal(failPreTeleport.ok, false);
  assert.match(failPreTeleport.reason, /offsetParent is inside outer Viewport/);

  const failRightClip = evaluateNestedSubmenuHover({
    ...validSample,
    contentRight: 1132,
    viewportRight: 1116,
  });
  assert.equal(failRightClip.ok, false);
  assert.equal(failRightClip.rightOverflowPx, 16);
  assert.match(failRightClip.reason, /clipped by 16px/);

  const failWidthSnap = evaluateNestedSubmenuHover({
    ...validSample,
    widthAt150ms: 402,
    widthAt500ms: 418,
  });
  assert.equal(failWidthSnap.ok, false);
  assert.equal(failWidthSnap.widthSnapDeltaPx, 16);
  assert.match(failWidthSnap.reason, /snapped by 16px/);

  const failHoverTransit = evaluateNestedSubmenuHover({
    ...validSample,
    bothOpenAfterPointerTransit: false,
  });
  assert.equal(failHoverTransit.ok, false);
  assert.match(failHoverTransit.reason, /closed after moving real pointer into nested Positioner/);

  const failBlankLeave = evaluateNestedSubmenuHover({
    ...validSample,
    bothClosedAfterBlankLeave: false,
  });
  assert.equal(failBlankLeave.ok, false);
  assert.match(failBlankLeave.reason, /remained open after moving real pointer to blank space/);

  const script = buildBrowserScript(
    parseArgs(["--component", "navigation-menu", "--modes", "behavioral"]),
  );
  assert.equal(script.includes('probe: "nested-submenu-hover"'), true);
  assert.equal(script.includes("nestedOffsetParentOutsideOuterViewport"), true);
  assert.equal(script.includes("bothOpenAfterPointerTransit"), true);
  assert.equal(script.includes("bothClosedAfterBlankLeave"), true);
  assert.doesNotThrow(
    () => new vm.Script(`(async () => {\n${script}\n})()`),
    "buildBrowserScript(navigation-menu, behavioral) must compile cleanly in node:vm",
  );
});

test("Wave 9: Forms & Selection predicates, gui-diff defaults, filmstrip, ENABLED_CONTROL_SELECTOR, and behavioral probes", () => {
  assert.equal(isCheckboxComponent("checkbox"), true);
  assert.equal(isRadioGroupComponent("radio-group"), true);
  assert.equal(isSwitchComponent("switch"), true);
  assert.equal(isToggleComponent("toggle"), true);
  assert.equal(isToggleGroupComponent("toggle-group"), true);
  assert.equal(isFieldComponent("field"), true);
  assert.equal(isLabelComponent("label"), true);

  assert.equal(ENABLED_CONTROL_SELECTOR.includes('[role="checkbox"]'), true);
  assert.equal(ENABLED_CONTROL_SELECTOR.includes('[role="radio"]'), true);
  assert.equal(ENABLED_CONTROL_SELECTOR.includes('[role="switch"]'), true);

  for (const comp of [
    "checkbox",
    "radio-group",
    "switch",
    "toggle",
    "toggle-group",
    "field",
    "label",
  ]) {
    assert.equal(resolveDefaultGuiDiffCapture(comp), "");
  }

  assert.equal(resolveDefaultGuiDiffTrigger("switch"), "click:[role='switch']");
  const switchArgs = buildGuiDiffArgs({
    component: "switch",
    refUrl: "https://base-ui.com/react/components/switch",
    colorScheme: "light",
    runName: "qa-switch",
  });
  assert.equal(switchArgs.includes("--trigger"), true);
  assert.equal(switchArgs.includes("--filmstrip"), true);

  for (const staticComp of [
    "checkbox",
    "radio-group",
    "toggle",
    "toggle-group",
    "field",
    "label",
  ]) {
    const args = buildGuiDiffArgs({
      component: staticComp,
      refUrl: `https://base-ui.com/react/components/${staticComp}`,
      colorScheme: "light",
      runName: `qa-${staticComp}`,
    });
    assert.equal(
      args.includes("--filmstrip"),
      false,
      `${staticComp} should suppress default filmstrip`,
    );
  }

  const probes = [
    ["checkbox-interaction", evaluateCheckboxInteraction, "checkbox"],
    ["radio-group-interaction", evaluateRadioGroupInteraction, "radio-group"],
    ["switch-interaction", evaluateSwitchInteraction, "switch"],
    ["toggle-interaction", evaluateToggleInteraction, "toggle"],
    ["toggle-group-interaction", evaluateToggleGroupInteraction, "toggle-group"],
    ["field-interaction", evaluateFieldInteraction, "field"],
    ["label-interaction", evaluateLabelInteraction, "label"],
  ];
  for (const [probeName, fn, slug] of probes) {
    assert.equal(
      evaluateBehavioralProbe({ probe: probeName, slug, found: true, checks: { a: true } }).ok,
      true,
    );
    assert.equal(fn({ slug, found: true, checks: { a: false } }).ok, false);
    assert.equal(fn({ slug, found: false, checks: {} }).ok, false);
    const script = buildBrowserScript(parseArgs(["--component", slug, "--modes", "behavioral"]));
    assert.equal(script.includes(`probe: "${probeName}"`), true);
    assert.doesNotThrow(
      () => new vm.Script(`(async () => {\n${script}\n})()`),
      `buildBrowserScript(${slug}, behavioral) must compile cleanly in node:vm`,
    );
  }
});

test("Wave 10: Sliders, Progress & Data Display predicates, gui-diff defaults, filmstrip, ENABLED_CONTROL_SELECTOR, and behavioral probes", () => {
  assert.equal(isSliderComponent("slider"), true);
  assert.equal(isOtpFieldComponent("otp-field"), true);
  assert.equal(isMeterComponent("meter"), true);
  assert.equal(isProgressComponent("progress"), true);
  assert.equal(isAvatarComponent("avatar"), true);
  assert.equal(isSeparatorComponent("separator"), true);

  assert.equal(ENABLED_CONTROL_SELECTOR.includes('[role="slider"]'), true);

  const wave10Components = [
    "slider",
    "otp-field",
    "meter",
    "progress",
    "avatar",
    "separator",
  ];
  for (const comp of wave10Components) {
    assert.equal(resolveDefaultGuiDiffCapture(comp), "");
    const args = buildGuiDiffArgs({
      component: comp,
      refUrl: `https://base-ui.com/react/components/${comp}`,
      colorScheme: "light",
      runName: `qa-${comp}`,
    });
    assert.equal(
      args.includes("--filmstrip"),
      false,
      `${comp} should suppress default filmstrip`,
    );
  }

  const probes = [
    ["slider-interaction", evaluateSliderInteraction, "slider"],
    ["otp-field-interaction", evaluateOtpFieldInteraction, "otp-field"],
    ["meter-interaction", evaluateMeterInteraction, "meter"],
    ["progress-interaction", evaluateProgressInteraction, "progress"],
    ["avatar-interaction", evaluateAvatarInteraction, "avatar"],
    ["separator-interaction", evaluateSeparatorInteraction, "separator"],
  ];
  for (const [probeName, fn, slug] of probes) {
    assert.equal(
      evaluateBehavioralProbe({ probe: probeName, slug, found: true, checks: { a: true } }).ok,
      true,
    );
    assert.equal(fn({ slug, found: true, checks: { a: false } }).ok, false);
    assert.equal(fn({ slug, found: false, checks: {} }).ok, false);
    const script = buildBrowserScript(parseArgs(["--component", slug, "--modes", "behavioral"]));
    assert.equal(script.includes(`probe: "${probeName}"`), true);
    assert.doesNotThrow(
      () => new vm.Script(`(async () => {\n${script}\n})()`),
      `buildBrowserScript(${slug}, behavioral) must compile cleanly in node:vm`,
    );
  }
});

test("Wave 11: Command, Carousel, Pagination, Rating Group, Resizable & Utilities predicates, gui-diff defaults, overlay/focus guards, and behavioral probes", () => {
  assert.equal(isCommandComponent("command"), true);
  assert.equal(isCarouselComponent("carousel"), true);
  assert.equal(isPaginationComponent("pagination"), true);
  assert.equal(isRatingGroupComponent("rating-group"), true);
  assert.equal(isResizableComponent("resizable"), true);
  assert.equal(isAccessibleIconComponent("accessible-icon"), true);
  assert.equal(isAspectRatioComponent("aspect-ratio"), true);
  assert.equal(isVisuallyHiddenComponent("visually-hidden"), true);

  assert.equal(ENABLED_CONTROL_SELECTOR.includes('[role="separator"][tabindex]'), true);
  assert.equal(ENABLED_CONTROL_SELECTOR.includes("[data-rating-group-item]"), true);

  assert.equal(isDialogTargetStory("command", "command-dialog"), true);
  assert.equal(isDialogTargetStory("command", "command"), false);
  assert.equal(isFocusReturnComponent("command"), true);
  assert.deepEqual(resolveFocusReturnScenarios("command", "command-dialog"), [
    "escape",
    "outside-click",
  ]);
  assert.deepEqual(resolveFocusReturnScenarios("command", "command"), []);

  const wave11Components = [
    "command",
    "carousel",
    "pagination",
    "rating-group",
    "resizable",
    "accessible-icon",
    "aspect-ratio",
    "visually-hidden",
  ];
  for (const comp of wave11Components) {
    assert.equal(resolveDefaultGuiDiffCapture(comp), "");
    const args = buildGuiDiffArgs({
      component: comp,
      refUrl: `https://ui.shadcn.com/docs/components/base/${comp}`,
      target: "Hero",
      colorScheme: "light",
      runName: `qa-${comp}`,
    });
    assert.equal(
      args.includes("--filmstrip"),
      false,
      `${comp} should suppress default filmstrip`,
    );
    assert.equal(args.includes("--target-filter"), true);
    if (comp === "rating-group") {
      const selIdx = args.indexOf("--selector");
      assert.equal(args[selIdx + 1], "[data-slot='preview'], .preview");
    }
  }

  const probes = [
    ["command-interaction", evaluateCommandInteraction, "command"],
    ["carousel-interaction", evaluateCarouselInteraction, "carousel"],
    ["pagination-interaction", evaluatePaginationInteraction, "pagination"],
    ["rating-group-interaction", evaluateRatingGroupInteraction, "rating-group"],
    ["resizable-interaction", evaluateResizableInteraction, "resizable"],
    ["accessible-icon-interaction", evaluateAccessibleIconInteraction, "accessible-icon"],
    ["aspect-ratio-interaction", evaluateAspectRatioInteraction, "aspect-ratio"],
    ["visually-hidden-interaction", evaluateVisuallyHiddenInteraction, "visually-hidden"],
  ];
  for (const [probeName, fn, slug] of probes) {
    assert.equal(
      evaluateBehavioralProbe({ probe: probeName, slug, found: true, checks: { a: true } }).ok,
      true,
    );
    assert.equal(fn({ slug, found: true, checks: { a: false } }).ok, false);
    assert.equal(fn({ slug, found: false, checks: {} }).ok, false);
    const script = buildBrowserScript(
      parseArgs(["--component", slug, "--modes", "raf,overlap,occlusion,behavioral"]),
    );
    assert.equal(script.includes(`probe: "${probeName}"`), true);
    assert.doesNotThrow(
      () => new vm.Script(`(async () => {\n${script}\n})()`),
      `buildBrowserScript(${slug}) must compile cleanly in node:vm`,
    );
  }
});

test("Wave 12: Date & Time predicates, spinbutton cursor, inline/picker gui-diff & focus-return hooks, and 8 behavioral probes", () => {
  assert.equal(isCalendarComponent("calendar"), true);
  assert.equal(isRangeCalendarComponent("range-calendar"), true);
  assert.equal(isDateFieldComponent("date-field"), true);
  assert.equal(isTimeFieldComponent("time-field"), true);
  assert.equal(isDateRangeFieldComponent("date-range-field"), true);
  assert.equal(isTimeRangeFieldComponent("time-range-field"), true);
  assert.equal(isDatePickerComponent("date-picker"), true);
  assert.equal(isDateRangePickerComponent("date-range-picker"), true);

  assert.equal(ENABLED_CONTROL_SELECTOR.includes('[role="spinbutton"]'), true);

  const inlineWave12 = [
    "calendar",
    "range-calendar",
    "date-field",
    "time-field",
    "date-range-field",
    "time-range-field",
  ];
  for (const comp of inlineWave12) {
    assert.equal(resolveDefaultGuiDiffCapture(comp), "");
    assert.equal(isFocusReturnComponent(comp), false);
    const args = buildGuiDiffArgs({
      component: comp,
      refUrl: `https://bits-ui.com/docs/components/${comp}`,
      colorScheme: "light",
      runName: `qa-${comp}`,
    });
    assert.equal(args.includes("--filmstrip"), false, `${comp} should suppress default filmstrip`);
    const selIdx = args.indexOf("--selector");
    assert.equal(args[selIdx + 1].includes(".preview"), true, `${comp} selector should include .preview`);
  }

  for (const comp of ["date-picker", "date-range-picker"]) {
    assert.equal(isFocusReturnComponent(comp), true);
    const cap = resolveDefaultGuiDiffCapture(comp);
    assert.equal(cap.includes(`[data-${comp}-content]`), true);
    assert.equal(cap.includes("[data-popover-content]"), true);
    const acts = resolveDefaultGuiDiffActions(comp);
    assert.equal(acts.includes("click:button[data-segment='trigger']"), true);
    const ovSel = resolveOverlaySelector(comp, comp);
    assert.equal(ovSel.includes(`[data-${comp}-content]`), true);
    const args = buildGuiDiffArgs({
      component: comp,
      refUrl: `https://bits-ui.com/docs/components/${comp}`,
      captureSelector: cap,
      colorScheme: "light",
      runName: `qa-${comp}`,
    });
    assert.equal(args.includes("--filmstrip"), true, `${comp} should keep default filmstrip`);
    const selIdx = args.indexOf("--selector");
    assert.equal(args[selIdx + 1].includes(".preview"), true, `${comp} selector should include .preview`);
  }

  assert.deepEqual(resolveFocusReturnScenarios("date-picker", "date-picker"), [
    "item-click",
    "trigger-reclick",
    "outside-click",
    "escape",
  ]);
  assert.deepEqual(resolveFocusReturnScenarios("date-range-picker", "date-range-picker"), [
    "trigger-reclick",
    "outside-click",
    "escape",
  ]);

  const probes = [
    ["calendar-interaction", evaluateCalendarInteraction, "calendar"],
    ["range-calendar-interaction", evaluateRangeCalendarInteraction, "range-calendar"],
    ["date-field-interaction", evaluateDateFieldInteraction, "date-field"],
    ["time-field-interaction", evaluateTimeFieldInteraction, "time-field"],
    ["date-range-field-interaction", evaluateDateRangeFieldInteraction, "date-range-field"],
    ["time-range-field-interaction", evaluateTimeRangeFieldInteraction, "time-range-field"],
    ["date-picker-interaction", evaluateDatePickerInteraction, "date-picker"],
    ["date-range-picker-interaction", evaluateDateRangePickerInteraction, "date-range-picker"],
  ];
  for (const [probeName, fn, slug] of probes) {
    assert.equal(
      evaluateBehavioralProbe({ probe: probeName, slug, found: true, checks: { a: true } }).ok,
      true,
    );
    assert.equal(fn({ slug, found: true, checks: { a: false } }).ok, false);
    assert.equal(fn({ slug, found: false, checks: {} }).ok, false);
    const script = buildBrowserScript(
      parseArgs(["--component", slug, "--modes", "raf,overlap,occlusion,behavioral"]),
    );
    assert.equal(script.includes(`probe: "${probeName}"`), true);
    assert.doesNotThrow(
      () => new vm.Script(`(async () => {\n${script}\n})()`),
      `buildBrowserScript(${slug}) must compile cleanly in node:vm`,
    );
  }
});
