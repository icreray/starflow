mod runner;

pub use runner::{PlatformError, WindowedRunner};

use std::sync::Arc;

use derive_more::Deref;


pub type WinitWindow = winit::window::Window;

#[derive(Clone, Deref)]
pub struct Window {
    pub(crate) window: Arc<WinitWindow>
}

impl Window {
    pub(crate) fn new(window: WinitWindow) -> Self {
        Self {
            window: Arc::new(window)
        }
    }
}
