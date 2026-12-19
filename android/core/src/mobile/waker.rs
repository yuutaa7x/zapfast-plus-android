//! Cross-thread wake handle for mobile core threads.
//!
//! On desktop the shell owns repainting through `fastframe_shell::Waker`.
//! Mobile core keeps the same shape and lets the Android bridge install a
//! callback that wakes its renderer.

use std::sync::Arc;

type Callback = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone, Default)]
pub struct Waker {
    callback: Option<Callback>,
}

impl Waker {
    /// Creates a waker that runs `callback` on every wake.
    pub fn new(callback: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            callback: Some(Arc::new(callback)),
        }
    }

    /// Wakes the UI thread, if one is attached.
    pub fn wake(&self) {
        if let Some(callback) = &self.callback {
            callback();
        }
    }
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Waker")
            .field("attached", &self.callback.is_some())
            .finish()
    }
}
