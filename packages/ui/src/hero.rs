use dioxus::prelude::*;

const HEADER_SVG: Asset = asset!("/assets/header.svg");

#[component]
pub fn Hero() -> Element {
    rsx! {
        div { class: "hero-container",
            img { src: HEADER_SVG, class: "hero-logo" }

            div { class: "link-grid",
                a {
                    class: "link-card",
                    href: "https://dioxuslabs.com/learn/0.7/",
                    "📚 Learn Dioxus"
                }
                a {
                    class: "link-card",
                    href: "https://dioxuslabs.com/awesome",
                    "🚀 Awesome Dioxus"
                }
                a {
                    class: "link-card",
                    href: "https://github.com/dioxus-community/",
                    "📡 Community Libraries"
                }
                a {
                    class: "link-card",
                    href: "https://github.com/DioxusLabs/sdk",
                    "⚙️ Dioxus Development Kit"
                }
                a {
                    class: "link-card",
                    href: "https://marketplace.visualstudio.com/items?itemName=DioxusLabs.dioxus",
                    "💫 VSCode Extension"
                }
                a { class: "link-card", href: "https://discord.gg/XgGxMSkvUM",
                    "👋 Community Discord"
                }
            }
        }
    }
}
