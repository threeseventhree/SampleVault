use dioxus::prelude::*;
use crate::{components::{folder_tree::folder_list::FolderList, player_controls::PlayerControls}, models::{folder_group::group_samples, import_status::ImportStatus, playback_state::PlaybackTimeline, sample::Sample}, services::{audio_player::AudioPlayer, library::{import_directory_background, load_library, remove_folder_from_library, rescan_directory_background, select_directory}}};
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
#[component]
pub fn App() -> Element {
    let mut search_query = use_signal(String::new);
    let mut import_status = use_signal(|| ImportStatus::Idle);
    let mut samples = use_signal(|| Vec::<Sample>::new());
    use_effect(move || {
        match load_library() {
            Ok(loaded_samples) => {
                samples.set(loaded_samples);
            }
            Err(error) => {
                import_status.set(ImportStatus::Failed(error.to_string()));
            }
        }
    });

    let filtered_samples: Vec<Sample> = samples().into_iter().filter(|sample| sample.name.to_lowercase().contains(&search_query().to_lowercase())).collect(); 
    let folders = group_samples(filtered_samples);

    let mut audio_player = use_signal(|| {
        AudioPlayer::new().expect("Failed to initialize audio player")
    });
    use_context_provider(|| audio_player);

    let current_sample = use_signal(|| None::<Sample>);
    let is_paused = use_signal(|| false);
    use_context_provider(|| current_sample);
    use_context_provider(|| is_paused);

    let waveform = use_signal(|| None::<Vec<f32>>);
    use_context_provider(|| waveform);
    let timeline = PlaybackTimeline {
        position: use_signal(|| 0.0_f64),
        duration: use_signal(|| 0.0_f64),
    };
    
    use_context_provider(|| timeline);
    rsx! {
        document::Link {rel: "stylesheet", href: TAILWIND_CSS}
        div {
            class: "flex flex-row h-screen overflow-hidden",
            div {
                class: "w-1/6 h-full min-h-0 flex flex-col overflow-hidden",
                div {
                    class: "shrink-0 flex flex-col",
                    button {
                        class: "m-2 p-2 rounded-xl border border-gray-200 font-bold",
                        onclick: move |_| {
                            spawn(handle_import(import_status, samples));
                        },
                        "Import Folder"
                    }
                    input {
                        class: "m-2 mt-0 p-3 rounded-xl border border-gray-200",
                        placeholder: "Search samples...",
                        value: "{search_query}",
                        oninput: move |event| {
                            search_query.set(event.value());
                        }
                    }
                }
                div {
                    class: "flex-1 min-h-0 overflow-y-auto px-2 pb-2",
                    FolderList {
                        folders,
                        on_remove: move |folder_path: String| {
                            match remove_folder_from_library(&folder_path) {
                                Ok(count) => {
                                    match load_library() {
                                        Ok(updated_samples) => {
                                            samples.set(updated_samples);
                                            import_status.set(ImportStatus::Completed(count));
                                        }
                                        Err(error) => {
                                            import_status.set(ImportStatus::Failed(error.to_string()));
                                        }
                                    }
                                }
                                Err(error) => {
                                    import_status.set(ImportStatus::Failed(error.to_string()));
                                }
                            }
                        },
                        on_rescan: move |folder_path: String| {
                            spawn(handle_rescan(folder_path, import_status, samples));
                        }
                    }
                }
            }
            div {
                class: "flex-1 h-full min-h-0 overflow-y-auto p-4",
                PlayerControls {}
            }
        }
    }
}

async fn handle_import(mut import_status: Signal<ImportStatus>, mut samples: Signal<Vec<Sample>>) {
    let Some(directory) = select_directory() else { return; };
    import_status.set(ImportStatus::Scanning);
    let (sender, receiver) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let result = import_directory_background(directory);
        let _ = sender.send(result);
    });
    match receiver.await {
        Ok(Ok(count)) => {
            import_status.set(ImportStatus::Completed(count));
            match load_library() {
                Ok(updated_samples) => { samples.set(updated_samples); }
                Err(error) => { import_status.set(ImportStatus::Failed(error.to_string())); }
            }
        }
        Ok(Err(error)) => {
            tracing::error!("Import failed: {:#}", error);
            import_status.set(ImportStatus::Failed(error.to_string()));
        }
        Err(_) => { import_status.set(ImportStatus::Failed("Import thread stopped unexpectedly".into())); }
    }
}

async fn handle_rescan(folder_path: String, mut import_status: Signal<ImportStatus>, mut samples: Signal<Vec<Sample>>) {
    import_status.set(ImportStatus::Scanning);
    let directory = std::path::PathBuf::from(folder_path);
    let (sender, receiver) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let result = rescan_directory_background(directory);
        let _ = sender.send(result);
    });

    match receiver.await {
        Ok(Ok(count)) => {
            import_status.set(ImportStatus::Completed(count));

            match load_library() {
                Ok(updated_samples) => {
                    samples.set(updated_samples);
                }
                Err(error) => {
                    import_status.set(ImportStatus::Failed(error.to_string()));
                }
            }
        }
        Ok(Err(error)) => {
            import_status.set(ImportStatus::Failed(error.to_string()));
        }
        Err(_) => {
            import_status.set(
                ImportStatus::Failed("Rescan thread stopped unexpectedly".into())
            );
        }
    }
}