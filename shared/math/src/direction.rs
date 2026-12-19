use derive_more::Deref;

use crate::{
    traits::vector::FloatVec,
    vector::{Vec2, Vec2D, Vec3, Vec3A, Vec3D, Vec4, Vec4D}
};


pub type Dir2 = Dir<Vec2>;
pub type Dir3 = Dir<Vec3>;
pub type Dir4 = Dir<Vec4>;
pub type Dir2D = Dir<Vec2D>;
pub type Dir3D = Dir<Vec3D>;
pub type Dir4D = Dir<Vec4D>;
pub type Dir3A = Dir<Vec3A>;


#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Deref, Debug)]
pub struct Dir<V: FloatVec>(V);

impl<V: FloatVec> Dir<V> {
    pub fn new_normalize(value: V) -> Self {
        let normalized = value.normalize();
        debug_assert!(
            normalized.is_normalized(),
            "The vector given to Dir::new_normalize cannot be normalized"
        );
        Self(normalized)
    }

    pub fn try_new_normalize(value: V) -> Option<Self> {
        Some(Self(value.try_normalize()?))
    }

    pub fn try_new(value: V) -> Option<Self> {
        if value.is_normalized() {
            Some(Self(value))
        }
        else {
            None
        }
    }

    pub fn new_unchecked(value: V) -> Self {
        debug_assert!(
            value.is_normalized(),
            "The vector given to Dir::new_unchecked is not normalized"
        );
        Self(value)
    }
}
