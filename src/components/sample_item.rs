use std::path::Path;
use dioxus::prelude::*;
use dioxus_icons::lucide::{CirclePlay};

use crate::{models::sample::Sample, services::audio_player::AudioPlayer};
#[component]
pub fn SampleItem(sample: Sample) -> Element {
    let display_name = Path::new(&sample.path)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or(&sample.name)
        .to_string();
    let audio_player = use_context::<Signal<AudioPlayer>>();
    let mut current_sample = use_context::<Signal<Option<Sample>>>();
    let mut is_paused = use_context::<Signal<bool>>();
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
                class: "flex flex-row gap-1 items-center",
                div {
                    class: "p-1 border border-gray-200 rounded-xl",
                    p {
                        class: "text-gray-500 text-xs font-bold",
                        "{sample.extension}"
                    }
                }
                button {
                    class: "p-2 rounded-lg hover:bg-gray-100",
                    onclick: move |_| {
                        let path = sample.path.clone();        
                        if audio_player.read().play(&path).is_ok() {
                            current_sample.set(Some(sample.clone()));
                            is_paused.set(false);
                        }
                    },
                    CirclePlay {size: 16}
                }
            }
        }
    }
}