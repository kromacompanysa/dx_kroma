use dioxus::prelude::*;

#[component]
pub fn Navbar() -> Element {
    let mut is_open = use_signal(|| false);

    rsx! {
        header {
            // Using your theme variables and Tailwind v4 classes
            class: "fixed top-0 z-50 w-full shadow-sm transition-all duration-300 bg-theme/90 backdrop-blur-md border-b border-border",

            div { class: "flex justify-between items-center py-3 px-6 mx-auto max-w-7xl md:py-4",
                // Logo
                a { href: "/", class: "flex items-center space-x-2 group",
                    img {
                        src: "/images/kroma_png_black.png",
                        alt: "Kroma Logo",
                        class: "w-28 h-auto transition-transform duration-300 sm:w-36 md:w-40 group-hover:scale-105",
                    }
                }

                // Desktop Navigation
                nav { class: "hidden md:flex items-center space-x-8 font-medium text-primary",
                    NavLink { href: "/", "Inicio" }
                    NavDropdown {
                        label: "Servicios".to_string(),
                        items: vec![
                            ("Diseño".to_string(), "/diseño".to_string()),
                            ("Desarrollo".to_string(), "/desarrollo".to_string()),
                        ],
                    }
                    NavCart { count: 3 }
                }

                // Mobile Menu Button
                button {
                    class: "flex items-center text-primary md:hidden focus:outline-none",
                    onclick: move |_| is_open.set(!is_open()),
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

            // Mobile Navigation Menu
            MobileMenu { open: is_open }
        }
    }
}

#[component]
fn NavLink(#[props(into)] href: String, children: Element) -> Element {
    rsx! {
        a {
            href: "{href}",
            class: "transition-colors hover:text-accent capitalize",
            {children}
        }
    }
}

#[component]
fn NavDropdown(#[props(into)] label: String, items: Vec<(String, String)>) -> Element {
    rsx! {
        div { class: "relative group",
            // ... same SVG code as before ...
            div { class: "absolute left-0 mt-2 w-48 bg-entry shadow-lg rounded-md border border-border opacity-0 pointer-events-none group-hover:opacity-100 group-hover:pointer-events-auto transition duration-200",
                ul { class: "py-2",
                    for (name , link) in items {
                        li {
                            a {
                                href: "{link}",
                                class: "block px-4 py-2 hover:bg-theme hover:text-accent transition capitalize text-secondary",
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
fn NavCart(count: u32) -> Element {
    rsx! {
        a {
            href: "/cart",
            class: "flex relative items-center transition-colors hover:text-accent",
            img { src: "/icons/cart4.svg", class: "w-5 h-5", alt: "Cart" }
            span { class: "absolute -top-2 -right-4 px-1.5 py-0.5 text-[10px] bg-red-600 text-white rounded-full",
                "{count}"
            }
        }
    }
}

#[component]
fn MobileMenu(open: Signal<bool>) -> Element {
    let display_class = if open() { "block" } else { "hidden" };

    rsx! {
        div { class: "md:hidden border-t border-border bg-theme {display_class}",
            ul { class: "flex flex-col p-4 space-y-2 font-medium text-secondary capitalize",
                li {
                    a {
                        href: "/",
                        class: "block py-2 px-4 rounded-md hover:bg-entry hover:text-accent",
                        "Inicio"
                    }
                }
                // Using a native HTML details tag for the dropdown like your Vue code
                details { class: "group",
                    summary { class: "flex justify-between items-center py-2 px-4 rounded-md list-none cursor-pointer hover:bg-entry",
                        "Servicios"
                        svg {
                            class: "w-4 h-4 group-open:rotate-180",
                            fill: "currentColor",
                            view_box: "0 0 20 20",
                            path { d: "M5.23 7.21a.75.75 0 011.06.02L10 11.2l3.71-3.97a.75.75 0 111.08 1.04l-4.25 4.55a.75.75 0 01-1.08 0L5.21 8.27a.75.75 0 01.02-1.06z" }
                        }
                    }
                    ul { class: "py-2 pl-6 space-y-1",
                        li {
                            a { href: "/diseño", "Diseño" }
                        }
                        li {
                            a { href: "/desarrollo", "Desarrollo" }
                        }
                    }
                }
            }
        }
    }
}
