use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    pub value: Signal<String>,
    pub oninput: EventHandler<String>,
    #[props(default = "text".to_string())]
    pub r#type: String,
    #[props(default = "this is the placeholder".to_string())]
    pub placeholder: String,
}

#[component]
pub fn Input(props: InputProps) -> Element {
    rsx! {
        input {
            class: "w-full px-4 py-2 border rounded-lg focus:ring-2 focus:ring-indigo-500 outline-none transition-all",
            r#type: "{&props.r#type}",
            value: "{props.value}",
            placeholder: "{&props.placeholder}",
            // This matches your example: extract value and send it up
            oninput: move |evt| props.oninput.call(evt.value()),
        }
    }
}
