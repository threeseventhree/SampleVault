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

    let metadata = sample.metadata.as_ref();

    let bpm = metadata
        .and_then(|metadata| metadata.bpm)
        .map(|bpm| format!("{:.0}", bpm))
        .unwrap_or_else(|| "—".to_string());

    let key = metadata
        .and_then(|metadata| metadata.key.clone())
        .unwrap_or_else(|| "—".to_string());

    let duration = metadata
        .and_then(|metadata| metadata.duration)
        .map(format_time)
        .unwrap_or_else(|| "—".to_string());

    let audio_player = use_context::<Signal<AudioPlayer>>();
    let mut current_sample = use_context::<Signal<Option<Sample>>>();
    let mut is_paused = use_context::<Signal<bool>>();

    let mut waveform = use_context::<Signal<Option<Vec<f32>>>>();
    let mut timeline = use_context::<PlaybackTimeline>();

    let is_selected = current_sample()
        .as_ref()
        .is_some_and(|current| current.id == sample.id);

    rsx! {
        div {
            class: if is_selected {
                "grid grid-cols-[minmax(0,1fr)_80px_110px_80px_80px_40px] items-center px-3 py-3 rounded-lg bg-gray-100 border border-gray-200"
            } else {
                "grid grid-cols-[minmax(0,1fr)_80px_110px_80px_80px_40px] items-center px-3 py-3 rounded-lg border border-transparent hover:bg-gray-50 hover:border-gray-200"
            },
            div {
                class: "min-w-0",
                p {
                    class: "font-semibold text-sm truncate",
                    "{display_name}"
                }
            }
            span {
                class: "text-sm text-gray-600 tabular-nums",
                "{bpm}"
            }
            span {
                class: "text-sm text-gray-600 truncate",
                "{key}"
            }
            span {
                class: "text-xs font-semibold uppercase text-gray-500",
                "{sample.extension}"
            }
            span {
                class: "text-sm text-gray-500 tabular-nums",
                "{duration}"
            }
            button {
                class: "flex items-center justify-center p-2 rounded-lg hover:bg-gray-200",
                title: "Play sample",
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
                CirclePlay { size: 17 }
            }
        }
    }
}

fn format_time(seconds: f64) -> String {
    let seconds = seconds.max(0.0) as u64;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
