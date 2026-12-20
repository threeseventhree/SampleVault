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

        self.player.stop();
        self.player.append(source);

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
}