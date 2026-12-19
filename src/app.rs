use dioxus::prelude::*;
use crate::{components::folder_tree::folder_list::FolderList, models::{folder_group::group_samples, import_status::ImportStatus, sample::Sample}, services::library::{import_directory_background, load_library, remove_folder_from_library, select_directory}};
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
#[component]
pub fn App() -> Element {
    let mut search_query = use_signal(String::new);
    let mut import_status = use_signal(|| ImportStatus::Idle);
    let mut samples = use_signal(|| Vec::<Sample>::new());
    let filtered_samples: Vec<Sample> = samples().into_iter().filter(|sample| sample.name.to_lowercase().contains(&search_query().to_lowercase())).collect(); 
    let folders = group_samples(filtered_samples);
    rsx! {
        document::Link {rel: "stylesheet", href: TAILWIND_CSS}
        div {
            class: "flex flex-row h-screen overflow-hidden",
            div {
                class: "w-1/6 h-full min-h-0 flex flex-col overflow-y-auto",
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
                                        import_status.set(
                                            ImportStatus::Failed(error.to_string())
                                        );
                                    }
                                }
                            }
                            Err(error) => { import_status.set(ImportStatus::Failed(error.to_string())); }
                        }
                    }
                }
            }
            div {
                class: "flex-1 h-full min-h-0 overflow-y-auto p-4",
                h1 {
                    class: "text-xl font-bold",
                    "Sample Library"
                }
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
        Ok(Err(error)) => { import_status.set(ImportStatus::Failed(error.to_string())); }
        Err(_) => { import_status.set(ImportStatus::Failed("Import thread stopped unexpectedly".into())); }
    }
}
