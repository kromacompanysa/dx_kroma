use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct DropdownProps {
    children: Element,
}

#[component]
pub fn Dropdown(props: DropdownProps) -> Element {
    rsx! {
        div { class: "absolute right-0 mt-2 w-48 bg-white border rounded-md shadow-xl z-50 animate-in fade-in zoom-in-95",
            {props.children}
        }
    }
}
