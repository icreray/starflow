use std::{hash::Hash, ops};

use crate::traits::ops::{ClosedBitAnd, ClosedBitOr, ClosedBitXor};

use super::sealed;


pub trait MaskVec: sealed::Sealed
where
    Self: Clone + Copy + Default + PartialEq + Eq + Hash,
    Self: ops::Not<Output = Self> + ClosedBitAnd + ClosedBitOr + ClosedBitXor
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


pub trait MaskVecRefOps: MaskVec
where for<'a> Self: ClosedBitAnd<&'a Self> + ClosedBitOr<&'a Self> + ClosedBitXor<&'a Self>
{
}
