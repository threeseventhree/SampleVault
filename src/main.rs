use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link {
            rel: "stylesheet",
            href: TAILWIND_CSS
        }

        Hero {}
    }
}

#[component]
fn Hero() -> Element {
    rsx! {
        div {
            class: "flex justify-center items-center min-h-screen",
            h1 {
                class: "text-xl font-bold",
                "Hello World"
            }
        }
    }
}
