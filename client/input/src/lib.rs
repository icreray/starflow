pub mod button;
pub mod keyboard;
pub mod mouse;

use starflow_math::vector::Vec2D;

use crate::{
    keyboard::{Key, KeyboardInput},
    mouse::{MouseButton, MouseInput}
};


pub trait InputTracker {
    fn press_key(&mut self, key: Key);
    fn release_key(&mut self, key: Key);

    fn move_cursor(&mut self, pos: Vec2D);
    fn accumulate_mouse_delta(&mut self, delta: Vec2D);
    fn press_mouse_button(&mut self, button: MouseButton);
    fn release_mouse_button(&mut self, button: MouseButton);

    fn end_frame(&mut self);
}

pub trait WithInput {
    type Tracker: InputTracker;
    fn input_mut(&mut self) -> &mut Self::Tracker;
}

#[doc = "hidden"]
pub use starflow_core::app::With;

#[macro_export]
macro_rules! impl_with_input {
    ($app:ty, $tracker:ty) => {
        impl $crate::WithInput for $app {
            type Tracker = $tracker;
            fn input_mut(&mut self) -> &mut Self::Tracker {
                $crate::With::<$tracker>::with_mut(self)
            }
        }
    };
}


#[derive(Default)]
pub struct InputState {
    pub keyboard: KeyboardInput,
    pub mouse: MouseInput
}

impl InputTracker for InputState {
    fn press_key(&mut self, input: Key) { self.keyboard.press(input); }
    fn release_key(&mut self, input: Key) { self.keyboard.release(input); }

    fn move_cursor(&mut self, pos: Vec2D) { self.mouse.pos = pos; }
    fn accumulate_mouse_delta(&mut self, delta: Vec2D) { self.mouse.delta += delta; }
    fn press_mouse_button(&mut self, button: MouseButton) {
        self.mouse.buttons.press(button);
    }
    fn release_mouse_button(&mut self, button: MouseButton) {
        self.mouse.buttons.release(button);
    }

    fn end_frame(&mut self) {
        self.keyboard.end_frame();
        self.mouse.end_frame();
    }
}
