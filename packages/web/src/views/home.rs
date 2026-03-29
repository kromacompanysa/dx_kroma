use api::echo;
use dioxus::prelude::*;
use ui::components::atoms::Button;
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
            variant: "error",
            oninput: move |v| first_name.set(v),
        }
        p { "Current value: {first_name}" }
        Button {
            variant: "outline",
            // Ensure the closure looks like this:
            onclick: move |_evt| {
                spawn(async move {
                    let current = first_name.read().clone();
                    if let Ok(data) = echo(current).await {
                        first_name.set(data);
                    }
                });
            },
            "Submit Name"
        }
        Echo {}
    }
}
