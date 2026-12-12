use dioxus::prelude::*;

use crate::{database::schema::initialize_schema, models::sample::Sample, services::{library::get_library, scanner::scan_directory}};

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

mod services;
mod models;
mod database;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let connection = database::connection::establish_connection().expect("Failed to connect to database");
    initialize_schema(&connection).expect("Failed to initialize database schema");

    let mut samples = use_signal(|| Vec::<Sample>::new());
    samples.set(get_library(&connection)?);
    rsx! {
        document::Link {rel: "stylesheet", href: TAILWIND_CSS}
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
            class: "flex flex-row justify-between items-center p-4 rounded-xl border border-gray-200",
            div {
                class: "flex flex-col gap-1",
                h1 {
                    class: "font-bold text-lg",
                    "{sample.name}"
                }
                p {
                    class: "text-gray-500 text-md",
                    "{sample.file_size} B"
                }
            }
            div {
                class: "p-2 border border-gray-200 rounded-xl",
                p {
                    class: "text-gray-500 text-sm font-bold",
                    "{sample.extension}"
                }
            }
        }
    }
}

