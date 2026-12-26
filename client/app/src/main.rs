mod camera;
mod render;
mod voxel;
mod world;

use thiserror::Error;

use starflow_core::app::{self, App, AppExit, AppInit, AppRunner};
use starflow_input::{InputState, impl_with_input, keyboard::Key, mouse::MouseButton};
use starflow_math::{
    direction::Dir3,
    quaternion::Quat,
    vector::{Vec2, vec2}
};
use starflow_render::{
    Renderer, RendererCreateError, SurfaceError, bind_group::BindGroupError
};
use starflow_utils::{Size2, default};
use starflow_window::{CursorGrabMode, Window, WindowEvents, WindowedRunner};

use crate::{
    render::{AssetLoadError, RenderState, initialize_renderer},
    voxel::gen_demo_world,
    world::World
};


#[derive(app::With)]
struct ClientApp {
    window: Window,
    window_events: WindowEvents,
    input: InputState,
    renderer: Renderer,
    render_state: RenderState,
    world: World
}
impl_with_input!(ClientApp, InputState);

impl AppInit<Window> for ClientApp {
    fn try_new(window: Window) -> Result<Self, ClientAppError> {
        window.set_title("Starflow");
        let (renderer, resources) = initialize_renderer(&window)?;

        let mut world = World::default();
        gen_demo_world(&mut world.voxels);

        Ok(Self {
            window,
            window_events: default(),
            input: default(),
            renderer,
            render_state: RenderState::new(resources),
            world
        })
    }
}

impl App for ClientApp {
    type Error = ClientAppError;

    fn update(&mut self) -> Result<(), Self::Error> {
        self.handle_input();
        self.world.update(&self.window_events);
        self.world.extract(&mut self.render_state);
        self.render_state.prepare(
            self.renderer.prepare(),
            &self.window_events,
            &self.world.voxels
        );
        self.renderer.render()?;
        self.window.request_redraw();
        Ok(())
    }
}

impl ClientApp {
    fn handle_input(&mut self) {
        // FIXME: Use events
        if !self.input.keyboard.is_pressed(Key::AltLeft) {
            self.window.set_cursor_visible(false);
            let _ = self.window.set_cursor_grab(CursorGrabMode::Locked);
        }
        else {
            self.window.set_cursor_visible(true);
            let _ = self.window.set_cursor_grab(CursorGrabMode::None);
        }

        // Camera WASD:
        let camera = &mut self.world.camera;
        if self.input.keyboard.is_pressed(Key::W) {
            camera.eye += *camera.dir;
        }
        if self.input.keyboard.is_pressed(Key::S) {
            camera.eye -= *camera.dir;
        }
        let left = camera.left();
        if self.input.keyboard.is_pressed(Key::A) {
            camera.eye += *left;
        }
        if self.input.keyboard.is_pressed(Key::D) {
            camera.eye -= *left;
        }
        if self.input.keyboard.is_pressed(Key::Space) {
            camera.eye += *camera.up;
        }
        if self.input.keyboard.is_pressed(Key::ShiftLeft) {
            camera.eye -= *camera.up;
        }

        // Camera drag:
        if !self.input.keyboard.is_pressed(Key::AltLeft) {
            let Size2 { width, height } = self.window.inner_size();
            let delta =
                self.input.mouse.delta.as_vec2() / vec2(width as f32, height as f32);
            if delta != Vec2::ZERO {
                let yaw = Quat::from_rotation_y(delta.x);
                let pitch = Quat::from_axis_angle(*left, -delta.y);
                let rotation = pitch * yaw;
                camera.dir = Dir3::new_normalize(rotation * *camera.dir);
            }
        }

        if self.input.mouse.buttons.is_just_pressed(MouseButton::Left) {
            self.world.voxels.set_voxel(camera.eye.as_ivec3(), 1);
        }
    }
}

fn main() -> anyhow::Result<()> {
    init_tracing();
    match WindowedRunner::<ClientApp>::run() {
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
