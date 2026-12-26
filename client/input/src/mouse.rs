use bitvec::BitArr;
use strum::EnumCount;

use starflow_math::vector::Vec2D;

use crate::button::{ButtonCode, ButtonInput};


#[derive(Default)]
pub struct MouseInput {
    pub pos: Vec2D,
    pub delta: Vec2D,
    pub buttons: ButtonInput<MouseButton>
}

impl MouseInput {
    pub fn end_frame(&mut self) {
        self.delta = Vec2D::ZERO;
        self.buttons.end_frame();
    }
}


#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, EnumCount)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other // TODO: Correct other buttons
}

impl ButtonCode for MouseButton {
    type BitStorage = BitArr!(for {Self::COUNT});
    fn index(self) -> usize { self as usize }
}
