use std::path::Path;
use audio_waveform::{generate, Measure, WaveformOptions};
pub struct WaveformData {
    pub points: Vec<f32>,
    pub duration: f64,
}
pub fn generate_waveform(path: &str) -> anyhow::Result<WaveformData> {
    let options = WaveformOptions::new(300)
        .measure(Measure::Peak);

    let (points, duration) = generate(Path::new(path), &options)
        .map_err(|error| anyhow::anyhow!(error))?;

    Ok(WaveformData {
        points,
        duration,
    })
}