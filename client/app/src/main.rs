mod camera;
mod render;
mod world;

use thiserror::Error;

use starflow_core::app::{self, App, AppExit, AppInit, AppRunner, With};
use starflow_render::{
    Renderer, RendererCreateError, SurfaceError, bind_group::BindGroupError
};
use starflow_utils::default;
use starflow_window::{Window, WindowedRunner};

use crate::{
    render::{AssetLoadError, RenderState, initialize_renderer},
    world::World
};


#[derive(app::With)]
struct ClientApp {
    #[allow(unused)]
    window: Window,
    renderer: Renderer,
    render_state: RenderState,
    world: World
}

impl AppInit<Window> for ClientApp {
    fn try_new(window: Window) -> Result<Self, ClientAppError> {
        window.set_title("Starflow");
        let (renderer, resources) = initialize_renderer(&window)?;
        Ok(Self {
            window,
            renderer,
            render_state: RenderState::with_resources(resources),
            world: default()
        })
    }
}

impl App for ClientApp {
    type Error = ClientAppError;

    fn update(&mut self) -> Result<(), Self::Error> {
        self.world.extract(&mut self.render_state);
        self.render_state.prepare(self.renderer.prepare());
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
    RenderAssetError(#[from] AssetLoadError),
    #[error("Failed to create bind group")]
    BindGroup(#[from] BindGroupError)
}
