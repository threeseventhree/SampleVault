
use dioxus::prelude::*;

use crate::{models::sample::Sample, services::audio_player::AudioPlayer};

#[component]
pub fn PlayerControls() -> Element {
    let audio_player = use_context::<Signal<AudioPlayer>>();
    let mut current_sample = use_context::<Signal<Option<Sample>>>();
    let mut is_paused = use_context::<Signal<bool>>();
    let mut volume = use_signal(|| 1.0_f32);
    rsx! {
        div {
            class: "flex flex-col gap-6 w-full max-w-3xl mx-auto p-8",
            if let Some(sample) = current_sample() {
                div {
                    class: "flex flex-col gap-2",
                    h2 {
                        class: "text-2xl font-bold",
                        "{sample.name}"
                    }
                    p {
                        class: "text-sm text-gray-500",
                        "{sample.extension} • {sample.path}"
                    }
                }
                div {
                    class: "flex items-center justify-center gap-4",
                    button {
                        class: "px-5 py-3 rounded-xl border border-gray-200 hover:bg-gray-100",
                        onclick: move |_| {
                            if is_paused() {
                                audio_player.read().resume();
                                is_paused.set(false);
                            } else {
                                audio_player.read().pause();
                                is_paused.set(true);
                            }
                        },
                        if is_paused() { "Play" } else { "Pause" }
                    }
                    button {
                        class: "px-5 py-3 rounded-xl border border-gray-200 hover:bg-gray-100",
                        onclick: move |_| {
                            audio_player.read().stop();
                            current_sample.set(None);
                            is_paused.set(false);
                        },
                        "Stop"
                    }
                }
                div {
                    class: "flex items-center gap-4",
                    span {
                        class: "text-sm text-gray-500",
                        "Volume"
                    }
                    input {
                        class: "flex-1",
                        r#type: "range",
                        min: "0",
                        max: "1",
                        step: "0.01",
                        value: "{volume}",
                        oninput: move |event| {
                            if let Ok(value) = event.value().parse::<f32>() {
                                volume.set(value);
                                audio_player.read().set_volume(value);
                            }
                        }
                    }
                    span {
                        class: "text-sm text-gray-500 w-10 text-right",
                        "{(volume() * 100.0) as u32}%"
                    }
                }
            } else {
                div {
                    class: "flex flex-col items-center justify-center py-24 text-gray-400",
                    h2 {
                        class: "text-xl font-semibold",
                        "No sample selected"
                    }
                    p {
                        class: "text-sm mt-2",
                        "Choose a sample from your library to start listening."
                    }
                }
            }
        }
    }
}
