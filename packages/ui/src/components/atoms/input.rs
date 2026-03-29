use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    pub value: Signal<String>,
    pub oninput: EventHandler<String>,
    #[props(default = "text".to_string())]
    pub r#type: String,
    #[props(default = "Enter text...".to_string())]
    pub placeholder: String,
    #[props(default = "default".to_string())] // Added variant prop
    pub variant: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn Input(props: InputProps) -> Element {
    let base_style =
        "w-full px-4 py-2 border rounded-lg outline-none transition-all duration-200 focus:ring-2";

    let variant_style = match props.variant.as_str() {
        "error" => "border-red-500 focus:ring-red-200 text-red-900 placeholder-red-300",
        "success" => "border-green-500 focus:ring-green-200",
        "default" => "border-gray-300 focus:border-indigo-500 focus:ring-indigo-200",
        _ => "border-gray-300",
    };

    rsx! {
        input {
            class: "{base_style} {variant_style} {props.class}",
            r#type: "{props.r#type}",
            value: "{props.value}",
            placeholder: "{props.placeholder}",
            oninput: move |evt| props.oninput.call(evt.value()),
        }
    }
}
