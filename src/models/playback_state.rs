use dioxus::prelude::*;

#[derive(Clone, Copy)]
pub struct PlaybackTimeline {
    pub position: Signal<f64>,
    pub duration: Signal<f64>,
}