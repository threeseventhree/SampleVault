use std::path::Path;
use dioxus::prelude::*;
use dioxus_icons::lucide::CirclePlay;

use crate::{
    models::{playback_state::PlaybackTimeline, sample::Sample},
    services::audio_player::AudioPlayer,
};

#[component]
pub fn SampleItem(sample: Sample) -> Element {
    let display_name = Path::new(&sample.path)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or(&sample.name)
        .to_string();

    let bpm = sample
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.bpm)
        .map(|bpm| format!("{:.0} BPM", bpm))
        .unwrap_or_else(|| "— BPM".to_string());

    let key = sample
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.key.clone())
        .unwrap_or_else(|| "—".to_string());

    let audio_player = use_context::<Signal<AudioPlayer>>();
    let mut current_sample = use_context::<Signal<Option<Sample>>>();
    let mut is_paused = use_context::<Signal<bool>>();

    let mut waveform = use_context::<Signal<Option<Vec<f32>>>>();
    let mut timeline = use_context::<PlaybackTimeline>();

    rsx! {
        div {
            class: "flex flex-row justify-between items-center p-2 border border-gray-200 rounded-xl m-1",
            div {
                class: "flex flex-col min-w-0",
                h1 {
                    class: "font-bold text-sm truncate",
                    "{display_name}"
                }
                div {
                    class: "flex flex-row gap-2 text-xs text-gray-500",
                    span { "{bpm}" }
                    span { "•" }
                    span { "{key}" }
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
                        let selected_sample = sample.clone();
                        audio_player.read().stop();

                        current_sample.set(Some(selected_sample));
                        is_paused.set(true);

                        waveform.set(None);
                        (timeline.duration).set(0.0);
                        (timeline.position).set(0.0);

                        let waveform_path = path.clone();

                        spawn(async move {
                            let (sender, receiver) = futures_channel::oneshot::channel();

                            std::thread::spawn(move || {
                                let result =
                                    crate::services::waveform::generate_waveform(&waveform_path);

                                let _ = sender.send(result);
                            });

                            if let Ok(Ok(data)) = receiver.await {
                                let still_selected = current_sample()
                                    .as_ref()
                                    .is_some_and(|current| current.path == path);

                                if !still_selected {
                                    return;
                                }

                                waveform.set(Some(data.points));
                                (timeline.duration).set(data.duration);

                                if audio_player.read().play(&path).is_ok() {
                                    is_paused.set(false);
                                }
                            }
                        });
                    },
                    CirclePlay { size: 16 }
                }
            }
        }
    }
}
