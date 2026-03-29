use crate::components::atoms::Button;
use crate::components::molecules::NavLink;
use crate::components::organisms::user_menu::UserMenu;
use dioxus::prelude::*;

#[component]
pub fn Navbar() -> Element {
    rsx! {
        header { class: "sticky top-0 z-40 w-full border-b bg-white/95 backdrop-blur",
            div { class: "container mx-auto flex h-16 items-center justify-between px-4",

                // Left: Branding & Links
                div { class: "flex items-center gap-8",
                    a { href: "/", class: "text-xl font-bold tracking-tight", "KROMA" }
                    nav { class: "hidden md:flex gap-6",
                        NavLink { href: "/academia", "Academia" }
                        NavLink { href: "/servicios", "Servicios" }
                    }
                }

                // Right: Actions & User State
                div { class: "flex items-center gap-4",
                    Button { variant: "ghost", onclick: |_| (), "Login" }
                    // The UserMenu Organism we just moved!
                    UserMenu {}
                }
            }
        }
    }
}
