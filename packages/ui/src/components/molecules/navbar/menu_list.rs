use dioxus::prelude::*;
use crate::components::atoms::Button;
use super::dropdown::Dropdown;
use super::menu_item::MenuItem;

#[component]
pub fn UserMenu() -> Element {
    let mut is_open = use_signal(|| false);

    rsx! {
        div { class: "relative inline-block",
            Button { 
                variant: "ghost", 
                onclick: move |_| is_open.toggle(),
                "Cuenta"
            }

            if is_open() {
                Dropdown {
                    MenuItem { href: "/perfil", "Mi Perfil" }
                    MenuItem { href: "/ajustes", "Ajustes" }
                }
            }
        }
    }
}
