
use dioxus::prelude::*;
use dioxus_icons::lucide::{Play, Pause, Square};
use crate::{models::{playback_state::PlaybackTimeline, sample::Sample}, services::audio_player::AudioPlayer};

#[component]
pub fn PlayerControls() -> Element {
    let audio_player = use_context::<Signal<AudioPlayer>>();
    let mut current_sample = use_context::<Signal<Option<Sample>>>();
    let mut is_paused = use_context::<Signal<bool>>();
    let mut volume = use_signal(|| 1.0_f32);

    let mut timeline = use_context::<PlaybackTimeline>();
    let waveform = use_context::<Signal<Option<Vec<f32>>>>();
    use_effect(move || {
        spawn(async move {
            loop {
                let player = audio_player.read();
                let current_position = player.position().as_secs_f64();
                let finished = player.is_empty() && !player.is_paused() && !is_paused();
                drop(player);

                if current_sample().is_some() {
                    if finished {
                        current_sample.set(None);
                        is_paused.set(false);
                        timeline.position.set(0.0);
                    } else {
                        timeline.position.set(current_position);
                    }
                }

                futures_timer::Delay::new(
                    std::time::Duration::from_millis(50)
                ).await;
            }
        });
    });
    let progress = if (timeline.duration)() > 0.0 {
        ((timeline.position)() / (timeline.duration)()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut seek_to = move |progress: f64| {
        let duration = (timeline.duration)();

        if duration <= 0.0 {
            return;
        }

        let progress = progress.clamp(0.0, 1.0);
        let new_position = progress * duration;

        timeline.position.set(new_position);

        let _ = audio_player.read().seek(
            std::time::Duration::from_secs_f64(new_position)
        );
    };
    rsx! {
        div {
            class: "flex flex-col gap-6 w-full max-w-3xl mx-auto p-8",
            if let Some(sample) = current_sample() {
                div {
                    class: "flex flex-col gap-2",
                    h2 {
                        class: "text-2xl font-bold",
                        "{
                            std::path::Path::new(&sample.path)
                                .file_stem()
                                .and_then(|name| name.to_str())
                                .unwrap_or(&sample.name)
                        }"
                    }
                    p {
                        class: "text-sm text-gray-500",
                        "{sample.extension} • {sample.path}"
                    }
                }
                if let Some(points) = waveform() {
                    div {
                        class: "flex flex-col gap-2 w-full",
                        div {
                            class: "relative w-full h-24",
                            div {
                                class: "flex items-center gap-px h-full w-full pointer-events-none",
                                for (index, point) in points.iter().enumerate() {
                                    div {
                                        class: "flex-1 flex items-center justify-center h-full",
                                        div {
                                            class: if (index as f64 / points.len() as f64) < progress {
                                                "w-full rounded-full bg-blue-500"
                                            } else {
                                                "w-full rounded-full bg-gray-300"
                                            },
                                            style: "height: {(point * 100.0).max(4.0)}%;"
                                        }
                                    }
                                }
                            }
                            input {
                                class: "absolute inset-0 w-full h-full opacity-0 cursor-pointer",
                                r#type: "range",
                                min: "0",
                                max: "{(timeline.duration)().max(0.01)}",
                                step: "0.01",
                                value: "{(timeline.position)().min((timeline.duration)())}",
                                oninput: move |event| {
                                    if let Ok(value) = event.value().parse::<f64>() {
                                        seek_to(value / (timeline.duration)());
                                    }
                                }
                            }
                        }
                        div {
                            class: "flex flex-row justify-between w-full text-xs text-gray-500",
                            span {
                                "{format_time((timeline.position)().min((timeline.duration)()))}"
                            }
                            span {
                                "{format_time((timeline.duration)())}"
                            }
                        }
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
                div {
                    class: "flex items-center justify-center gap-4",
                    button {
                        class: "p-3 rounded-xl border border-gray-200 hover:bg-gray-100",
                        onclick: move |_| {
                            if is_paused() {
                                audio_player.read().resume();
                                is_paused.set(false);
                            } else {
                                audio_player.read().pause();
                                is_paused.set(true);
                            }
                        },
                    
                        if is_paused() {
                            Play { size: 20 }
                        } else {
                            Pause { size: 20 }
                        }
                    }
                    button {
                        class: "p-3 rounded-xl border border-gray-200 hover:bg-gray-100",
                        onclick: move |_| {
                            audio_player.read().stop();
                            current_sample.set(None);
                            is_paused.set(false);
                            timeline.position.set(0.0);
                        },
                        Square { size: 20 }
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

fn format_time(seconds: f64) -> String {
    let seconds = seconds.max(0.0) as u64;

    let minutes = seconds / 60;
    let remaining_seconds = seconds % 60;

    format!("{:02}:{:02}", minutes, remaining_seconds)
}