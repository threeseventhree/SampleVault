use dioxus::prelude::*;
use dioxus_icons::lucide::{ ChevronDown, ChevronRight, Folder, FolderOpen };

use crate::models::folder_group::FolderGroup;
use crate::components::sample_item::SampleItem;

#[component]
pub fn FolderItem(folder: FolderGroup, on_remove: EventHandler<String>, on_rescan: EventHandler<String>) -> Element {
    let mut expanded = use_signal(|| false);
    let mut show_menu = use_signal(|| false);
    let mut confirm_remove = use_signal(|| false);

    let remove_path = folder.path.clone();
    let rescan_path = folder.path.clone();
    rsx! {
        div {
            class: "flex flex-col",
            div {
                class: "flex flex-row items-center gap-1",
                button {
                    class: "flex flex-1 min-w-0 flex-row items-center gap-2 p-2 rounded-lg hover:bg-gray-100 text-left",
                    onclick: move |_| expanded.toggle(),
                    if expanded() { ChevronDown { size: 16 } } else { ChevronRight { size: 16 } }
                    if expanded() { FolderOpen { size: 16 } } else { Folder { size: 16 } }
                    span {
                        class: "font-medium text-sm truncate",
                        "{folder.name}"
                    }
                    span {
                        class: "ml-auto text-xs text-gray-400",
                        "{folder.samples.len()}"
                    }
                }
                button {
                    class: "px-2 py-1 rounded-lg hover:bg-gray-100 text-gray-500",
                    onclick: move |_| show_menu.toggle(),
                    "..."
                }
            }
            if show_menu() {
                div {
                    class: "ml-6 flex flex-col p-1 rounded-lg border border-gray-200 shadow-sm",
                    button {
                        class: "text-left text-sm p-2 rounded hover:bg-red-50 text-red-600",
                        onclick: move |_| {
                            show_menu.set(false);
                            confirm_remove.set(true);
                        },
                        "Remove from library"
                    }
                    button {
                        class: "w-full text-left px-3 py-2 hover:bg-gray-100",
                        onclick: move |_| {
                            on_rescan.call(rescan_path.clone());
                            show_menu.set(false);
                        },
                        "Rescan"
                    }
                }
            }
            if confirm_remove() {
                div {
                    class: "ml-6 my-1 p-3 rounded-lg border border-red-200 bg-red-50",
                    p {
                        class: "text-sm font-medium text-gray-800",
                        "Remove this folder?"
                    }
                    p {
                        class: "text-xs text-gray-500 mt-1",
                        "This will remove {folder.samples.len()} sample records from your library. Your original files will not be deleted."
                    }
                    div {
                        class: "flex flex-row justify-end gap-2 mt-3",
                        button {
                            class: "px-3 py-1 text-sm rounded-lg border border-gray-200 bg-white",
                            onclick: move |_| confirm_remove.set(false),
                            "Cancel"
                        }
                        button {
                            class: "px-3 py-1 text-sm rounded-lg bg-red-600 text-white",
                            onclick: move |_| {
                                on_remove.call(remove_path.clone());
                                confirm_remove.set(false);
                            },
                            "Remove"
                        }
                    }
                }
            }
            if expanded() {
                div {
                    class: "ml-5 flex flex-col border-l border-gray-200",
                    for sample in folder.samples.iter() {
                        SampleItem {
                            key: "{sample.id}",
                            sample: sample.clone()
                        }
                    }
                }
            }
        }
    }
}