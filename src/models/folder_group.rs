use std::{collections::BTreeMap, path::Path};
use crate::models::sample::Sample;
#[derive(Clone, PartialEq)]
pub struct FolderGroup {
    pub name: String,
    pub path: String,
    pub samples: Vec<Sample>,
}

pub fn group_samples(samples: Vec<Sample>) -> Vec<FolderGroup> {
    let mut groups: BTreeMap<String, Vec<Sample>> = BTreeMap::new();
    for sample in samples {
        let path = Path::new(&sample.path);

        let folder_path = path
            .parent()
            .unwrap()
            .to_string_lossy()
            .to_string();

        groups.entry(folder_path).or_default().push(sample);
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