use dioxus::prelude::*;

mod hero;
pub use hero::Hero;

mod navbar;
pub use navbar::Navbar;

mod echo;
pub use echo::Echo;

pub mod components;
pub use components::*;

pub const TAILWIND_CSS: Asset = asset!("../assets/styling/output_tailwind.css");
