#[derive(Clone, Debug, PartialEq)]
pub struct AudioMetadata {
    pub duration: Option<f64>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
    pub bitrate: Option<u32>,

    pub bpm: Option<f64>,
    pub bpm_confidence: Option<f64>,
    pub key: Option<String>,
    pub key_confidence: Option<f64>,
}