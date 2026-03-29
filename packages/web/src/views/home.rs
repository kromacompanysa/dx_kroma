use dioxus::prelude::*;
use ui::components::atoms::Input;
use ui::{Echo, Hero};

#[component]
pub fn Home() -> Element {
    let mut first_name = use_signal(|| "".to_string());
    rsx! {
        Hero {}
        Input {
            value: first_name,
            placeholder: "First Name...",
            oninput: move |v| first_name.set(v),
        }
        p { "Current value: {first_name}" }
        Echo {}
    }
}
