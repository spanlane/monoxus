pub mod components;
pub mod runtime;

pub use ui_sdk::date_range_picker::{attrs, relationships, state, types};
pub use ui_sdk::date_range_picker::{attrs::*, relationships::*, state::*, types::*};

pub use self::{components::*, runtime::*};

pub use monoxus_dom_overlays_core::popover::components::{
    arrow::{PopoverArrow as DateRangePickerArrow, PopoverArrowProps as DateRangePickerArrowProps},
    close::{PopoverClose as DateRangePickerClose, PopoverCloseProps as DateRangePickerCloseProps},
    portal::{
        PopoverPortal as DateRangePickerPortal, PopoverPortalProps as DateRangePickerPortalProps,
    },
};
pub use monoxus_dom_overlays_core::popover::types::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
    PointerDownOutsideEvent, PopoverPreventableEvent,
};

pub use crate::date_range_field::{
    DateRangeFieldInput as DateRangePickerInput,
    DateRangeFieldInputProps as DateRangePickerInputProps,
    DateRangeFieldLabel as DateRangePickerLabel,
    DateRangeFieldLabelProps as DateRangePickerLabelProps,
    DateRangeFieldSegment as DateRangePickerSegment,
    DateRangeFieldSegmentProps as DateRangePickerSegmentProps,
};

pub use crate::calendar::{
    CalendarGrid as DateRangePickerGrid, CalendarGridBody as DateRangePickerGridBody,
    CalendarGridHead as DateRangePickerGridHead, CalendarGridProps as DateRangePickerGridProps,
    CalendarGridRow as DateRangePickerGridRow, CalendarHeadCell as DateRangePickerHeadCell,
    CalendarHeader as DateRangePickerHeader, CalendarHeaderProps as DateRangePickerHeaderProps,
    CalendarHeading as DateRangePickerHeading, CalendarHeadingProps as DateRangePickerHeadingProps,
    CalendarMonthSelect as DateRangePickerMonthSelect,
    CalendarMonthSelectProps as DateRangePickerMonthSelectProps,
    CalendarNavButtonProps as DateRangePickerNavButtonProps,
    CalendarNextButton as DateRangePickerNextButton,
    CalendarPrevButton as DateRangePickerPrevButton,
    CalendarSubpartProps as DateRangePickerSubpartProps,
    CalendarYearSelect as DateRangePickerYearSelect,
    CalendarYearSelectProps as DateRangePickerYearSelectProps,
};

pub use crate::range_calendar::{
    RangeCalendarCell as DateRangePickerCell, RangeCalendarCellProps as DateRangePickerCellProps,
    RangeCalendarDay as DateRangePickerDay, RangeCalendarDayProps as DateRangePickerDayProps,
};

pub use self::{
    DateRangePickerArrow as Arrow, DateRangePickerArrowProps as ArrowProps,
    DateRangePickerCalendar as Calendar, DateRangePickerCalendarProps as CalendarProps,
    DateRangePickerCell as Cell, DateRangePickerCellProps as CellProps,
    DateRangePickerClose as Close, DateRangePickerCloseProps as CloseProps,
    DateRangePickerContent as Content, DateRangePickerContentProps as ContentProps,
    DateRangePickerContentStatic as ContentStatic,
    DateRangePickerContentStaticProps as ContentStaticProps, DateRangePickerDay as Day,
    DateRangePickerDayProps as DayProps, DateRangePickerGrid as Grid,
    DateRangePickerGridBody as GridBody, DateRangePickerGridHead as GridHead,
    DateRangePickerGridProps as GridProps, DateRangePickerGridRow as GridRow,
    DateRangePickerHeadCell as HeadCell, DateRangePickerHeader as Header,
    DateRangePickerHeaderProps as HeaderProps, DateRangePickerHeading as Heading,
    DateRangePickerHeadingProps as HeadingProps, DateRangePickerInput as Input,
    DateRangePickerInputProps as InputProps, DateRangePickerLabel as Label,
    DateRangePickerLabelProps as LabelProps, DateRangePickerMonthSelect as MonthSelect,
    DateRangePickerMonthSelectProps as MonthSelectProps,
    DateRangePickerNavButtonProps as PrevButtonProps,
    DateRangePickerNavButtonProps as NextButtonProps, DateRangePickerNextButton as NextButton,
    DateRangePickerPortal as Portal, DateRangePickerPortalProps as PortalProps,
    DateRangePickerPrevButton as PrevButton, DateRangePickerRoot as Root,
    DateRangePickerRootProps as RootProps, DateRangePickerSegment as Segment,
    DateRangePickerSegmentProps as SegmentProps, DateRangePickerSubpartProps as GridHeadProps,
    DateRangePickerSubpartProps as GridBodyProps, DateRangePickerSubpartProps as GridRowProps,
    DateRangePickerSubpartProps as HeadCellProps, DateRangePickerTrigger as Trigger,
    DateRangePickerTriggerProps as TriggerProps, DateRangePickerYearSelect as YearSelect,
    DateRangePickerYearSelectProps as YearSelectProps,
};
