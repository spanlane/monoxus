mod core;
mod demos;

use monoxus::Combobox;
use storybooxus::ErasedStory;
use storybooxus::storycore::StoryChoice;

pub use self::core::{
    ComboboxCreateItemsStoryState, ComboboxGroupedStoryState, ComboboxMultipleStoryState,
    ComboboxStoryState, combobox_create_items_story, combobox_grouped_story,
    combobox_multiple_story, combobox_story,
};
pub use self::demos::{
    ComboboxAsyncMultipleStoryState, ComboboxAsyncSingleStoryState, ComboboxVirtualizedList,
    ComboboxVirtualizedStoryState, combobox_async_multiple_story, combobox_async_single_story,
    combobox_virtualized_story,
};

pub(super) const FIELD_WRAPPER_CLASS: &str =
    "relative flex flex-col gap-1 text-sm leading-5 font-medium text-foreground";
pub(super) const INPUT_GROUP_CLASS: &str = "relative flex h-9 w-64 items-center rounded-input border border-border-input bg-background shadow-mini focus-within:ring-2 focus-within:ring-foreground focus-within:ring-offset-2 focus-within:ring-offset-background data-[disabled]:opacity-50";
pub(super) const INPUT_GROUP_WIDE_CLASS: &str = "relative flex h-9 w-64 items-center rounded-input border border-border-input bg-background shadow-mini focus-within:ring-2 focus-within:ring-foreground focus-within:ring-offset-2 focus-within:ring-offset-background data-[disabled]:opacity-50 md:w-80";
pub(super) const INPUT_CLASS: &str = "h-full w-full rounded-input border-0 bg-transparent pr-14 pl-3 text-sm font-normal text-foreground outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed";
pub(super) const ACTION_BUTTONS_CLASS: &str =
    "absolute right-1.5 bottom-0 flex h-full items-center justify-center gap-0.5 text-muted-foreground";
pub(super) const ICON_BUTTON_CLASS: &str = "flex size-6 items-center justify-center rounded-button border-0 bg-transparent p-0 text-muted-foreground transition-colors hover:bg-muted hover:text-foreground disabled:pointer-events-none disabled:opacity-50";
pub(super) const CHIPS_INPUT_GROUP_CLASS: &str = "flex min-h-9 w-64 cursor-text flex-wrap items-center gap-1 rounded-input border border-border-input bg-background px-2 py-1 shadow-mini focus-within:ring-2 focus-within:ring-foreground focus-within:ring-offset-2 focus-within:ring-offset-background min-[32rem]:w-[22rem]";
pub(super) const CHIPS_CLASS: &str = "flex w-full flex-wrap items-center gap-1";
pub(super) const CHIP_CLASS: &str = "group flex min-h-6 cursor-default items-center gap-1 overflow-hidden rounded-card-sm bg-muted py-0 pr-1 pl-2 text-xs leading-none font-medium text-foreground outline-none focus-within:bg-dark focus-within:text-background";
pub(super) const CHIP_REMOVE_CLASS: &str = "flex size-4 items-center justify-center rounded-button border-0 bg-transparent p-0 text-inherit transition-colors hover:bg-background-alt/60";
pub(super) const CHIPS_INPUT_CLASS: &str = "h-6 min-w-12 flex-1 border-0 bg-transparent p-0 text-sm font-normal text-foreground outline-none placeholder:text-muted-foreground";
pub(super) const VIRTUALIZED_INPUT_CLASS: &str = "h-9 w-64 rounded-input border border-border-input bg-background px-3 text-sm font-normal text-foreground shadow-mini outline-none placeholder:text-muted-foreground focus-visible:ring-2 focus-visible:ring-foreground focus-visible:ring-offset-2 focus-visible:ring-offset-background";
pub(super) const POSITIONER_CLASS: &str = "z-50 outline-none";
pub(super) const POPUP_CLASS: &str = "w-[var(--anchor-width)] max-w-[var(--available-width)] origin-[var(--transform-origin)] overflow-hidden rounded-card-sm border border-border-card bg-background text-foreground shadow-popover outline-none transition-[scale,opacity] duration-100 ease-out data-[starting-style]:scale-[0.98] data-[starting-style]:opacity-0 data-[ending-style]:scale-[0.98] data-[ending-style]:opacity-0";
pub(super) const LIST_CLASS: &str = "max-h-[min(22.5rem,var(--available-height))] overflow-y-auto overscroll-contain p-1 scroll-py-1 outline-none data-[empty]:p-0";
pub(super) const ITEM_CLASS: &str = "grid cursor-default grid-cols-[1rem_1fr] items-center gap-2 rounded-button px-2.5 py-1.5 text-sm leading-4 outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
pub(super) const USER_ITEM_CLASS: &str = "grid cursor-default grid-cols-[1rem_1fr] items-start gap-2 rounded-button px-2.5 py-2 text-sm leading-5 outline-none select-none data-[highlighted]:bg-muted data-[highlighted]:text-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50";
pub(super) const EMPTY_CLASS: &str = "px-3 py-3 text-sm leading-4 text-muted-foreground";
pub(super) const STATUS_CLASS: &str =
    "flex items-center gap-2 px-3 py-2 text-sm leading-5 text-muted-foreground";
pub(super) const GROUP_CLASS: &str = "block pb-2 last:pb-0";
pub(super) const GROUP_LABEL_CLASS: &str =
    "py-1.5 pr-2 pl-8 text-xs font-medium text-muted-foreground select-none";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum ComboboxFilterModeChoice {
    #[default]
    Contains,
    StartsWith,
    EndsWith,
    None,
}

impl ComboboxFilterModeChoice {
    pub const fn to_filter_mode(self) -> Combobox::FilterMode {
        match self {
            Self::Contains => Combobox::FilterMode::Contains,
            Self::StartsWith => Combobox::FilterMode::StartsWith,
            Self::EndsWith => Combobox::FilterMode::EndsWith,
            Self::None => Combobox::FilterMode::None,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Combobox::FilterMode::{}", self.rsx_variant())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, StoryChoice)]
pub enum ComboboxAutoHighlightChoice {
    #[default]
    Off,
    InputChange,
    Always,
}

impl ComboboxAutoHighlightChoice {
    pub const fn to_auto_highlight(self) -> Combobox::AutoHighlight {
        match self {
            Self::Off => Combobox::AutoHighlight::Off,
            Self::InputChange => Combobox::AutoHighlight::InputChange,
            Self::Always => Combobox::AutoHighlight::Always,
        }
    }

    pub fn rsx_expr(self) -> String {
        format!("Combobox::AutoHighlight::{}", self.rsx_variant())
    }
}

pub(super) const PROGRAMMING_LANGUAGES: [(&str, &str); 11] = [
    ("js", "JavaScript"),
    ("ts", "TypeScript"),
    ("py", "Python"),
    ("java", "Java"),
    ("cpp", "C++"),
    ("cs", "C#"),
    ("php", "PHP"),
    ("ruby", "Ruby"),
    ("go", "Go"),
    ("rust", "Rust"),
    ("swift", "Swift"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectoryUser {
    pub id: &'static str,
    pub name: &'static str,
    pub username: &'static str,
    pub email: &'static str,
    pub title: &'static str,
}

pub(super) const DIRECTORY_USERS: [DirectoryUser; 12] = [
    DirectoryUser {
        id: "leslie-alexander",
        name: "Leslie Alexander",
        username: "leslie",
        email: "leslie.alexander@example.com",
        title: "Product Manager",
    },
    DirectoryUser {
        id: "kathryn-murphy",
        name: "Kathryn Murphy",
        username: "kathryn",
        email: "kathryn.murphy@example.com",
        title: "Marketing Lead",
    },
    DirectoryUser {
        id: "courtney-henry",
        name: "Courtney Henry",
        username: "courtney",
        email: "courtney.henry@example.com",
        title: "Design Systems",
    },
    DirectoryUser {
        id: "michael-foster",
        name: "Michael Foster",
        username: "michael",
        email: "michael.foster@example.com",
        title: "Engineering Manager",
    },
    DirectoryUser {
        id: "lindsay-walton",
        name: "Lindsay Walton",
        username: "lindsay",
        email: "lindsay.walton@example.com",
        title: "Product Designer",
    },
    DirectoryUser {
        id: "tom-cook",
        name: "Tom Cook",
        username: "tom",
        email: "tom.cook@example.com",
        title: "Frontend Engineer",
    },
    DirectoryUser {
        id: "whitney-francis",
        name: "Whitney Francis",
        username: "whitney",
        email: "whitney.francis@example.com",
        title: "Customer Success",
    },
    DirectoryUser {
        id: "jacob-jones",
        name: "Jacob Jones",
        username: "jacob",
        email: "jacob.jones@example.com",
        title: "Security Engineer",
    },
    DirectoryUser {
        id: "arlene-mccoy",
        name: "Arlene McCoy",
        username: "arlene",
        email: "arlene.mccoy@example.com",
        title: "Data Analyst",
    },
    DirectoryUser {
        id: "marvin-mckinney",
        name: "Marvin McKinney",
        username: "marvin",
        email: "marvin.mckinney@example.com",
        title: "QA Specialist",
    },
    DirectoryUser {
        id: "eleanor-pena",
        name: "Eleanor Pena",
        username: "eleanor",
        email: "eleanor.pena@example.com",
        title: "Operations",
    },
    DirectoryUser {
        id: "jerome-bell",
        name: "Jerome Bell",
        username: "jerome",
        email: "jerome.bell@example.com",
        title: "DevOps Engineer",
    },
];

pub(super) fn find_directory_user(id: &str) -> Option<DirectoryUser> {
    DIRECTORY_USERS.iter().copied().find(|u| u.id == id)
}

pub(super) fn find_language_label(id: &str) -> &str {
    PROGRAMMING_LANGUAGES
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, label)| *label)
        .unwrap_or(id)
}

pub(super) fn format_opt_inspector(v: &str) -> String {
    if v.is_empty() {
        String::from("none")
    } else {
        v.to_string()
    }
}

pub(super) fn format_vec_inspector(values: &[String]) -> String {
    if values.is_empty() {
        String::from("none")
    } else {
        values.join(", ")
    }
}

/// Returns all 7 stable official Base UI `Combobox` Storybooxus stories in Base UI `page.mdx` order.
pub fn stories() -> Vec<ErasedStory> {
    vec![
        combobox_story(),
        combobox_create_items_story(),
        combobox_multiple_story(),
        combobox_grouped_story(),
        combobox_async_single_story(),
        combobox_async_multiple_story(),
        combobox_virtualized_story(),
    ]
}
