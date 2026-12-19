//! Playback speed helpers shared with archive code on mobile.

/// Playback speeds, in ascending order (including 2.5x).
pub const SPEEDS: [f32; 6] = [1.0, 1.25, 1.5, 1.75, 2.0, 2.5];

/// The supported speed nearest to `speed`; non-finite speeds give 1x.
pub fn supported_speed(speed: f32) -> f32 {
    if !speed.is_finite() {
        return SPEEDS[0];
    }
    SPEEDS
        .into_iter()
        .min_by(|a, b| (a - speed).abs().total_cmp(&(b - speed).abs()))
        .unwrap_or(SPEEDS[0])
}
