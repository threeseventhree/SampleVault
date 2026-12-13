use dioxus::prelude::*;

use crate::{database::schema::initialize_schema, models::{import_status::ImportStatus, sample::Sample}, services::{library::{get_library, import_directory, import_directory_background, load_library, select_directory}, scanner::scan_directory}};

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod services;
mod models;
mod database;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut import_status = use_signal(|| ImportStatus::Idle);

    let mut samples = use_signal(|| Vec::<Sample>::new());
    rsx! {
        document::Link {rel: "stylesheet", href: TAILWIND_CSS}
        button {
            class: "m-2 p-4 rounded-xl border border-gray-200 font-bold",
            onclick: move |_| {
                if let Some(directory) = select_directory() {
                    import_status.set(ImportStatus::Scanning);
                    spawn(async move {
                        let (sender, receiver) = futures_channel::oneshot::channel();
                        std::thread::spawn(move || {
                            let result = import_directory_background(directory);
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
                                        import_status.set(
                                            ImportStatus::Failed(error.to_string())
                                        );
                                    }
                                }
                            }
                            Ok(Err(error)) => {
                                import_status.set(ImportStatus::Failed(error.to_string()));
                            }
                            Err(_) => {
                                import_status.set(ImportStatus::Failed("Import thread stopped unexpectedly".into()));
                            }
                        }
                    });
                }
            },
            "Import Folder"
        }
        match import_status() {
            ImportStatus::Idle => rsx! { p { "Ready to import" } },
            ImportStatus::Scanning => rsx! { p { "Scanning directory..." } },
            ImportStatus::Importing => rsx! { p { "Importing samples..." } },
            ImportStatus::Completed(count) => rsx! { p { "Successfully imported {count} samples" } },
            ImportStatus::Failed(error) => rsx! { p { "Import failed: {error}" } },
        }
        SampleList { samples: samples() }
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
    rsx! {
        div {
            class: "flex flex-row justify-between items-center p-2 border border-gray-200",
            div {
                class: "flex flex-col",
                h1 {
                    class: "font-bold text-lg",
                    "{sample.name}"
                }
                p {
                    class: "text-gray-500 text-md",
                    "{sample.file_size}B"
                }
            }
            div {
                class: "p-1 border border-gray-200",
                p {
                    class: "text-gray-500 text-sm font-bold",
                    "{sample.extension}"
                }
            }
        }
    }
}

