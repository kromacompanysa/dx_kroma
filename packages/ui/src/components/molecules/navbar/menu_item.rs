use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct MenuItemProps {
    href: String,
    children: Element,
}

#[component]
pub fn MenuItem(props: MenuItemProps) -> Element {
    rsx! {
        a {
            href: "{props.href}",
            class: "block px-4 py-2 text-sm text-gray-700 hover:bg-indigo-50 hover:text-indigo-600 transition-colors",
            {props.children}
        }
    }
}
