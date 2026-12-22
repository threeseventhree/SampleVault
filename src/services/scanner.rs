use std::path::Path;
use uuid::Uuid;
use walkdir::WalkDir;
use crate::{models::{audio_metadata::AudioMetadata, sample::Sample}, services::metadata::{analyze_music, extract_metadata}};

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

        let mut metadata = extract_metadata(entry.path()).unwrap_or_else(|error| {
            tracing::warn!("Failed to extract metadata from {}: {}", path, error);  
            AudioMetadata {
                duration: None,
                sample_rate: None,
                channels: None,
                bitrate: None,
                bpm: None,
                bpm_confidence: None,
                key: None,
                key_confidence: None,
            }
        });
        
        match analyze_music(entry.path()) {
            Ok(music) => {
                metadata.bpm = music.bpm;
                metadata.bpm_confidence = music.bpm_confidence;
                metadata.key = music.key;
                metadata.key_confidence = music.key_confidence;
            }
            Err(error) => {
                tracing::warn!("Failed to analyze {}: {}", path, error);
            }
        }
        
        let metadata = Some(metadata);
        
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