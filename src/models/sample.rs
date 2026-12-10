use uuid::Uuid;
use crate::models::audio_metadata::AudioMetadata;

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub id: Uuid,
    pub name: String,
    pub path: String,
    pub extension: String,
    pub file_size: u64,
    pub metadata: Option<AudioMetadata>
}