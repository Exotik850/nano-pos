//! The components module contains all shared components for our app. Components are the building blocks of dioxus apps.
//! They can be used to defined common UI elements like buttons, forms, and modals. In this template, we define a Hero
//! component and an Echo component for fullstack apps to be used in our app.

mod auth;
pub use auth::{AuthContext, AuthGaurd, AuthProvider};

mod auth_form;
pub use auth_form::AuthForm;

mod product_lines;
pub use product_lines::{ProductLineDraft, ProductLineEditor};


mod page;
pub use page::{EmptyState, NotFoundState, PageError, PageHeader, PageShell};

mod crud;
pub use crud::{EditPage, FormPage, IndexPage, TableActions, submit_form};

mod format;
pub use format::{customer_name, datetime_input, format_date, format_price};


mod table;
pub use table::{Table, TableBody, TableCell, TableHead, TableHeaderCell, TableRow};
pub use table::{TableInput, TableSelect};
pub mod input;
pub mod label;
pub use input::{AuthLink, Button, ButtonLink, ButtonVariant, FormInput};
pub mod textarea;

mod searchbar;
pub use searchbar::SearchBar;
pub mod select;
mod models;
pub use models::*;