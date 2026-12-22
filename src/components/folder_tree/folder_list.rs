
use dioxus::prelude::*;

use crate::models::folder_group::FolderGroup;
use crate::components::folder_tree::folder_item::FolderItem;

#[component]
pub fn FolderList(folders: Vec<FolderGroup>, selected_path: Option<String>, on_select: EventHandler<String>, on_remove: EventHandler<String>, on_rescan: EventHandler<String>) -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-1",
            for folder in folders {
                FolderItem {
                    key: "{folder.path}",
                    folder: folder.clone(),
                    selected: selected_path.as_deref() == Some(folder.path.as_str()),
                    on_select: move |path| on_select.call(path),
                    on_remove: move |path| on_remove.call(path),
                    on_rescan: move |path| on_rescan.call(path),
                }
            }
        }
    }
}
