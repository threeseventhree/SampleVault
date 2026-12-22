
use dioxus::prelude::*;

use crate::{
    components::{
        folder_tree::folder_list::FolderList,
        player_controls::PlayerControls,
        sample_item::SampleItem,
    },
    models::{
        folder_group::group_samples,
        import_status::ImportStatus,
        playback_state::PlaybackTimeline,
        sample::Sample,
    },
    services::{
        audio_player::AudioPlayer,
        library::{
            import_directory_background,
            load_library,
            remove_folder_from_library,
            rescan_directory_background,
            select_directory,
        },
    },
};

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[derive(Clone, Copy, PartialEq)]
enum SortColumn {
    Name,
    Bpm,
    Key,
    Format,
    Duration,
}

#[component]
pub fn App() -> Element {
    let mut search_query = use_signal(String::new);
    let mut import_status = use_signal(|| ImportStatus::Idle);
    let mut samples = use_signal(|| Vec::<Sample>::new());
    let mut selected_folder = use_signal(|| None::<String>);

    use_effect(move || {
        match load_library() {
            Ok(loaded_samples) => samples.set(loaded_samples),
            Err(error) => {
                import_status.set(ImportStatus::Failed(error.to_string()));
            }
        }
    });

    let all_samples = samples();
    let folders = group_samples(all_samples.clone());

    let filtered_samples: Vec<Sample> = all_samples
        .into_iter()
        .filter(|sample| {
            let matches_folder = selected_folder()
                .as_ref()
                .is_none_or(|path| {
                    std::path::Path::new(&sample.path)
                        .parent()
                        .is_some_and(|parent| parent == std::path::Path::new(path))
                });

            let query = search_query().to_lowercase();

            let matches_search = sample.name.to_lowercase().contains(&query)
                || sample.extension.to_lowercase().contains(&query)
                || sample.metadata.as_ref().is_some_and(|metadata| {
                    metadata.key.as_ref()
                        .is_some_and(|key| key.to_lowercase().contains(&query))
                        || metadata.bpm
                            .is_some_and(|bpm| format!("{:.0}", bpm).contains(&query))
                });

            matches_folder && matches_search
        })
        .collect();

    let audio_player = use_signal(|| {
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

    let mut sort_column = use_signal(|| SortColumn::Name);
    let mut sort_ascending = use_signal(|| true);
    let mut sorted_samples = filtered_samples;

    sorted_samples.sort_by(|a, b| {
        use std::cmp::Ordering;

        let ordering = match sort_column() {
            SortColumn::Name => {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            }

            SortColumn::Bpm => {
                compare_optional(
                    a.metadata.as_ref().and_then(|m| m.bpm),
                    b.metadata.as_ref().and_then(|m| m.bpm),
                )
            }

            SortColumn::Key => {
                a.metadata
                    .as_ref()
                    .and_then(|m| m.key.as_ref())
                    .cmp(&b.metadata.as_ref().and_then(|m| m.key.as_ref()))
            }

            SortColumn::Format => {
                a.extension.cmp(&b.extension)
            }

            SortColumn::Duration => {
                compare_optional(
                    a.metadata.as_ref().and_then(|m| m.duration),
                    b.metadata.as_ref().and_then(|m| m.duration),
                )
            }
        };

        if sort_ascending() {
            ordering
        } else {
            ordering.reverse()
        }
    });

    rsx! {
        document::Link {
            rel: "stylesheet",
            href: TAILWIND_CSS
        }
        div {
            class: "flex flex-row h-screen w-screen overflow-hidden bg-white text-gray-900",
            aside {
                class: "w-64 shrink-0 h-full flex flex-col border-r border-gray-200 bg-gray-50",
                div {
                    class: "p-4 border-b border-gray-200",
                    h1 {
                        class: "text-lg font-bold",
                        "SampleVault"
                    }
                    button {
                        class: "mt-4 w-full p-2 rounded-lg border border-gray-200 bg-white hover:bg-gray-100 text-sm font-semibold",
                        onclick: move |_| {
                            spawn(handle_import(import_status, samples));
                        },
                        "Import Folder"
                    }
                }
                div {
                    class: "p-3",
                    h2 {
                        class: "px-2 mb-2 text-xs font-semibold uppercase tracking-wider text-gray-400",
                        "Library"
                    }
                    button {
                        class: if selected_folder().is_none() {
                            "w-full flex items-center justify-between p-2 rounded-lg bg-gray-200 text-sm font-medium"
                        } else {
                            "w-full flex items-center justify-between p-2 rounded-lg hover:bg-gray-100 text-sm"
                        },
                        onclick: move |_| selected_folder.set(None),
                        span { "All Samples" }
                        span {
                            class: "text-xs text-gray-400",
                            "{samples().len()}"
                        }
                    }
                }
                div {
                    class: "flex-1 min-h-0 overflow-y-auto px-3 pb-3",
                    FolderList {
                        folders,
                        selected_path: selected_folder(),
                        on_select: move |path| selected_folder.set(Some(path)),
                        on_remove: move |folder_path: String| {
                            match remove_folder_from_library(&folder_path) {
                                Ok(count) => {
                                    if selected_folder().as_deref() == Some(folder_path.as_str()) {
                                        selected_folder.set(None);
                                    }

                                    match load_library() {
                                        Ok(updated_samples) => samples.set(updated_samples),
                                        Err(error) => {
                                            import_status.set(ImportStatus::Failed(error.to_string()));
                                        }
                                    }
                                    import_status.set(ImportStatus::Completed(count));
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
            main {
                class: "flex-1 min-w-0 h-full flex flex-col overflow-hidden",
                div {
                    class: "shrink-0 p-6 border-b border-gray-200",
                    div {
                        class: "flex items-center justify-between gap-4",
                        div {
                            h2 {
                                class: "text-xl font-bold",
                                "{selected_folder().as_ref().and_then(|path| std::path::Path::new(path).file_name()).and_then(|name| name.to_str()).unwrap_or(\"All Samples\")}"
                            }
                            p {
                                class: "text-sm text-gray-500 mt-1",
                                "{sorted_samples.len()} samples"
                            }
                        }
                        input {
                            class: "w-72 max-w-full p-3 rounded-lg border border-gray-200 text-sm outline-none focus:border-gray-400",
                            placeholder: "Search name, BPM, key...",
                            value: "{search_query}",
                            oninput: move |event| search_query.set(event.value()),
                        }
                    }
                }
                div {
                    class: "flex-1 min-h-0 overflow-y-auto p-4",
                    div {
                        class: "min-w-[650px]",
                        div {
                            class: "grid grid-cols-[minmax(0,1fr)_80px_110px_80px_80px_40px] items-center px-3 py-2 border-b border-gray-200 mb-2",
                            button {
                                class: "text-left text-xs font-semibold uppercase tracking-wider text-gray-400 hover:text-gray-900",
                                onclick: move |_| {
                                    if sort_column() == SortColumn::Name {
                                        sort_ascending.toggle();
                                    } else {
                                        sort_column.set(SortColumn::Name);
                                        sort_ascending.set(true);
                                    }
                                },
                                "Name"
                                if sort_column() == SortColumn::Name {
                                    if sort_ascending() { " ↑" } else { " ↓" }
                                }
                            }
                            button {
                                class: "text-left text-xs font-semibold uppercase tracking-wider text-gray-400 hover:text-gray-900",
                                onclick: move |_| {
                                    if sort_column() == SortColumn::Bpm {
                                        sort_ascending.toggle();
                                    } else {
                                        sort_column.set(SortColumn::Bpm);
                                        sort_ascending.set(true);
                                    }
                                },
                                "BPM"
                                if sort_column() == SortColumn::Bpm {
                                    if sort_ascending() { " ↑" } else { " ↓" }
                                }
                            }
                            button {
                                class: "text-left text-xs font-semibold uppercase tracking-wider text-gray-400 hover:text-gray-900",
                                onclick: move |_| {
                                    if sort_column() == SortColumn::Key {
                                        sort_ascending.toggle();
                                    } else {
                                        sort_column.set(SortColumn::Key);
                                        sort_ascending.set(true);
                                    }
                                },
                                "Key"
                                if sort_column() == SortColumn::Key {
                                    if sort_ascending() { " ↑" } else { " ↓" }
                                }
                            }
                            button {
                                class: "text-left text-xs font-semibold uppercase tracking-wider text-gray-400 hover:text-gray-900",
                                onclick: move |_| {
                                    if sort_column() == SortColumn::Format {
                                        sort_ascending.toggle();
                                    } else {
                                        sort_column.set(SortColumn::Format);
                                        sort_ascending.set(true);
                                    }
                                },
                                "Format"
                                if sort_column() == SortColumn::Format {
                                    if sort_ascending() { " ↑" } else { " ↓" }
                                }
                            }
                            button {
                                class: "text-left text-xs font-semibold uppercase tracking-wider text-gray-400 hover:text-gray-900",
                                onclick: move |_| {
                                    if sort_column() == SortColumn::Duration {
                                        sort_ascending.toggle();
                                    } else {
                                        sort_column.set(SortColumn::Duration);
                                        sort_ascending.set(true);
                                    }
                                },
                                "Duration"
                                if sort_column() == SortColumn::Duration {
                                    if sort_ascending() { " ↑" } else { " ↓" }
                                }
                            }
                            div {}
                        }
                        if sorted_samples.is_empty() {
                            div {
                                class: "flex flex-col items-center justify-center py-24 text-gray-400",
                                h3 {
                                    class: "font-semibold",
                                    "No samples found"
                                }
                                p {
                                    class: "text-sm mt-1",
                                    "Try another search or select a different folder."
                                }
                            }
                        } else {
                            div {
                                class: "flex flex-col gap-1",
                                for sample in sorted_samples {
                                    SampleItem {
                                        key: "{sample.id}",
                                        sample: sample.clone()
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    class: "shrink-0 border-t border-gray-200 bg-white",
                    PlayerControls {}
                }
            }
        }
    }
}

async fn handle_import(
    mut import_status: Signal<ImportStatus>,
    mut samples: Signal<Vec<Sample>>,
) {
    let Some(directory) = select_directory() else {
        return;
    };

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
                Ok(updated_samples) => samples.set(updated_samples),
                Err(error) => {
                    import_status.set(ImportStatus::Failed(error.to_string()));
                }
            }
        }
        Ok(Err(error)) => {
            tracing::error!("Import failed: {:#}", error);
            import_status.set(ImportStatus::Failed(error.to_string()));
        }
        Err(_) => {
            import_status.set(ImportStatus::Failed(
                "Import thread stopped unexpectedly".into()
            ));
        }
    }
}

async fn handle_rescan(
    folder_path: String,
    mut import_status: Signal<ImportStatus>,
    mut samples: Signal<Vec<Sample>>,
) {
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
                Ok(updated_samples) => samples.set(updated_samples),
                Err(error) => {
                    import_status.set(ImportStatus::Failed(error.to_string()));
                }
            }
        }
        Ok(Err(error)) => {
            tracing::error!("Rescan failed: {:#}", error);
            import_status.set(ImportStatus::Failed(error.to_string()));
        }
        Err(_) => {
            import_status.set(ImportStatus::Failed(
                "Rescan thread stopped unexpectedly".into()
            ));
        }
    }
}

fn compare_optional<T: PartialOrd>( a: Option<T>, b: Option<T>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(a), Some(b)) => {a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)}
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}