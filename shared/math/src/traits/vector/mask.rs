use std::{fmt, hash::Hash, ops};

use super::sealed;


pub trait MaskVec: sealed::Sealed
where
    Self: Clone + Copy + Default + PartialEq + Eq + Hash,
    for<'a> Self: ops::BitAnd<Output = Self>
        + ops::BitAnd<&'a Self, Output = Self>
        + ops::BitAndAssign
        + ops::BitAndAssign<&'a Self>
        + ops::BitOr<Output = Self>
        + ops::BitOr<&'a Self, Output = Self>
        + ops::BitOrAssign
        + ops::BitOrAssign<&'a Self>
        + ops::BitXor<Output = Self>
        + ops::BitXor<&'a Self, Output = Self>
        + ops::BitXorAssign
        + ops::BitXorAssign<&'a Self>,
    Self: fmt::Debug + fmt::Display
{
    type Array: Copy + AsRef<[bool]> + AsMut<[bool]>;

    const DIM: usize;

    const FALSE: Self;
    const TRUE: Self;

    fn splat(v: bool) -> Self;
    fn from_array(a: Self::Array) -> Self;
    fn bitmask(self) -> u32;
    fn any(self) -> bool;
    fn all(self) -> bool;
    fn test(self, index: usize) -> bool;
    fn set(&mut self, index: usize, value: bool);
}
