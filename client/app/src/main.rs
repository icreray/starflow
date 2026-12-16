use futures_lite::future;
use thiserror::Error;

use starflow_core::{App, AppExit, AppInit, AppRunner};
use starflow_render::{Renderer, RendererCreateError, SurfaceError};
use starflow_utils::default;
use starflow_window::{Window, WindowedRunner};


struct ClientApp {
    #[allow(unused)]
    window: Window,
    renderer: Renderer
}

impl AppInit<Window> for ClientApp {
    fn try_new(window: Window) -> Result<Self, ClientAppError> {
        window.set_title("Starflow");
        let renderer = future::block_on(Renderer::try_new(default(), window.clone()))?;
        Ok(Self { window, renderer })
    }
}

impl App for ClientApp {
    type Error = ClientAppError;

    fn update(&mut self) -> Result<(), Self::Error> {
        self.renderer.render()?;
        Ok(())
    }
}


fn main() -> anyhow::Result<()> {
    env_logger::init();
    match WindowedRunner::run::<ClientApp>() {
        AppExit::Success => Ok(()),
        AppExit::Error(e) => Err(e.into()),
        AppExit::RunnerError(e) => Err(e.into())
    }
}


#[derive(Error, Debug)]
enum ClientAppError {
    #[error("Failed to create renderer")]
    CreateRenderer(#[from] RendererCreateError),
    #[error("Failed to aquire surface")]
    SurfaceError(#[from] SurfaceError)
}
