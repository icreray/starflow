mod converters;
mod event;
mod runner;

pub use winit::window::CursorGrabMode;

pub use self::{
    event::WindowEvents,
    runner::{PlatformError, WindowedRunner}
};

use std::sync::Arc;

use derive_more::Deref;

use starflow_utils::Size2;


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

    pub fn inner_size(&self) -> Size2<u32> { self.window.inner_size().into() }
}
