use std::{fs::File, path::Path};

use symphonia::core::{formats::{FormatOptions, TrackType, probe::Hint}, io::MediaSourceStream, meta::MetadataOptions};

use crate::models::audio_metadata::AudioMetadata;

use bpm_key::{analyze_file, Analysis, Config};

pub fn extract_metadata(path: &Path) -> anyhow::Result<AudioMetadata> {
    let file = File::open(path)?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();

    if let Some(extension) = path.extension() {
        if let Some(extension) = extension.to_str() {
            hint.with_extension(extension);
        }
    }
    
    let format = symphonia::default::get_probe()
    .probe(
        &hint, 
        stream, 
        FormatOptions::default(), 
        MetadataOptions::default()
    )?;

    let track = format.default_track(TrackType::Audio).ok_or_else(|| anyhow::anyhow!("No audio track found"))?;
    let params = track.codec_params.as_ref().and_then(|params| params.audio()).ok_or_else(|| anyhow::anyhow!("Missing codec parameters"))?;
    let sample_rate = params.sample_rate;
    let channels = params.channels.as_ref().map(|channels| channels.count() as u16);

    let duration = match (track.num_frames, sample_rate) {
        (Some(frames), Some(rate)) if rate > 0 => {
            Some(frames as f64 / rate as f64)
        }
        _ => {
            match (track.duration, track.time_base) {
                (Some(duration), Some(time_base)) => {
                    time_base
                        .calc_duration(duration)
                        .map(|time| time.as_secs_f64())
                }
                _ => None,
            }
        }
    };

    Ok(AudioMetadata {
        duration,
        sample_rate,
        channels,
        bitrate: None,
        bpm: None,
        bpm_confidence: None,
        key: None,
        key_confidence: None,
    })
}

pub struct MusicAnalysis {
    pub bpm: Option<f64>,
    pub bpm_confidence: Option<f64>,
    pub key: Option<String>,
    pub key_confidence: Option<f64>,
}

pub fn analyze_music(path: &Path) -> anyhow::Result<AudioMetadata> {
    let config = Config::builder()
        .only([Analysis::Tempo, Analysis::Key])
        .build()
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    let features = analyze_file(path, &config)?;

    Ok(AudioMetadata { 
        duration: None, 
        sample_rate: None, 
        channels: None, 
        bitrate: None, 
        bpm: features.tempo.as_ref().map(|tempo| tempo.bpm as f64),
        bpm_confidence: features.tempo.as_ref().map(|tempo| tempo.confidence as f64),
        key: features.key.as_ref().map(|key| key.key.to_string()),
        key_confidence: features.key.as_ref().map(|key| key.margin as f64),
    })
}