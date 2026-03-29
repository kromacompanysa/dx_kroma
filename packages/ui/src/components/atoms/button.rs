use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct ButtonProps {
    pub children: Element,
    pub onclick: EventHandler<MouseEvent>,
    #[props(default = "primary".to_string())]
    pub variant: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn Button(props: ButtonProps) -> Element {
    let base_style = "px-4 py-2 rounded-lg font-semibold transition-all duration-200 active:scale-95 focus:outline-none focus:ring-2";

    let variant_style = match props.variant.as_str() {
        "primary" => "bg-indigo-600 text-white hover:bg-indigo-700 shadow-md",
        "outline" => "border-2 border-indigo-600 text-indigo-600 hover:bg-indigo-50",
        "ghost" => "text-gray-600 hover:bg-gray-100",
        _ => "", // default nothing
    };

    rsx! {
        button {
            class: "{base_style} {variant_style} {props.class}",
            onclick: move |evt| props.onclick.call(evt),
            {props.children}
        }
    }
}
