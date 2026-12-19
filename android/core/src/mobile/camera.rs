//! Mobile camera boundary.
//!
//! Camera capture is unavailable until the Android CameraX/Camera2 adapter is
//! wired through JNI. Calls that ask for video fail closed with a clear error.

use std::time::Instant;

/// One camera read result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    Frame(Instant),
    Idle,
    Ended,
}

/// An open camera. On mobile this stub never opens one yet.
pub struct Source {
    size: (usize, usize),
    fps: u32,
}

impl Source {
    pub fn open(_id: Option<&str>, _budget: (usize, usize), fps: u32) -> Result<Self, String> {
        let _ = fps;
        Err("camera capture is not available on this platform yet".to_owned())
    }

    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    pub fn fps(&self) -> u32 {
        self.fps
    }

    pub fn read(&mut self, _out: &mut [u8], _size: (usize, usize)) -> Read {
        Read::Ended
    }

    pub fn skip(&mut self) -> Read {
        Read::Ended
    }

    pub fn stop(&mut self) {}
}

/// Lists cameras as `(id, name)`. Mobile enumeration is not wired yet.
pub fn cameras() -> Vec<(String, String)> {
    Vec::new()
}

/// Scales `size` into `bounds`, keeping its shape and even sides.
pub fn fit_even(size: (usize, usize), bounds: (usize, usize)) -> (usize, usize) {
    let even = |value: f64| (((value.round() as usize) / 2) * 2).max(2);
    if size.0 == 0 || size.1 == 0 {
        return (even(bounds.0 as f64), even(bounds.1 as f64));
    }
    let (long, short) = (bounds.0.max(bounds.1), bounds.0.min(bounds.1));
    let (fit_w, fit_h) = if size.0 >= size.1 {
        (long, short)
    } else {
        (short, long)
    };
    let scale = (fit_w as f64 / size.0 as f64)
        .min(fit_h as f64 / size.1 as f64)
        .min(1.0);
    (even(size.0 as f64 * scale), even(size.1 as f64 * scale))
}
