use std::path::Path;
use dioxus::prelude::*;

use crate::models::sample::Sample;
#[component]
pub fn SampleItem(sample: Sample) -> Element {
    let display_name = Path::new(&sample.path)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or(&sample.name)
        .to_string();
    rsx! {
        div {
            class: "flex flex-row justify-between items-center p-2 border border-gray-200 rounded-xl m-1",
            div {
                class: "flex flex-col",
                h1 {
                    class: "font-bold text-sm",
                    "{display_name}"
                }
            }
            div {
                class: "p-1 border border-gray-200 rounded-xl",
                p {
                    class: "text-gray-500 text-xs font-bold",
                    "{sample.extension}"
                }
            }
        }
    }
}