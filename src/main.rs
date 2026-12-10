use std::path::Path;

use dioxus::prelude::*;

use crate::{database::schema::initialize_schema, models::sample::Sample, services::scanner::scan_directory};

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod services;
mod models;
mod database;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let samples = scan_directory(Path::new("test_samples"))?;

    let connection = database::connection::establish_connection().expect("Failed to connect to database");
    initialize_schema(&connection).expect("Failed to initialize database schema");
    
    for sample in &samples {
        database::sample_repository::insert_sample(&connection, sample).expect("Insertion failed");
    }
    println!("Inserted {} samples", samples.len());

    rsx! {
        document::Link {rel: "stylesheet", href: TAILWIND_CSS}
        SampleList { samples }
    }
}

#[component]
fn Hero() -> Element {
    rsx! {
        div {
            class: "flex justify-center items-center min-h-screen",
            h1 {
                class: "text-xl font-bold",
                "Hello World"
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
    let name = sample.name;
    let extension = sample.extension;
    let size = sample.file_size.to_string();
    rsx! {
        div {
            class: "flex flex-row justify-between items-center p-4 rounded-xl border border-gray-200",
            div {
                class: "flex flex-col gap-1",
                h1 {
                    class: "font-bold text-lg",
                    "{name}"
                }
                p {
                    class: "text-gray-500 text-md",
                    "{size}B"
                }
            }
            div {
                class: "p-2 border border-gray-200 rounded-xl",
                p {
                    class: "text-gray-500 text-sm font-bold",
                    "{extension}"
                }
            }
        }
    }
}

