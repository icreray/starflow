use std::{
    hash::Hash,
    ops::{Deref, DerefMut}
};

use bitvec::slice::BitSlice;
use strum::EnumCount;

use starflow_utils::default;


pub trait ButtonCode: Copy + Eq + Ord + Hash + EnumCount {
    type BitStorage: Deref<Target = BitSlice> + DerefMut + Default;
    fn index(self) -> usize;
}


pub struct ButtonInput<B: ButtonCode> {
    just_pressed: B::BitStorage,
    pressed: B::BitStorage,
    just_released: B::BitStorage
}

impl<B: ButtonCode> Default for ButtonInput<B> {
    fn default() -> Self {
        Self {
            just_pressed: default(),
            pressed: default(),
            just_released: default()
        }
    }
}

impl<B: ButtonCode> ButtonInput<B> {
    pub fn press(&mut self, input: B) {
        if !self.pressed.replace(input.index(), true) {
            self.just_pressed.set(input.index(), true);
        }
    }

    pub fn release(&mut self, input: B) {
        if self.pressed.replace(input.index(), false) {
            self.just_released.set(input.index(), true);
        }
    }

    pub fn is_pressed(&self, input: B) -> bool { self.pressed[input.index()] }
    pub fn is_just_pressed(&self, input: B) -> bool { self.just_pressed[input.index()] }
    pub fn is_just_released(&self, input: B) -> bool { self.just_released[input.index()] }

    pub fn clear_just_pressed(&mut self) { self.just_pressed.fill(false); }
    pub fn clear_just_released(&mut self) { self.just_released.fill(false); }

    pub fn end_frame(&mut self) {
        self.clear_just_pressed();
        self.clear_just_released();
    }
}
