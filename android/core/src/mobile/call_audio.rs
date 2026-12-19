//! Mobile call-audio boundary.
//!
//! The platform audio adapter is not wired yet. Device discovery returns
//! empty lists and call setup fails closed through [`unavailable`], so no call
//! starts without an audio path.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

/// The engine's audio clock, matching the desktop call path.
pub const RATE: u32 = 16_000;

/// Echo-cancellation placeholder. Real processing arrives with the mobile
/// audio adapter.
#[derive(Clone, Default)]
pub struct FarEnd;

impl FarEnd {
    pub fn new() -> Self {
        Self
    }
}

/// Microphone side of a call. The stub returns a closed frame channel.
pub struct AudioInput {
    swap: Option<async_channel::Sender<Option<String>>>,
    pub fell_back: async_channel::Receiver<()>,
    pub opens: Arc<AtomicUsize>,
}

impl AudioInput {
    pub fn spawn(
        _target: Option<String>,
        _far_end: &FarEnd,
    ) -> (Self, async_channel::Receiver<Vec<i16>>) {
        let (frames, rx) = async_channel::bounded(1);
        drop(frames);
        let (swap, _swap_rx) = async_channel::unbounded();
        let (_fell, fell_back) = async_channel::bounded(1);
        (
            Self {
                swap: Some(swap),
                fell_back,
                opens: Arc::new(AtomicUsize::new(0)),
            },
            rx,
        )
    }

    pub fn bind(&self, target: Option<String>) {
        if let Some(swap) = &self.swap {
            let _ = swap.try_send(target);
        }
    }

    pub fn stop(&mut self) {
        self.swap = None;
    }
}

/// Speaker side of a call. The stub drops incoming frames.
pub struct AudioOutput {
    swap: Option<async_channel::Sender<Option<String>>>,
    pub fell_back: async_channel::Receiver<()>,
    pub opens: Arc<AtomicUsize>,
    pub stalls: Arc<AtomicUsize>,
    pub restarts: Arc<AtomicUsize>,
}

impl AudioOutput {
    pub fn spawn(
        _target: Option<String>,
        _far_end: &FarEnd,
    ) -> (Self, async_channel::Sender<Vec<i16>>) {
        let (tx, frames) = async_channel::bounded(1);
        drop(frames);
        let (swap, _swap_rx) = async_channel::unbounded();
        let (_fell, fell_back) = async_channel::bounded(1);
        (
            Self {
                swap: Some(swap),
                fell_back,
                opens: Arc::new(AtomicUsize::new(0)),
                stalls: Arc::new(AtomicUsize::new(0)),
                restarts: Arc::new(AtomicUsize::new(0)),
            },
            tx,
        )
    }

    pub fn relink(&self) {}

    pub fn relink_told(&self) -> bool {
        false
    }

    pub fn bind(&self, target: Option<String>) {
        if let Some(swap) = &self.swap {
            let _ = swap.try_send(target);
        }
    }

    pub fn stop(&mut self) {
        self.swap = None;
    }
}

pub fn microphones() -> Vec<(String, String)> {
    Vec::new()
}

pub fn speakers() -> Vec<(String, String)> {
    Vec::new()
}

pub fn unavailable(_microphone: Option<&str>, _speaker: Option<&str>) -> Option<&'static str> {
    Some("audio device")
}
