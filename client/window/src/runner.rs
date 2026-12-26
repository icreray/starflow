use std::marker::PhantomData;

use thiserror::Error;
use winit::{
    application::ApplicationHandler,
    error::{EventLoopError, OsError},
    event::{DeviceEvent, DeviceId, ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::PhysicalKey,
    window::WindowId
};

use starflow_core::app::{App, AppExit, AppExt, AppInit, AppRunner, With};
use starflow_input::{InputTracker, WithInput};
use starflow_utils::default;

use crate::{Window, WindowEvents, converters, event::WindowResized};


/// Single window [`AppRunner`]
pub struct WindowedRunner<A>(PhantomData<fn() -> A>);

impl<A> AppRunner<A> for WindowedRunner<A>
where A: AppInit<Window> + WithInput + With<WindowEvents>
{
    type Input = Window;
    type Error = PlatformError;

    fn run() -> AppExit<A::Error, Self::Error> {
        let event_loop = match EventLoop::new() {
            Ok(event_loop) => event_loop,
            Err(e) => return AppExit::RunnerError(PlatformError::InitEventLoop(e))
        };
        event_loop.set_control_flow(ControlFlow::Poll);

        let mut handler = AppHandler::<A>::default();
        if let Err(e) = event_loop.run_app(&mut handler) {
            return AppExit::RunnerError(PlatformError::ExitEventLoop(e));
        }
        handler.exit
    }
}

#[derive(Error, Debug)]
pub enum PlatformError {
    #[error("Failed to initialize event loop")]
    InitEventLoop(#[source] EventLoopError),
    #[error("Event loop exited with an error")]
    ExitEventLoop(#[source] EventLoopError),
    #[error("Failed to create window")]
    CreateWindow(#[source] OsError)
}


struct AppHandler<A: App> {
    app: Option<A>,
    exit: AppExit<A::Error, PlatformError>
}

impl<A: App> Default for AppHandler<A> {
    fn default() -> Self {
        Self {
            app: None,
            exit: AppExit::Success
        }
    }
}

impl<A> ApplicationHandler for AppHandler<A>
where A: AppInit<Window> + WithInput + With<WindowEvents>
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.app.is_none() {
            let window = match event_loop.create_window(default()) {
                Ok(window) => Window::new(window),
                Err(e) => {
                    self.exit = AppExit::RunnerError(PlatformError::CreateWindow(e));
                    event_loop.exit();
                    return;
                }
            };
            self.app = match A::try_new(window) {
                Ok(app) => Some(app),
                Err(e) => {
                    self.exit = AppExit::Error(e);
                    event_loop.exit();
                    return;
                }
            };
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent
    ) {
        let Some(app) = &mut self.app
        else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                app.get_mut::<WindowEvents>().resized = Some(WindowResized {
                    new_size: size.into()
                })
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        ..
                    },
                ..
            } => match state {
                ElementState::Pressed => {
                    app.input_mut().press_key(converters::convert_key(code))
                }
                ElementState::Released => {
                    app.input_mut().release_key(converters::convert_key(code))
                }
            },
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = position.into();
                app.input_mut().move_cursor((x, y).into());
            }
            WindowEvent::MouseInput { state, button, .. } => match state {
                ElementState::Pressed => app
                    .input_mut()
                    .press_mouse_button(converters::convert_mouse_button(button)),
                ElementState::Released => app
                    .input_mut()
                    .release_mouse_button(converters::convert_mouse_button(button))
            },
            WindowEvent::RedrawRequested => {
                if let Err(e) = app.update() {
                    self.exit = AppExit::Error(e);
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent
    ) {
        if let Some(app) = self.app.as_mut()
            && let DeviceEvent::MouseMotion { delta } = event
        {
            app.input_mut().accumulate_mouse_delta(delta.into());
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        let Some(app) = &mut self.app
        else {
            return;
        };

        app.input_mut().end_frame();
        *app.get_mut::<WindowEvents>() = default();
    }
}
