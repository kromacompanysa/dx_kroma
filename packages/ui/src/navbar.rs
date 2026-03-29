use dioxus::prelude::*;

const LOGO_PNG: Asset = asset!("/assets/images/kroma_png_red.png");

#[derive(Props, PartialEq, Clone)]
pub struct NavLinkProps {
    #[props(into)]
    href: String,
    children: Element,
    #[props(default)]
    class: String,
}

#[component]
fn NavLink(props: NavLinkProps) -> Element {
    rsx! {
        a {
            href: "{props.href}",
            class: "transition-colors hover:text-accent capitalize {props.class}",
            {props.children}
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct BadgeProps {
    count: u32,
}

#[component]
fn Badge(props: BadgeProps) -> Element {
    rsx! {
        span { class: "absolute -top-2 -right-4 px-1.5 py-0.5 text-[10px] bg-red-600 text-white rounded-full",
            "{props.count}"
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct NavCartProps {
    count: u32,
}

#[component]
fn NavCart(props: NavCartProps) -> Element {
    rsx! {
        a {
            href: "/cart",
            class: "flex relative items-center transition-colors hover:text-accent",
            img { src: "/icons/cart4.svg", class: "w-5 h-5", alt: "Cart" }
            Badge { count: props.count }
        }
    }
}

#[derive(Props, PartialEq, Clone)]
pub struct NavDropdownProps {
    label: String,
    items: Vec<(String, String)>,
}

#[component]
fn NavDropdown(props: NavDropdownProps) -> Element {
    rsx! {
        div { class: "relative group",
            span { class: "cursor-pointer hover:text-accent transition-colors", "{props.label}" }
            div { class: "absolute left-0 mt-2 w-48 bg-entry shadow-lg rounded-md border border-border opacity-0 pointer-events-none group-hover:opacity-100 group-hover:pointer-events-auto transition duration-200",
                ul { class: "py-2",
                    for (name , link) in props.items {
                        li {
                            NavLink {
                                href: link,
                                class: "block px-4 py-2 hover:bg-theme text-secondary",
                                "{name}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Navbar() -> Element {
    let mut is_open = use_signal(|| false);

    // Define items once to reuse in Desktop and Mobile
    let services = vec![
        ("Diseño".to_string(), "/diseño".to_string()),
        ("Desarrollo".to_string(), "/desarrollo".to_string()),
    ];

    rsx! {
        header { class: "fixed top-0 z-50 w-full shadow-sm bg-theme/90 backdrop-blur-md border-b border-border",
            div { class: "flex justify-between items-center py-3 px-6 mx-auto max-w-7xl",

                // Logo Atom/Link
                a { href: "/", class: "flex items-center space-x-2 group",
                    img {
                        src: LOGO_PNG,
                        class: "w-28 h-auto transition-transform group-hover:scale-105",
                    }
                }

                // Desktop Organism Part
                nav { class: "hidden md:flex items-center space-x-8 font-medium text-primary",
                    NavLink { href: "/", "Inicio" }
                    NavDropdown {
                        label: "Servicios".to_string(),
                        items: services.clone(),
                    }
                    NavCart { count: 3 }
                }

                // Mobile Toggle Atom
                button {
                    class: "md:hidden text-primary",
                    onclick: move |_| is_open.set(!is_open()),
                    MenuIcon {}
                }
            }

            // Mobile Menu Organism
            MobileMenu { open: is_open, items: services }
        }
    }
}

#[derive(Props, PartialEq, Clone)]
struct MobileMenuProps {
    open: Signal<bool>,
    items: Vec<(String, String)>,
}

#[component]
fn MobileMenu(props: MobileMenuProps) -> Element {
    if !(props.open)() {
        return rsx! {};
    }

    rsx! {
        div { class: "md:hidden border-t border-border bg-theme animate-in fade-in slide-in-from-top-1",
            ul { class: "flex flex-col p-4 space-y-2 font-medium text-secondary",
                li {
                    NavLink { href: "/", "Inicio" }
                }
                details { class: "group",
                    summary { class: "flex justify-between py-2 px-4 list-none cursor-pointer hover:bg-entry",
                        "Servicios"
                    }
                    ul { class: "py-2 pl-6 space-y-1",
                        for (name , link) in props.items {
                            li {
                                NavLink { href: link, "{name}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// Simple Helper Atom for the SVG
#[component]
fn MenuIcon() -> Element {
    rsx! {
        svg {
            class: "w-7 h-7",
            fill: "none",
            stroke: "currentColor",
            view_box: "0 0 24 24",
            path {
                stroke_linecap: "round",
                stroke_linejoin: "round",
                stroke_width: "2",
                d: "M4 6h16M4 12h16M4 18h16",
            }
        }
    }
}
