use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct NavLinkProps {
    pub href: String,
    pub children: Element,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn NavLink(props: NavLinkProps) -> Element {
    rsx! {
        a {
            href: "{props.href}",
            class: "text-sm font-medium transition-colors hover:text-indigo-600 text-gray-600 {props.class}",
            {props.children}
        }
    }
}
