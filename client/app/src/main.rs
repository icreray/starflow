mod render;

use thiserror::Error;

use starflow_core::app::{self, App, AppExit, AppInit, AppRunner, With};
use starflow_render::{Renderer, RendererCreateError, SurfaceError};
use starflow_window::{Window, WindowedRunner};

use crate::render::{AssetLoadError, initialize_renderer};


#[derive(app::With)]
struct ClientApp {
    #[allow(unused)]
    window: Window,
    renderer: Renderer
}

impl AppInit<Window> for ClientApp {
    fn try_new(window: Window) -> Result<Self, ClientAppError> {
        window.set_title("Starflow");
        let renderer = initialize_renderer(&window)?;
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
    init_tracing();
    match WindowedRunner::run::<ClientApp>() {
        AppExit::Success => Ok(()),
        AppExit::Error(e) => Err(e.into()),
        AppExit::RunnerError(e) => Err(e.into())
    }
}

fn init_tracing() {
    use tracing_subscriber::EnvFilter;

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();
}


#[derive(Error, Debug)]
enum ClientAppError {
    #[error("Failed to create renderer")]
    CreateRenderer(#[from] RendererCreateError),
    #[error("Failed to aquire surface")]
    SurfaceError(#[from] SurfaceError),
    #[error("Failed to load render assets")]
    RenderAssetError(#[from] AssetLoadError)
}
