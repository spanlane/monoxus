// Compound component namespace modules and atomic root re-exports.
//
// All compound primitives expose curated UI-part-only PascalCase modules
// (e.g., `monoxus::AlertDialog::Root`), while atomic primitives are
// re-exported directly at the crate root (e.g., `monoxus::Button`).

pub use crate::accessible_icon::AccessibleIcon;
pub use crate::aspect_ratio::AspectRatio;
pub use crate::button::Button;
pub use crate::label::Label;
pub use crate::meter::Meter;
pub use crate::separator::Separator;
pub use crate::toggle::Toggle;
pub use crate::visually_hidden::VisuallyHidden;

#[allow(non_snake_case)]
pub mod Accordion {
    pub use crate::accordion::{
        Content, ContentProps, Header, HeaderProps, Item, ItemProps, Root, RootProps, Trigger,
        TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod Agent {
    pub use crate::agent::{Boundary, BoundaryProps, Provider, ProviderProps};
}

#[allow(non_snake_case)]
pub mod AlertDialog {
    pub use crate::alert_dialog::{
        Action, ActionProps, Cancel, CancelProps, Content, ContentProps, Description,
        DescriptionProps, Overlay, OverlayProps, Portal, PortalProps, Root, RootProps, Title,
        TitleProps, Trigger, TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod Avatar {
    pub use crate::avatar::{Fallback, FallbackProps, Image, ImageProps, Root, RootProps};
}

#[allow(non_snake_case)]
pub mod Calendar {
    pub use crate::calendar::{
        Cell, CellProps, Day, DayProps, Grid, GridBody, GridBodyProps, GridHead, GridHeadProps,
        GridProps, GridRow, GridRowProps, HeadCell, HeadCellProps, Header, HeaderProps, Heading,
        HeadingProps, MonthSelect, MonthSelectProps, NextButton, NextButtonProps, PrevButton,
        PrevButtonProps, Root, RootProps, TodayProvider, TodayProviderProps, YearSelect,
        YearSelectProps,
    };
}

#[allow(non_snake_case)]
pub mod Carousel {
    pub use crate::carousel::{
        CarouselPlayToggle as PlayToggle, CarouselPlayToggleProps as PlayToggleProps, Content,
        ContentProps, Indicator, IndicatorGroup, IndicatorGroupProps, IndicatorProps, Item,
        ItemProps, Next, NextProps, Previous, PreviousProps, Root, RootProps, Viewport,
        ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod Checkbox {
    pub use crate::checkbox::{
        Group, GroupLabel, GroupLabelProps, GroupProps, Indicator, IndicatorProps, Root, RootProps,
    };
}

#[allow(non_snake_case)]
pub mod Collapsible {
    pub use crate::collapsible::{Content, ContentProps, Root, RootProps, Trigger, TriggerProps};
}

#[allow(non_snake_case)]
pub mod Combobox {
    pub use crate::combobox::{
        Arrow, ArrowProps, Content, ContentProps, ContentStatic, ContentStaticProps, Empty,
        EmptyProps, Group, GroupHeading, GroupHeadingProps, GroupProps, HiddenInput,
        HiddenInputProps, Input, InputProps, Item, ItemProps, Portal, PortalProps, Root, RootProps,
        ScrollDownButton, ScrollDownButtonProps, ScrollUpButton, ScrollUpButtonProps, Separator,
        SeparatorProps, Trigger, TriggerProps, Viewport, ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod Command {
    pub use crate::command::{
        Dialog, DialogProps, Empty, EmptyProps, Group, GroupHeading, GroupHeadingProps, GroupItems,
        GroupItemsProps, GroupProps, Input, InputProps, Item, ItemProps, LinkItem, LinkItemProps,
        List, ListProps, Loading, LoadingProps, Root, RootProps, Separator, SeparatorProps,
        Viewport, ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod ContextMenu {
    pub use crate::context_menu::{
        Arrow, ArrowProps, CheckboxGroup, CheckboxGroupProps, CheckboxItem, CheckboxItemProps,
        Content, ContentProps, ContentStatic, ContentStaticProps, Group, GroupHeading,
        GroupHeadingProps, GroupProps, Item, ItemIndicator, ItemIndicatorProps, ItemProps, Label,
        LabelProps, Portal, PortalProps, RadioGroup, RadioGroupProps, RadioItem, RadioItemProps,
        Root, RootProps, Separator, SeparatorProps, Sub, SubContent, SubContentProps,
        SubContentStatic, SubContentStaticProps, SubProps, SubTrigger, SubTriggerProps, Trigger,
        TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod DateField {
    pub use crate::date_field::{
        Input, InputProps, Label, LabelProps, Root, RootProps, Segment, SegmentProps,
    };
}

#[allow(non_snake_case)]
pub mod DatePicker {
    pub use crate::date_picker::{
        Arrow, ArrowProps, Calendar, CalendarProps, Cell, CellProps, Close, CloseProps, Content,
        ContentProps, ContentStatic, ContentStaticProps, Day, DayProps, Grid, GridBody,
        GridBodyProps, GridHead, GridHeadProps, GridProps, GridRow, GridRowProps, HeadCell,
        HeadCellProps, Header, HeaderProps, Heading, HeadingProps, Input, InputProps, Label,
        LabelProps, MonthSelect, MonthSelectProps, NextButton, NextButtonProps, Portal,
        PortalProps, PrevButton, PrevButtonProps, Root, RootProps, Segment, SegmentProps, Trigger,
        TriggerProps, YearSelect, YearSelectProps,
    };
}

#[allow(non_snake_case)]
pub mod DateRangeField {
    pub use crate::date_range_field::{
        Input, InputProps, Label, LabelProps, Root, RootProps, Segment, SegmentProps,
    };
}

#[allow(non_snake_case)]
pub mod DateRangePicker {
    pub use crate::date_range_picker::{
        Arrow, ArrowProps, Calendar, CalendarProps, Cell, CellProps, Close, CloseProps, Content,
        ContentProps, ContentStatic, ContentStaticProps, Day, DayProps, Grid, GridBody,
        GridBodyProps, GridHead, GridHeadProps, GridProps, GridRow, GridRowProps, HeadCell,
        HeadCellProps, Header, HeaderProps, Heading, HeadingProps, Input, InputProps, Label,
        LabelProps, MonthSelect, MonthSelectProps, NextButton, NextButtonProps, Portal,
        PortalProps, PrevButton, PrevButtonProps, Root, RootProps, Segment, SegmentProps, Trigger,
        TriggerProps, YearSelect, YearSelectProps,
    };
}

#[allow(non_snake_case)]
pub mod Dialog {
    pub use crate::dialog::{
        Close, CloseProps, Content, ContentProps, Description, DescriptionProps, Overlay,
        OverlayProps, Portal, PortalProps, Root, RootProps, Title, TitleProps, Trigger,
        TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod Drawer {
    pub use crate::drawer::{
        Backdrop, BackdropProps, Close, CloseProps, Content, ContentProps, Description,
        DescriptionProps, Indent, IndentBackground, IndentBackgroundProps, IndentProps, NestedRoot,
        NestedRootProps, Outlet, OutletProps, Overlay, OverlayProps, Popup, PopupProps, Portal,
        PortalProps, Provider, ProviderProps, Root, RootProps, SwipeArea, SwipeAreaProps,
        SwipeHandle, SwipeHandleProps, Title, TitleProps, Trigger, TriggerProps, Viewport,
        ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod DropdownMenu {
    pub use crate::dropdown_menu::{
        Arrow, ArrowProps, CheckboxGroup, CheckboxGroupProps, CheckboxItem, CheckboxItemProps,
        Content, ContentProps, ContentStatic, ContentStaticProps, Group, GroupHeading,
        GroupHeadingProps, GroupProps, Item, ItemIndicator, ItemIndicatorProps, ItemProps, Label,
        LabelProps, Portal, PortalProps, RadioGroup, RadioGroupProps, RadioItem, RadioItemProps,
        Root, RootProps, Separator, SeparatorProps, Sub, SubContent, SubContentProps,
        SubContentStatic, SubContentStaticProps, SubProps, SubTrigger, SubTriggerProps, Trigger,
        TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod Field {
    pub use crate::field::{
        Control, ControlProps, Description, DescriptionProps, Error, ErrorProps, Label, LabelProps,
        Legend, LegendProps, Root, RootProps, Set, SetProps,
    };
}

#[allow(non_snake_case)]
pub mod HoverCard {
    pub use crate::hover_card::{
        Arrow, ArrowProps, Content, ContentProps, ContentStatic, ContentStaticProps, Portal,
        PortalProps, Root, RootProps, Trigger, TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod Menubar {
    pub use crate::menubar::{
        Arrow, ArrowProps, CheckboxGroup, CheckboxGroupProps, CheckboxItem, CheckboxItemProps,
        Content, ContentProps, ContentStatic, ContentStaticProps, Group, GroupHeading,
        GroupHeadingProps, GroupProps, Item, ItemIndicator, ItemIndicatorProps, ItemProps, Label,
        LabelProps, Menu, MenuProps, Portal, PortalProps, RadioGroup, RadioGroupProps, RadioItem,
        RadioItemProps, Root, RootProps, Separator, SeparatorProps, Sub, SubContent,
        SubContentProps, SubContentStatic, SubContentStaticProps, SubProps, SubTrigger,
        SubTriggerProps, Trigger, TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod NavigationMenu {
    pub use crate::navigation_menu::{
        Arrow, ArrowProps, Backdrop, BackdropProps, Content, ContentProps, Icon, IconProps,
        Indicator, IndicatorProps, Item, ItemProps, Link, LinkProps, List, ListProps, Popup,
        PopupProps, Portal, PortalProps, Positioner, PositionerProps, Root, RootProps, Sub,
        SubProps, Trigger, TriggerProps, Viewport, ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod Pagination {
    pub use crate::pagination::{
        NextButton, NextButtonProps, Page, PageProps, PrevButton, PrevButtonProps, Root, RootProps,
    };
}

#[allow(non_snake_case)]
pub mod PinInput {
    pub use crate::pin_input::{Cell, CellProps, Root, RootProps};
}

#[allow(non_snake_case)]
pub mod Popover {
    pub use crate::popover::{
        Anchor, AnchorProps, Arrow, ArrowProps, Close, CloseProps, Content, ContentProps,
        Description, DescriptionProps, Portal, PortalProps, Root, RootProps, Title, TitleProps,
        Trigger, TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod Progress {
    pub use crate::progress::{Indicator, IndicatorProps, Root, RootProps};
}

#[allow(non_snake_case)]
pub mod RadioGroup {
    pub use crate::radio_group::{Indicator, IndicatorProps, Item, ItemProps, Root, RootProps};
}

#[allow(non_snake_case)]
pub mod RangeCalendar {
    pub use crate::range_calendar::{
        Cell, CellProps, Day, DayProps, Grid, GridBody, GridBodyProps, GridHead, GridHeadProps,
        GridProps, GridRow, GridRowProps, HeadCell, HeadCellProps, Header, HeaderProps, Heading,
        HeadingProps, MonthSelect, MonthSelectProps, NextButton, NextButtonProps, PrevButton,
        PrevButtonProps, Root, RootProps, YearSelect, YearSelectProps,
    };
}

#[allow(non_snake_case)]
pub mod RatingGroup {
    pub use crate::rating_group::{Item, ItemProps, Root, RootProps};
}

#[allow(non_snake_case)]
pub mod Resizable {
    pub use crate::resizable::{
        Group, GroupProps, Handle, HandleProps, Panel, PanelGroup, PanelGroupProps, PanelProps,
        Root, RootProps, Separator, SeparatorProps,
    };
}

#[allow(non_snake_case)]
pub mod ScrollArea {
    pub use crate::scroll_area::{
        Content, ContentProps, Corner, CornerProps, Root, RootProps, Scrollbar, ScrollbarProps,
        Thumb, ThumbProps, Viewport, ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod Select {
    pub use crate::select::{
        Arrow, ArrowProps, Content, ContentProps, ContentStatic, ContentStaticProps, Group,
        GroupProps, HiddenInput, HiddenInputProps, Icon, IconProps, Item, ItemIndicator,
        ItemIndicatorProps, ItemProps, ItemText, ItemTextProps, Label, LabelProps, Portal,
        PortalProps, Root, RootProps, ScrollDownButton, ScrollDownButtonProps, ScrollUpButton,
        ScrollUpButtonProps, Separator, SeparatorProps, Trigger, TriggerProps, Value, ValueProps,
        Viewport, ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod Slider {
    pub use crate::slider::{
        Range, RangeProps, Root, RootProps, Thumb, ThumbLabel, ThumbLabelProps, ThumbProps, Tick,
        TickLabel, TickLabelProps, TickProps, Track, TrackProps,
    };
}

#[allow(non_snake_case)]
pub mod Switch {
    pub use crate::switch::{Root, RootProps, Thumb, ThumbProps};
}

#[allow(non_snake_case)]
pub mod Tabs {
    pub use crate::tabs::{
        Content, ContentProps, List, ListProps, Root, RootProps, Trigger, TriggerProps,
    };
}

#[allow(non_snake_case)]
pub mod TimeField {
    pub use crate::time_field::{
        Input, InputProps, Label, LabelProps, Root, RootProps, Segment, SegmentProps,
    };
}

#[allow(non_snake_case)]
pub mod TimeRangeField {
    pub use crate::time_range_field::{
        Input, InputProps, Label, LabelProps, Root, RootProps, Segment, SegmentProps,
    };
}

#[allow(non_snake_case)]
pub mod Toast {
    pub use crate::toast::{
        Action, ActionProps, Arrow, ArrowProps, Close, CloseProps, Content, ContentProps,
        Description, DescriptionProps, Portal, PortalProps, Positioner, PositionerProps, Provider,
        ProviderProps, Root, RootProps, Title, TitleProps, Viewport, ViewportProps,
    };
}

#[allow(non_snake_case)]
pub mod ToggleGroup {
    pub use crate::toggle_group::{Item, ItemProps, Root, RootProps};
}

#[allow(non_snake_case)]
pub mod Toolbar {
    pub use crate::toolbar::{
        Button, ButtonProps, Link, LinkProps, Root, RootProps, Separator, SeparatorProps,
        ToggleGroup, ToggleGroupProps, ToggleItem, ToggleItemProps,
    };
}

#[allow(non_snake_case)]
pub mod Tooltip {
    pub use crate::tooltip::{
        Arrow, ArrowProps, Content, ContentProps, Portal, PortalProps, Provider, ProviderProps,
        Root, RootProps, Trigger, TriggerProps,
    };
}
