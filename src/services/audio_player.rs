use std::fs::File;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

pub struct AudioPlayer {
    _stream: MixerDeviceSink,
    player: Player,
}

impl AudioPlayer {
    pub fn new() -> anyhow::Result<Self> {
        let stream = DeviceSinkBuilder::open_default_sink()
            .map_err(|e| anyhow::anyhow!("{e}"))?;

        let player = Player::connect_new(&stream.mixer());

        Ok(Self {
            _stream: stream,
            player,
        })
    }

    pub fn play(&self, path: &str) -> anyhow::Result<()> {
        let file = File::open(path)?;
        let source = Decoder::try_from(file)
            .map_err(|e| anyhow::anyhow!("{e}"))?;

        self.player.clear();
        self.player.append(source);
        self.player.play();
        Ok(())
    }

    pub fn pause(&self) {
        self.player.pause();
    }

    pub fn resume(&self) {
        self.player.play();
    }

    pub fn stop(&self) {
        self.player.stop();
    }

    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume);
    }

    pub fn position(&self) -> std::time::Duration {
        self.player.get_pos()
    }

    pub fn seek(&self, position: std::time::Duration) -> anyhow::Result<()> {
        self.player
            .try_seek(position)
            .map_err(|error| anyhow::anyhow!("{error}"))
    }

    pub fn is_paused(&self) -> bool {
        self.player.is_paused()
    }

    pub fn is_empty(&self) -> bool {
        self.player.empty()
    }
}