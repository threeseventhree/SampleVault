use std::{collections::BTreeMap, path::Path};

use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronDown, ChevronRight, Folder, FolderOpen};
use crate::{models::{import_status::ImportStatus, sample::Sample}, services::library::{import_directory_background, load_library, select_directory}};

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod services;
mod models;
mod database;

fn main() { dioxus::launch(App); }

#[component]
fn App() -> Element {
    let mut search_query = use_signal(String::new);
    let import_status = use_signal(|| ImportStatus::Idle);
    let samples = use_signal(|| Vec::<Sample>::new());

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
                    folders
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

#[component]
fn SampleList(samples: Vec<Sample>) -> Element {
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

#[component]
fn SampleItem(sample: Sample) -> Element {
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
                    class: "font-bold text-md",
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

#[derive(Clone, PartialEq)]
struct FolderGroup {
    name: String,
    path: String,
    samples: Vec<Sample>,
}

fn group_samples(samples: Vec<Sample>) -> Vec<FolderGroup> {
    let mut groups: BTreeMap<String, Vec<Sample>> = BTreeMap::new();
    for sample in samples {
        let path = Path::new(&sample.path);

        let folder_path = path
            .parent()
            .unwrap()
            .to_string_lossy()
            .to_string();

        groups
            .entry(folder_path)
            .or_default()
            .push(sample);
    }
    groups.into_iter().map(|(path, samples)| {
            let name = Path::new(&path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            FolderGroup { name, path, samples }
        }).collect()
}

#[component]
fn FolderItem(folder: FolderGroup) -> Element {
    let mut expanded = use_signal(|| false);
    rsx! {
        div {
            class: "flex flex-col",
            button {
                class: "flex flex-row items-center gap-2 p-2 rounded-lg hover:bg-gray-100 w-full text-left",
                onclick: move |_| { expanded.toggle(); },
                if expanded() { ChevronDown {size: 16} } else { ChevronRight {size: 16} }
                if expanded() { FolderOpen {size: 16} } else { Folder {size:16} }
                span {
                    class: "font-medium text-sm",
                    "{folder.name}"
                }
                span {
                    class: "ml-auto text-xs text-gray-400",
                    "{folder.samples.len()}"
                }
            }
            if expanded() {
                div {
                    class: "ml-5 flex flex-col border-l border-gray-200",
                    for sample in folder.samples.iter() {
                        SampleItem {
                            sample: sample.clone()
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FolderList(folders: Vec<FolderGroup>) -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-1",
            for folder in folders {
                FolderItem {
                    key: "{folder.path}",
                    folder: folder.clone()
                }
            }
        }
    }
}