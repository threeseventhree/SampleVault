use dioxus::prelude::*;
use crate::{components::sample_item::SampleItem, models::sample::Sample};
#[component]
pub fn SampleList(samples: Vec<Sample>) -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-2 p-4 m-2 rounded-xl border border-gray-200",
            h1 {
                class: "text-xl font-bold",
                "Scanned Samples:"
            }
            for sample in samples {
                SampleItem { sample }
            }
        }
    }
}