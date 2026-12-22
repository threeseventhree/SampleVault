use std::path::Path;
use uuid::Uuid;
use walkdir::WalkDir;
use crate::{models::sample::Sample, services::metadata::{analyze_music, extract_metadata}};

pub fn scan_directory(directory: &Path) -> anyhow::Result<Vec<Sample>> {
    let mut samples: Vec<Sample> = Vec::new();
    let supported_extensions = ["mp3", "wav", "flac", "ogg", "aac", "m4a"];

    if !directory.is_dir() { anyhow::bail!("Invalid directory"); }
    
    for entry in WalkDir::new(directory) {
        let entry = entry?;
        if !entry.file_type().is_file() { continue; }

        let extension = match entry.path().extension() {
            Some(ext) => ext.to_string_lossy().to_lowercase(),
            None => continue,
        };
        if !supported_extensions.contains(&extension.as_str()) { continue; }

        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path().to_string_lossy().into_owned();
        let size = entry.metadata()?.len();

        let mut metadata = match extract_metadata(entry.path()) {
            Ok(metadata) => Some(metadata),
            Err(error) => {
                tracing::warn!(
                    "Failed to extract metadata from {}: {}",
                    path,
                    error
                );
                None
            }
        };
        
        if let Some(ref mut metadata) = metadata {
            match analyze_music(entry.path()) {
                Ok(music) => {
                    metadata.bpm = music.bpm;
                    metadata.bpm_confidence = music.bpm_confidence;
                    metadata.key = music.key;
                    metadata.key_confidence = music.key_confidence;
                }
                Err(error) => {
                    tracing::warn!(
                        "Failed to analyze music metadata for {}: {}",
                        path,
                        error
                    );
                }
            }
        }
        
        let sample = Sample {
            id: Uuid::new_v4(),
            name,
            path,
            extension,
            file_size: size,
            metadata: metadata
        };

        samples.push(sample);
    }
    Ok(samples)
}