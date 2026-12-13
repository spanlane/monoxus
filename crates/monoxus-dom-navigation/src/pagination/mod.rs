pub mod components;
pub mod runtime;

pub use crate::compat::pagination::{attrs, relationships, state, types};
pub use crate::compat::pagination::{attrs::*, relationships::*, state::*, types::*};

pub use self::components::PaginationRoot as Pagination;
pub use self::{components::*, runtime::*};

pub use self::{
    PaginationNextButton as NextButton, PaginationNextButtonProps as NextButtonProps,
    PaginationPage as Page, PaginationPageProps as PageProps, PaginationPrevButton as PrevButton,
    PaginationPrevButtonProps as PrevButtonProps, PaginationRoot as Root,
    PaginationRootProps as RootProps,
};
