use std::{fs::File, path::Path};

use symphonia::core::{formats::{FormatOptions, TrackType, probe::Hint}, io::MediaSourceStream, meta::MetadataOptions};

use crate::models::audio_metadata::AudioMetadata;

pub fn extract_metadata(path: &Path) -> anyhow::Result<AudioMetadata> {
    let file = File::open(path)?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();

    if let Some(extension) = path.extension() {
        if let Some(extension) = extension.to_str() {
            hint.with_extension(extension);
        }
    }
    
    let mut format = symphonia::default::get_probe()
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
    })
}