//! Registry of concise Rust type definitions displayed inside the API Reference
//! `Type` column popover for recurring complex enum and struct types.

const PLACEMENT_SIDE_DEF: &str =
    "pub enum PlacementSide {\n    Top,\n    Right,\n    Bottom, // default\n    Left,\n}";

const PLACEMENT_ALIGN_DEF: &str =
    "pub enum PlacementAlign {\n    Start,\n    Center, // default\n    End,\n}";

const DIRECTION_DEF: &str = "pub enum Direction {\n    Ltr, // default\n    Rtl,\n}";

const ORIENTATION_BOTH_DEF: &str =
    "pub enum Orientation {\n    Horizontal, // default\n    Vertical,\n    Both,\n}";

const ORIENTATION_TWO_AXIS_DEF: &str =
    "pub enum Orientation {\n    Horizontal, // default\n    Vertical,\n}";

const ORIENTATION_VERTICAL_DEFAULT_DEF: &str =
    "pub enum Orientation {\n    Horizontal,\n    Vertical, // default\n}";

const CHECKED_STATE_DEF: &str =
    "pub enum CheckedState {\n    Checked,\n    Unchecked, // default\n    Indeterminate,\n}";

const TYPE_DEFINITIONS: &[(&str, &str)] = &[
    // Foundation / shared public types
    (
        "ChangeEvent",
        "pub struct ChangeEvent<T> {\n    pub fn value(&self) -> &T;\n    pub fn into_value(self) -> T;\n    pub fn reason(&self) -> ChangeReason;\n    pub fn source(&self) -> ChangeSource;\n    pub fn cancel(&self);\n    pub fn is_canceled(&self) -> bool;\n    pub fn allow_propagation(&self);\n    pub fn is_dismissal(&self) -> bool;\n}",
    ),
    (
        "CloseAutoFocusEvent",
        "pub struct CloseAutoFocusEvent {\n    pub fn prevent_default(&self);\n    pub fn is_default_prevented(&self) -> bool;\n}",
    ),
    (
        "OpenAutoFocusEvent",
        "pub struct OpenAutoFocusEvent {\n    pub fn prevent_default(&self);\n    pub fn is_default_prevented(&self) -> bool;\n}",
    ),
    (
        "EscapeKeyDownEvent",
        "pub struct EscapeKeyDownEvent {\n    pub fn prevent_default(&self);\n    pub fn is_default_prevented(&self) -> bool;\n}",
    ),
    (
        "PointerDownOutsideEvent",
        "pub struct PointerDownOutsideEvent {\n    pub fn prevent_default(&self);\n    pub fn is_default_prevented(&self) -> bool;\n}",
    ),
    (
        "InteractOutsideEvent",
        "pub struct InteractOutsideEvent {\n    pub fn prevent_default(&self);\n    pub fn is_default_prevented(&self) -> bool;\n}",
    ),
    (
        "FloatingPositionMethod",
        "pub enum FloatingPositionMethod {\n    Absolute, // default\n    Fixed,\n}",
    ),
    (
        "DismissBehavior",
        "pub enum DismissBehavior {\n    Close, // default\n    DeferOtherwiseClose,\n    DeferOtherwiseIgnore,\n    Ignore,\n}",
    ),
    ("PlacementSide", PLACEMENT_SIDE_DEF),
    ("PlacementAlign", PLACEMENT_ALIGN_DEF),
    (
        "StickyStrategy",
        "pub enum StickyStrategy {\n    Partial, // default\n    Always,\n}",
    ),
    (
        "FloatingContentChildProps",
        "pub struct FloatingContentChildProps {\n    pub wrapper_props: Vec<Attribute>,\n    pub props: Vec<Attribute>,\n}",
    ),
    (
        "ChildProps",
        "pub struct ChildProps<S = ()> {\n    pub props: Vec<Attribute>,\n    pub state: S,\n}",
    ),
    (
        "TransitionStatus",
        "pub enum TransitionStatus {\n    None, // default\n    Starting,\n    Idle,\n    Ending,\n}",
    ),
    (
        "PortalHost",
        "pub enum PortalHost {\n    Default,\n    Inline,\n    Named(Cow<'static, str>),\n}",
    ),
    ("CheckedState", CHECKED_STATE_DEF),
    ("Direction", DIRECTION_DEF),
    ("Orientation", ORIENTATION_BOTH_DEF),
    (
        "SwipeDirection",
        "pub enum SwipeDirection {\n    Top,\n    Right,\n    Bottom,\n    Left,\n}",
    ),
    (
        "CalendarDate",
        "pub struct CalendarDate {\n    pub year: i32,\n    pub month: u8,\n    pub day: u8,\n}",
    ),
    (
        "DateValue",
        "pub enum DateValue {\n    Date(CalendarDate),\n    DateTime(CalendarDateTime),\n}",
    ),
    (
        "DateRange",
        "pub type DateRange = ChronoRange<CalendarDate>;\n\npub struct ChronoRange<T> {\n    pub start: Option<T>,\n    pub end: Option<T>,\n}",
    ),
    (
        "DateValueRange",
        "pub type DateValueRange = ChronoRange<DateValue>;\n\npub struct ChronoRange<T> {\n    pub start: Option<T>,\n    pub end: Option<T>,\n}",
    ),
    (
        "TimeValue",
        "pub enum TimeValue {\n    Time(CalendarTime),\n    DateTime(CalendarDateTime),\n}",
    ),
    (
        "TimeRange",
        "pub type TimeRange = ChronoRange<TimeValue>;\n\npub struct ChronoRange<T> {\n    pub start: Option<T>,\n    pub end: Option<T>,\n}",
    ),
    (
        "Granularity",
        "pub enum Granularity {\n    Day, // default\n    Hour,\n    Minute,\n    Second,\n}",
    ),
    (
        "TimeGranularity",
        "pub enum TimeGranularity {\n    Hour,\n    Minute, // default\n    Second,\n}",
    ),
    (
        "SegmentKind",
        "pub enum SegmentKind {\n    Year,\n    Month,\n    Day,\n    Hour,\n    Minute,\n    Second,\n    DayPeriod,\n    TimeZoneName,\n    Literal,\n}",
    ),
    (
        "EditableSegmentKind",
        "pub enum EditableSegmentKind {\n    Year,\n    Month,\n    Day,\n    Hour,\n    Minute,\n    Second,\n    DayPeriod,\n}",
    ),
    (
        "CalendarLocale",
        "pub enum CalendarLocale {\n    EnUs, // default\n    EnGb,\n    KoKr,\n    Iso,\n    Custom(CalendarLabels),\n}",
    ),
    (
        "WeekdayFormat",
        "pub enum WeekdayFormat {\n    Narrow, // default\n    Short,\n    Long,\n}",
    ),
    (
        "MonthFormat",
        "pub enum MonthFormat {\n    Long, // default\n    Short,\n    Narrow,\n    Numeric,\n    TwoDigit,\n}",
    ),
    (
        "YearFormat",
        "pub enum YearFormat {\n    Numeric, // default\n    TwoDigit,\n}",
    ),
    (
        "HourCycle",
        "pub enum HourCycle {\n    H12, // default\n    H24,\n}",
    ),
    (
        "Weekday",
        "pub enum Weekday {\n    Sunday = 0, // default\n    Monday = 1,\n    Tuesday = 2,\n    Wednesday = 3,\n    Thursday = 4,\n    Friday = 5,\n    Saturday = 6,\n}",
    ),
    (
        "SelectionMode",
        "pub enum SelectionMode {\n    Single, // default\n    Multiple,\n}",
    ),
    // Component-namespaced distinct types
    (
        "Button::Type",
        "// monoxus::Button::Type\npub enum Type {\n    Button, // default\n    Submit,\n    Reset,\n}",
    ),
    (
        "Checkbox::Type",
        "// monoxus::Checkbox::Type\npub enum Type {\n    Button, // default\n    Submit,\n    Reset,\n}",
    ),
    (
        "Switch::Type",
        "// monoxus::Switch::Type\npub enum Type {\n    Button, // default\n    Submit,\n    Reset,\n}",
    ),
    (
        "Toggle::Type",
        "// monoxus::Toggle::Type\npub enum Type {\n    Button, // default\n    Submit,\n    Reset,\n}",
    ),
    (
        "Button::AsyncAction",
        "// monoxus::Button::AsyncAction\n// Pass an async closure directly to `on_action` (`|_| async { ... }` or `|| async { ... }`).\npub struct AsyncAction { /* Rc<RefCell<dyn FnMut(MouseEvent) -> Pin<Box<dyn Future<Output = ()>>>>> */ }\n\nimpl AsyncAction {\n    pub fn new<F, Fut>(handler: F) -> Self;\n}",
    ),
    (
        "Accordion::Mode",
        "// monoxus::Accordion::Mode\npub enum Mode {\n    Single { collapsible: bool }, // default: true\n    Multiple,\n}",
    ),
    (
        "Dialog::Mode",
        "// monoxus::Dialog::Mode\npub enum Mode {\n    Modal, // default\n    NonModal,\n    TrapFocus,\n}",
    ),
    (
        "AlertDialog::Mode",
        "// monoxus::AlertDialog::Mode\npub enum Mode {\n    Modal, // default\n    NonModal,\n    TrapFocus,\n}",
    ),
    (
        "Dialog::OpenFocusPolicy",
        "// monoxus::Dialog::OpenFocusPolicy\npub enum OpenFocusPolicy {\n    FirstFocusable, // default\n    Popup,\n    Target(String),\n    Suppress,\n}",
    ),
    (
        "Dialog::CloseFocusPolicy",
        "// monoxus::Dialog::CloseFocusPolicy\npub enum CloseFocusPolicy {\n    Trigger, // default\n    Target(String),\n    None,\n}",
    ),
    (
        "AlertDialog::OpenFocusPolicy",
        "// monoxus::AlertDialog::OpenFocusPolicy\npub enum OpenFocusPolicy {\n    FirstFocusable, // default\n    Popup,\n    Target(String),\n    Suppress,\n}",
    ),
    (
        "ToggleGroup::Mode",
        "// monoxus::ToggleGroup::Mode\npub enum Mode {\n    Single, // default\n    Multiple,\n}",
    ),
    (
        "ScrollArea::Type",
        "// monoxus::ScrollArea::Type\npub enum Type {\n    Hover,\n    Scroll,\n    Auto, // default\n    Always,\n}",
    ),
    (
        "ScrollArea::OverflowEdgeThreshold",
        "// monoxus::ScrollArea::OverflowEdgeThreshold\npub struct OverflowEdgeThreshold {\n    pub x_start: f64,\n    pub x_end: f64,\n    pub y_start: f64,\n    pub y_end: f64,\n}",
    ),
    (
        "Tabs::ActivationMode",
        "// monoxus::Tabs::ActivationMode\npub enum ActivationMode {\n    Automatic,\n    Manual, // default\n}",
    ),
    (
        "Tabs::ActivationDirection",
        "// monoxus::Tabs::ActivationDirection\npub enum ActivationDirection {\n    None, // default\n    Left,\n    Right,\n    Up,\n    Down,\n}",
    ),
    (
        "Toast::Position",
        "// monoxus::Toast::Position\npub enum Position {\n    TopLeft,\n    TopCenter,\n    TopRight,\n    BottomLeft,\n    BottomCenter,\n    BottomRight, // default\n}",
    ),
    (
        "Toast::Direction",
        "// monoxus::Toast::Direction\npub enum Direction {\n    Auto, // default\n    Ltr,\n    Rtl,\n}",
    ),
    (
        "Toast::SwipeDirection",
        "// monoxus::Toast::SwipeDirection\npub enum SwipeDirection {\n    Top,\n    Right,\n    Bottom,\n    Left,\n}",
    ),
    (
        "Drawer::Direction",
        "// monoxus::Drawer::Direction\npub enum Direction {\n    Bottom, // default\n    Top,\n    Left,\n    Right,\n}",
    ),
    (
        "Drawer::SwipeDirection",
        "// monoxus::Drawer::SwipeDirection\npub enum SwipeDirection {\n    Down, // default\n    Up,\n    Left,\n    Right,\n}",
    ),
    (
        "Separator::Orientation",
        "// monoxus::Separator::Orientation\npub enum Orientation {\n    Horizontal, // default\n    Vertical,\n}",
    ),
    (
        "Field::Orientation",
        "// monoxus::Field::Orientation\npub enum Orientation {\n    Vertical, // default\n    Horizontal,\n    Responsive,\n}",
    ),
    (
        "Field::LegendVariant",
        "// monoxus::Field::LegendVariant\npub enum LegendVariant {\n    Legend, // default\n    Label,\n}",
    ),
    (
        "Field::ErrorLiveMode",
        "// monoxus::Field::ErrorLiveMode\npub enum ErrorLiveMode {\n    Assertive,\n    Polite,\n    Off, // default\n}",
    ),
    (
        "Field::ValidationMode",
        "// monoxus::Field::ValidationMode\npub enum ValidationMode {\n    OnSubmit, // default\n    OnBlur,\n    OnChange,\n}",
    ),
    (
        "Field::ErrorMatch",
        "// monoxus::Field::ErrorMatch\npub enum ErrorMatch {\n    Always,\n    ValueMissing,\n    TypeMismatch,\n    PatternMismatch,\n    TooShort,\n    TooLong,\n    RangeUnderflow,\n    RangeOverflow,\n    StepMismatch,\n    BadInput,\n    CustomError,\n    Valid,\n}",
    ),
    (
        "Field::ValidityFlags",
        "// monoxus::Field::ValidityFlags\npub struct ValidityFlags {\n    pub bad_input: bool,\n    pub custom_error: bool,\n    pub pattern_mismatch: bool,\n    pub range_overflow: bool,\n    pub range_underflow: bool,\n    pub step_mismatch: bool,\n    pub too_long: bool,\n    pub too_short: bool,\n    pub type_mismatch: bool,\n    pub value_missing: bool,\n    pub valid: Option<bool>,\n}",
    ),
    (
        "Field::ValidityData",
        "// monoxus::Field::ValidityData\npub struct ValidityData {\n    pub validity: Field::ValidityFlags,\n    pub value: String,\n    pub initial_value: String,\n    pub error: String,\n    pub errors: Vec<String>,\n}",
    ),
    // Component-aliased foundation types
    ("Checkbox::CheckedState", CHECKED_STATE_DEF),
    ("ScrollArea::Orientation", ORIENTATION_BOTH_DEF),
    ("Slider::Orientation", ORIENTATION_BOTH_DEF),
    ("Accordion::Orientation", ORIENTATION_VERTICAL_DEFAULT_DEF),
    ("Carousel::Orientation", ORIENTATION_TWO_AXIS_DEF),
    ("Menubar::Orientation", ORIENTATION_TWO_AXIS_DEF),
    ("RadioGroup::Orientation", ORIENTATION_TWO_AXIS_DEF),
    ("Resizable::Orientation", ORIENTATION_TWO_AXIS_DEF),
    ("Tabs::Orientation", ORIENTATION_TWO_AXIS_DEF),
    ("ToggleGroup::Orientation", ORIENTATION_TWO_AXIS_DEF),
    ("Toolbar::Orientation", ORIENTATION_TWO_AXIS_DEF),
    ("Accordion::Direction", DIRECTION_DEF),
    ("Resizable::Direction", DIRECTION_DEF),
    ("Tabs::Direction", DIRECTION_DEF),
    ("Toolbar::Direction", DIRECTION_DEF),
    (
        "Combobox::Mode",
        "// monoxus::Combobox::Mode\npub enum Mode {\n    Single, // default\n    Multiple,\n}",
    ),
    (
        "Combobox::ScrollAlignment",
        "// monoxus::Combobox::ScrollAlignment\npub enum ScrollAlignment {\n    Nearest, // default\n    Center,\n}",
    ),
    (
        "Combobox::FilterMode",
        "// monoxus::Combobox::FilterMode\npub enum FilterMode {\n    Contains, // default\n    StartsWith,\n    EndsWith,\n    None,\n}",
    ),
    (
        "Combobox::AutoHighlight",
        "// monoxus::Combobox::AutoHighlight\npub enum AutoHighlight {\n    Off, // default\n    InputChange,\n    Always,\n}",
    ),
    (
        "Combobox::ItemData",
        "// monoxus::Combobox::ItemData\npub struct ItemData {\n    pub value: String,\n    pub label: String,\n    pub disabled: bool,\n}",
    ),
    (
        "Combobox::ItemRenderState",
        "// monoxus::Combobox::ItemRenderState\npub struct ItemRenderState {\n    pub selected: bool,\n    pub highlighted: bool,\n}",
    ),
    (
        "Combobox::HighlightReason",
        "// monoxus::Combobox::HighlightReason\npub enum HighlightReason {\n    Keyboard,\n    Pointer,\n    None, // default\n}",
    ),
    (
        "Combobox::HighlightDetails",
        "// monoxus::Combobox::HighlightDetails\npub struct HighlightDetails {\n    pub reason: Combobox::HighlightReason,\n    pub index: Option<usize>,\n}",
    ),
    ("Combobox::Orientation", ORIENTATION_BOTH_DEF),
    ("Combobox::Side", PLACEMENT_SIDE_DEF),
    ("Combobox::Align", PLACEMENT_ALIGN_DEF),
    ("ContextMenu::Side", PLACEMENT_SIDE_DEF),
    ("ContextMenu::Align", PLACEMENT_ALIGN_DEF),
    ("ContextMenu::CheckedState", CHECKED_STATE_DEF),
    ("DatePicker::Side", PLACEMENT_SIDE_DEF),
    ("DatePicker::Align", PLACEMENT_ALIGN_DEF),
    ("DateRangePicker::Side", PLACEMENT_SIDE_DEF),
    ("DateRangePicker::Align", PLACEMENT_ALIGN_DEF),
    ("Menu::Side", PLACEMENT_SIDE_DEF),
    ("Menu::Align", PLACEMENT_ALIGN_DEF),
    ("Menu::CheckedState", CHECKED_STATE_DEF),
    (
        "Menu::HandleProp",
        "// monoxus::Menu::HandleProp\npub struct HandleProp(pub Option<Menu::AnyHandle>);\n\n// Accepts Menu::Handle<P>, Menu::AnyHandle, or Option<Menu::AnyHandle>",
    ),
    (
        "Menu::Payload",
        "// monoxus::Menu::Payload (alias of OverlayPayload)\npub struct Payload { /* type-erased Rc<dyn Any> payload */ }\n\nimpl Payload {\n    pub fn new_eq<T: PartialEq + 'static>(value: T) -> Self;\n}",
    ),
    ("PreviewCard::Side", PLACEMENT_SIDE_DEF),
    ("PreviewCard::Align", PLACEMENT_ALIGN_DEF),
    ("NavigationMenu::Side", PLACEMENT_SIDE_DEF),
    ("NavigationMenu::Align", PLACEMENT_ALIGN_DEF),
    ("NavigationMenu::Orientation", ORIENTATION_TWO_AXIS_DEF),
    (
        "NavigationMenu::ActivationMode",
        "// monoxus::NavigationMenu::ActivationMode\npub enum ActivationMode {\n    Automatic, // default\n    Manual,\n}",
    ),
    (
        "NavigationMenu::ChangeEventDetails",
        "// monoxus::NavigationMenu::ChangeEventDetails\npub struct ChangeEventDetails {\n    pub fn value(&self) -> &str;\n    pub fn reason(&self) -> NavigationMenu::OpenChangeReason;\n    pub fn cancel(&self);\n    pub fn is_canceled(&self) -> bool;\n    pub fn prevent_unmount_on_close(&self);\n    pub fn is_unmount_prevented(&self) -> bool;\n    pub fn allow_propagation(&self);\n    pub fn is_propagation_allowed(&self) -> bool;\n}",
    ),
    (
        "NavigationMenu::OpenChangeReason",
        "// monoxus::NavigationMenu::OpenChangeReason\npub enum OpenChangeReason {\n    TriggerPress,\n    TriggerHover,\n    OutsidePress,\n    ListNavigation,\n    FocusOut,\n    EscapeKey,\n    LinkPress,\n    ImperativeAction,\n    None, // default\n}",
    ),
    (
        "NavigationMenu::LinkSelectEvent",
        "// monoxus::NavigationMenu::LinkSelectEvent\npub struct LinkSelectEvent {\n    pub fn detail(&self) -> &LinkSelectDetail; // href: Option<String>, meta_key: bool\n    pub fn prevent_default(&self);\n    pub fn is_default_prevented(&self) -> bool;\n}",
    ),
    (
        "NavigationMenu::OutsideBehavior",
        "// monoxus::NavigationMenu::OutsideBehavior\npub enum OutsideBehavior {\n    Close, // default\n    Ignore,\n}",
    ),
    (
        "Popover::ModalMode",
        "// monoxus::Popover::ModalMode\npub enum ModalMode {\n    False, // default\n    True,\n    TrapFocus,\n}",
    ),
    (
        "Popover::ModalProp",
        "// monoxus::Popover::ModalProp\npub struct ModalProp(pub Option<Popover::ModalMode>);\n\n// Accepts bool, Option<bool>, Popover::ModalMode, or Option<Popover::ModalMode>",
    ),
    ("Popover::Side", PLACEMENT_SIDE_DEF),
    ("Popover::Align", PLACEMENT_ALIGN_DEF),
    (
        "Select::Mode",
        "// monoxus::Select::Mode\npub enum Mode {\n    Single, // default\n    Multiple,\n}",
    ),
    (
        "Select::ItemData",
        "// monoxus::Select::ItemData\npub struct ItemData {\n    pub value: String,\n    pub text: String,\n    pub disabled: bool,\n}",
    ),
    ("Select::Orientation", ORIENTATION_BOTH_DEF),
    ("Select::Side", PLACEMENT_SIDE_DEF),
    ("Select::Align", PLACEMENT_ALIGN_DEF),
    ("Toast::Side", PLACEMENT_SIDE_DEF),
    ("Toast::Align", PLACEMENT_ALIGN_DEF),
    ("Tooltip::Side", PLACEMENT_SIDE_DEF),
    ("Tooltip::Align", PLACEMENT_ALIGN_DEF),
    (
        "Tooltip::TrackCursorAxis",
        "// monoxus::Tooltip::TrackCursorAxis\npub enum TrackCursorAxis {\n    None, // default\n    X,\n    Y,\n    Both,\n}",
    ),
    (
        "Avatar::ImageLoadingStatus",
        "// monoxus::Avatar::ImageLoadingStatus\npub enum ImageLoadingStatus {\n    Idle, // default\n    Loading,\n    Loaded,\n    Error,\n}",
    ),
    (
        "Progress::Status",
        "// monoxus::Progress::Status\npub enum Status {\n    Indeterminate,\n    Progressing,\n    Complete,\n}",
    ),
    (
        "Slider::ThumbValue",
        "// monoxus::Slider::ThumbValue\npub enum ThumbValue {\n    Single(f64),\n    Multiple(Vec<f64>),\n}",
    ),
    (
        "Slider::ThumbAlignment",
        "// monoxus::Slider::ThumbAlignment\npub enum ThumbAlignment {\n    Contain,\n    Exact,\n    Center, // default\n    Edge,\n    EdgeClientOnly,\n}",
    ),
    (
        "Slider::ThumbOrderPolicy",
        "// monoxus::Slider::ThumbOrderPolicy\npub enum ThumbOrderPolicy {\n    Swap, // default\n    Preserve,\n}",
    ),
    (
        "Slider::ThumbCollisionBehavior",
        "// monoxus::Slider::ThumbCollisionBehavior\npub enum ThumbCollisionBehavior {\n    Push, // default\n    Swap,\n    None,\n}",
    ),
    (
        "Slider::LabelPosition",
        "// monoxus::Slider::LabelPosition\npub enum LabelPosition {\n    Top, // default\n    Bottom,\n    Left,\n    Right,\n}",
    ),
    (
        "OtpField::ValidationType",
        "// monoxus::OtpField::ValidationType\npub enum ValidationType {\n    Numeric, // default\n    Alpha,\n    Alphanumeric,\n    None,\n}",
    ),
    (
        "OtpField::Pattern",
        "// monoxus::OtpField::Pattern\npub enum Pattern {\n    Any, // default\n    Digits,\n    Alpha,\n    Alphanumeric,\n    Custom(Callback<String, bool>),\n}",
    ),
    (
        "OtpField::TextAlign",
        "// monoxus::OtpField::TextAlign\npub enum TextAlign {\n    Left, // default\n    Center,\n    Right,\n}",
    ),
    (
        "OtpField::Mode",
        "// monoxus::OtpField::Mode\npub enum Mode {\n    Numeric, // default\n    Text,\n    Decimal,\n    Tel,\n}",
    ),
    (
        "OtpField::AutoComplete",
        "// monoxus::OtpField::AutoComplete\npub enum AutoComplete {\n    OneTimeCode, // default\n    Off,\n}",
    ),
    (
        "OtpField::Snapshot",
        "// monoxus::OtpField::Snapshot\npub struct Snapshot {\n    pub value: String,\n    pub cells: Vec<CellData>,\n    pub is_focused: bool,\n    pub is_hovering: bool,\n    pub disabled: bool,\n    pub mask: bool,\n}",
    ),
    (
        "Command::StateSnapshot",
        "// monoxus::Command::StateSnapshot\npub struct StateSnapshot {\n    pub search: String,\n    pub value: String,\n    pub filtered: CommandFilteredState,\n}",
    ),
    (
        "Command::FilterCallback",
        "// monoxus::Command::FilterCallback\npub type FilterCallback = Callback<(String, String, Vec<String>), f64>;",
    ),
    (
        "Carousel::Align",
        "// monoxus::Carousel::Align\npub enum Align {\n    Start, // default\n    Center,\n    End,\n}",
    ),
    (
        "Carousel::SlidesPerMove",
        "// monoxus::Carousel::SlidesPerMove\npub enum SlidesPerMove {\n    Count(usize), // default: Count(1)\n    Auto,\n}",
    ),
    (
        "Carousel::Options",
        "// monoxus::Carousel::Options\npub struct Options {\n    pub orientation: Carousel::Orientation,\n    pub direction: Direction,\n    pub align: Carousel::Align,\n    pub slides_per_move: Carousel::SlidesPerMove,\n    pub loop_slides: bool,\n    pub start_index: usize,\n    pub drag_free: bool,\n    pub drag: bool,\n    pub skip_snaps: bool,\n    pub autoplay: bool,\n    pub interval_ms: u32,\n    pub disabled: bool,\n}",
    ),
    (
        "Carousel::Api",
        "// monoxus::Carousel::Api\npub struct Api { /* reactive carousel handle */ }\n\nimpl Api {\n    pub fn scroll_prev(&self);\n    pub fn scroll_next(&self);\n    pub fn scroll_to(&self, index: usize, jump: bool);\n    pub fn can_scroll_prev(&self) -> bool;\n    pub fn can_scroll_next(&self) -> bool;\n    pub fn selected_scroll_snap(&self) -> usize;\n    pub fn slide_count(&self) -> usize;\n    pub fn snap_count(&self) -> usize;\n    pub fn progress(&self) -> f64;\n}",
    ),
    (
        "Pagination::PageData",
        "// monoxus::Pagination::PageData\npub struct PageData {\n    pub value: usize,\n}\n\nimpl PageData {\n    pub const fn new(value: usize) -> Self;\n}",
    ),
    (
        "Pagination::PageItem",
        "// monoxus::Pagination::PageItem\npub enum PageItem {\n    Page { value: usize, key: String },\n    Ellipsis { key: String },\n}",
    ),
    (
        "Pagination::PageRange",
        "// monoxus::Pagination::PageRange\npub struct PageRange {\n    pub start: usize,\n    pub end: usize,\n}",
    ),
    (
        "Pagination::Snapshot",
        "// monoxus::Pagination::Snapshot\npub struct Snapshot {\n    pub pages: Vec<Pagination::PageItem>,\n    pub range: Pagination::PageRange,\n    pub current_page: usize,\n    pub total_pages: usize,\n    pub has_prev_page: bool,\n    pub has_next_page: bool,\n}",
    ),
    (
        "RatingGroup::ItemState",
        "// monoxus::RatingGroup::ItemState\npub enum ItemState {\n    Active,\n    Partial,\n    Inactive, // default\n}",
    ),
    (
        "RatingGroup::ItemData",
        "// monoxus::RatingGroup::ItemData\npub struct ItemData {\n    pub index: usize,\n    pub value: f64,\n    pub state: RatingGroup::ItemState,\n}",
    ),
    (
        "Resizable::Size",
        "// monoxus::Resizable::Size\npub enum Size {\n    Percent(f64),\n    Pixels(f64),\n    Rem(f64),\n}",
    ),
    (
        "Resizable::StorageHandle",
        "// monoxus::Resizable::StorageHandle\npub struct StorageHandle { /* Rc<dyn Resizable::Storage> */ }\n\nimpl StorageHandle {\n    pub fn new(storage: impl Resizable::Storage + 'static) -> Self;\n    pub fn get_item(&self, key: &str) -> Option<String>;\n    pub fn set_item(&self, key: &str, value: &str);\n}",
    ),
    // Date & Time component-namespaced types
    (
        "Calendar::Mode",
        "// monoxus::Calendar::Mode\npub enum Mode {\n    Single, // default\n    Multiple,\n}",
    ),
    (
        "Calendar::Snapshot",
        "// monoxus::Calendar::Snapshot\npub struct Snapshot {\n    pub locale: CalendarLocale,\n    pub placeholder: CalendarDate,\n    pub months: Vec<CalendarMonth>,\n    pub weekdays: Vec<String>,\n    pub heading: String,\n    pub full_label: String,\n    pub is_invalid: bool,\n    pub is_prev_disabled: bool,\n    pub is_next_disabled: bool,\n    pub tabbable_date: CalendarDate,\n}",
    ),
    (
        "Calendar::CellSnapshot",
        "// monoxus::Calendar::CellSnapshot\npub struct CellSnapshot {\n    pub date: CalendarDate,\n    pub month: CalendarDate,\n    pub day_text: String,\n    pub is_disabled: bool,\n    pub is_unavailable: bool,\n    pub is_selected: bool,\n    pub is_today: bool,\n    pub is_outside_month: bool,\n    pub is_outside_visible_months: bool,\n    pub is_focused: bool,\n}",
    ),
    (
        "RangeCalendar::Snapshot",
        "// monoxus::RangeCalendar::Snapshot\npub struct Snapshot {\n    pub locale: CalendarLocale,\n    pub value: DateRange,\n    pub start_value: Option<CalendarDate>,\n    pub end_value: Option<CalendarDate>,\n    pub highlighted_range: Option<(CalendarDate, CalendarDate)>,\n    pub placeholder: CalendarDate,\n    pub months: Vec<CalendarMonth>,\n    pub weekdays: Vec<String>,\n    pub heading: String,\n    pub full_label: String,\n    pub is_invalid: bool,\n    pub is_prev_disabled: bool,\n    pub is_next_disabled: bool,\n    pub tabbable_date: CalendarDate,\n}",
    ),
    (
        "RangeCalendar::CellSnapshot",
        "// monoxus::RangeCalendar::CellSnapshot\npub struct CellSnapshot {\n    pub date: CalendarDate,\n    pub month: CalendarDate,\n    pub day_text: String,\n    pub is_disabled: bool,\n    pub is_unavailable: bool,\n    pub is_selected: bool,\n    pub is_today: bool,\n    pub is_outside_month: bool,\n    pub is_outside_visible_months: bool,\n    pub is_focused: bool,\n    pub is_selection_start: bool,\n    pub is_selection_end: bool,\n    pub is_range_start: bool,\n    pub is_range_end: bool,\n    pub is_range_middle: bool,\n    pub is_highlighted: bool,\n}",
    ),
    (
        "DateField::SegmentItem",
        "// monoxus::DateField::SegmentItem\npub struct SegmentItem {\n    pub index: usize,\n    pub id: String,\n    pub fn kind(&self) -> SegmentKind;\n    pub fn value(&self) -> &str;\n    pub fn is_placeholder(&self) -> bool;\n}",
    ),
    (
        "DateField::InvalidEvent",
        "// monoxus::DateField::InvalidEvent\npub struct InvalidEvent {\n    pub reason: DateField::InvalidReason,\n    pub messages: Vec<String>,\n}",
    ),
    (
        "TimeField::SegmentItem",
        "// monoxus::TimeField::SegmentItem\npub struct SegmentItem {\n    pub index: usize,\n    pub id: String,\n    pub fn kind(&self) -> SegmentKind;\n    pub fn value(&self) -> &str;\n    pub fn is_placeholder(&self) -> bool;\n}",
    ),
    (
        "TimeField::InvalidEvent",
        "// monoxus::TimeField::InvalidEvent\npub struct InvalidEvent {\n    pub reason: TimeField::InvalidReason,\n    pub messages: Vec<String>,\n}",
    ),
    (
        "DateRangeField::InputKind",
        "// monoxus::DateRangeField::InputKind\npub enum InputKind {\n    Start,\n    End,\n}",
    ),
    (
        "DateRangeField::SegmentItem",
        "// monoxus::DateRangeField::SegmentItem\npub struct SegmentItem {\n    pub index: usize,\n    pub id: String,\n    pub fn kind(&self) -> SegmentKind;\n    pub fn value(&self) -> &str;\n    pub fn is_placeholder(&self) -> bool;\n}",
    ),
    (
        "DateRangeField::InvalidEvent",
        "// monoxus::DateRangeField::InvalidEvent\npub struct InvalidEvent {\n    pub reason: DateRangeField::InvalidReason,\n    pub messages: Vec<String>,\n}",
    ),
    (
        "TimeRangeField::InputKind",
        "// monoxus::TimeRangeField::InputKind\npub enum InputKind {\n    Start,\n    End,\n}",
    ),
    (
        "TimeRangeField::SegmentItem",
        "// monoxus::TimeRangeField::SegmentItem\npub struct SegmentItem {\n    pub index: usize,\n    pub id: String,\n    pub fn kind(&self) -> SegmentKind;\n    pub fn value(&self) -> &str;\n    pub fn is_placeholder(&self) -> bool;\n}",
    ),
    (
        "TimeRangeField::InvalidEvent",
        "// monoxus::TimeRangeField::InvalidEvent\npub struct InvalidEvent {\n    pub reason: TimeRangeField::InvalidReason,\n    pub messages: Vec<String>,\n}",
    ),
    (
        "DatePicker::InvalidEvent",
        "// monoxus::DatePicker::InvalidEvent\npub struct InvalidEvent {\n    pub reason: DatePicker::InvalidReason,\n    pub messages: Vec<String>,\n}",
    ),
    (
        "DatePicker::OpenFocusPolicy",
        "// monoxus::DatePicker::OpenFocusPolicy\npub enum OpenFocusPolicy {\n    FirstFocusable,\n    Target(String),\n    Selector(String),\n    Suppress,\n}",
    ),
    (
        "DatePicker::CloseFocusPolicy",
        "// monoxus::DatePicker::CloseFocusPolicy\npub enum CloseFocusPolicy {\n    Trigger, // default\n    Target(String),\n    None,\n}",
    ),
    (
        "DatePicker::ScrollLockPolicy",
        "// monoxus::DatePicker::ScrollLockPolicy\npub struct ScrollLockPolicy {\n    pub fn enabled() -> Self;\n    pub fn disabled() -> Self;\n    pub fn with_restore_delay(self, restore_delay: Option<u64>) -> Self;\n}",
    ),
    (
        "DatePicker::OutsideInteractionPolicy",
        "// monoxus::DatePicker::OutsideInteractionPolicy\npub struct OutsideInteractionPolicy {\n    pub fn modal_default() -> Self;\n    pub fn non_modal_default() -> Self;\n}",
    ),
    (
        "DateRangePicker::InvalidEvent",
        "// monoxus::DateRangePicker::InvalidEvent\npub struct InvalidEvent {\n    pub reason: DateRangePicker::InvalidReason,\n    pub messages: Vec<String>,\n}",
    ),
    (
        "DateRangePicker::OpenFocusPolicy",
        "// monoxus::DateRangePicker::OpenFocusPolicy\npub enum OpenFocusPolicy {\n    FirstFocusable,\n    Target(String),\n    Selector(String),\n    Suppress,\n}",
    ),
    (
        "DateRangePicker::CloseFocusPolicy",
        "// monoxus::DateRangePicker::CloseFocusPolicy\npub enum CloseFocusPolicy {\n    Trigger, // default\n    Target(String),\n    None,\n}",
    ),
    (
        "DateRangePicker::ScrollLockPolicy",
        "// monoxus::DateRangePicker::ScrollLockPolicy\npub struct ScrollLockPolicy {\n    pub fn enabled() -> Self;\n    pub fn disabled() -> Self;\n    pub fn with_restore_delay(self, restore_delay: Option<u64>) -> Self;\n}",
    ),
    (
        "DateRangePicker::OutsideInteractionPolicy",
        "// monoxus::DateRangePicker::OutsideInteractionPolicy\npub struct OutsideInteractionPolicy {\n    pub fn modal_default() -> Self;\n    pub fn non_modal_default() -> Self;\n}",
    ),
];

fn lookup_exact(name: &str) -> Option<&'static str> {
    TYPE_DEFINITIONS
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, def)| *def)
}

fn strip_wrapper(mut ty: &str) -> &str {
    const WRAPPERS: &[&str] = &["Option", "EventHandler", "Callback", "Vec"];

    loop {
        let trimmed = ty.trim();
        let mut stripped = false;
        for wrapper in WRAPPERS {
            if let Some(rest) = trimmed.strip_prefix(wrapper)
                && let Some(inner) = rest.strip_prefix('<').and_then(|s| s.strip_suffix('>'))
            {
                ty = inner.trim();
                stripped = true;
                break;
            }
        }
        if !stripped {
            return trimmed;
        }
    }
}

fn lookup_path_token(raw_token: &str) -> Option<&'static str> {
    let token = raw_token.trim().trim_matches(':');
    if token.is_empty() {
        return None;
    }
    let normalized = token.strip_prefix("monoxus::").unwrap_or(token);
    if normalized.contains("::") {
        if let Some(def) = lookup_exact(normalized) {
            return Some(def);
        }
        // Bare-ident fallback is permitted ONLY for `foundation::`-qualified paths,
        // never by stripping an unknown `<Component>::` prefix.
        if normalized.starts_with("foundation::") {
            let leaf = normalized.rsplit("::").next().unwrap_or(normalized);
            return lookup_exact(leaf);
        }
        return None;
    }
    lookup_exact(normalized)
}

fn extract_head_path(ty: &str) -> &str {
    let base = ty.split('<').next().unwrap_or(ty);
    let base = base.split(',').next().unwrap_or(base);
    let base = base.split('(').next().unwrap_or(base);
    base.trim()
}

fn lookup_in_type_expr(ty: &str) -> Option<&'static str> {
    let unwrapped = strip_wrapper(ty);
    if let Some(def) = lookup_path_token(extract_head_path(unwrapped)) {
        return Some(def);
    }

    // Pass 1: qualified `Namespace::Ident` (and `foundation::...`) path tokens first.
    for token in ty.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':')) {
        if token.contains("::")
            && let Some(def) = lookup_path_token(token)
        {
            return Some(def);
        }
    }

    // Pass 2: bare unqualified tokens only.
    for token in ty.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':')) {
        if token.is_empty() || token.contains("::") {
            continue;
        }
        if let Some(def) = lookup_exact(token) {
            return Some(def);
        }
    }

    None
}

/// Returns a concise Rust definition for a recurring complex type referenced by
/// `type_simple` or `type_full`, stripping common wrappers (`Option<...>`,
/// `EventHandler<...>`, `Callback<...>`, `Vec<...>`) and matching qualified
/// `Namespace::Ident` tokens first without stripping unknown component prefixes.
pub fn lookup_type_definition(type_simple: &str, type_full: &str) -> Option<&'static str> {
    lookup_in_type_expr(type_simple).or_else(|| lookup_in_type_expr(type_full))
}
