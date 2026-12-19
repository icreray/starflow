mod float;
mod implementation;
mod integer;
mod mask;
mod signed;

pub use self::{float::*, integer::*, mask::*, signed::*};

use std::{
    iter::{Product, Sum},
    ops::{self, Index, IndexMut}
};

use crate::traits::{
    Num,
    ops::{ClosedAdd, ClosedDiv, ClosedMul, ClosedRem, ClosedSub}
};


/// Generic numeric vector of any length
pub trait Vector: sealed::Sealed
where
    Self: Clone + Copy + Default + PartialEq,
    Self: Index<usize, Output = Self::Scalar> + IndexMut<usize>,
    Self: ClosedAdd + ClosedAdd<Self::Scalar>,
    Self: ClosedSub + ClosedSub<Self::Scalar>,
    Self: ClosedMul + ClosedMul<Self::Scalar>,
    Self: ClosedDiv + ClosedDiv<Self::Scalar>,
    Self: ClosedRem + ClosedRem<Self::Scalar>,
    Self::Scalar: ops::Add<Self, Output = Self>
        + ops::Sub<Self, Output = Self>
        + ops::Mul<Self, Output = Self>
        + ops::Div<Self, Output = Self>,
    Self: AsRef<Self::Array> + AsMut<Self::Array>,
    for<'a> Self: Sum<Self> + Sum<&'a Self> + Product<Self> + Product<&'a Self>
{
    type Scalar: Num;
    type Mask: MaskVec;

    type Array: Copy + AsRef<[Self::Scalar]> + AsMut<[Self::Scalar]>;
    type Axes: Copy + AsRef<[Self]>;

    const DIM: usize;

    const ZERO: Self;
    const ONE: Self;
    const MIN: Self;
    const MAX: Self;
    const AXES: Self::Axes;

    // Constructors
    fn splat(v: Self::Scalar) -> Self;
    fn from_array(a: Self::Array) -> Self;
    fn to_array(&self) -> Self::Array;
    fn from_slice(slice: &[Self::Scalar]) -> Self;
    fn write_to_slice(self, slice: &mut [Self::Scalar]);

    // Component-wise operators
    fn select(mask: Self::Mask, if_true: Self, if_false: Self) -> Self;

    fn map<F>(self, f: F) -> Self
    where F: FnMut(Self::Scalar) -> Self::Scalar;

    // Common vectors operations
    fn dot(self, rhs: Self) -> Self::Scalar;
    fn dot_into_vec(self, rhs: Self) -> Self;

    fn min(self, rhs: Self) -> Self;
    fn max(self, rhs: Self) -> Self;
    fn clamp(self, min: Self, max: Self) -> Self;

    fn min_element(self) -> Self::Scalar;
    fn max_element(self) -> Self::Scalar;

    fn min_position(self) -> usize;
    fn max_position(self) -> usize;

    fn element_sum(self) -> Self::Scalar;
    fn element_product(self) -> Self::Scalar;

    fn cmpeq(self, rhs: Self) -> Self::Mask;
    fn cmpne(self, rhs: Self) -> Self::Mask;
    fn cmpge(self, rhs: Self) -> Self::Mask;
    fn cmpgt(self, rhs: Self) -> Self::Mask;
    fn cmple(self, rhs: Self) -> Self::Mask;
    fn cmplt(self, rhs: Self) -> Self::Mask;

    fn length_squared(self) -> Self::Scalar;
}


pub trait VectorRefOps: Vector
where
    for<'a> Self: ClosedAdd<&'a Self> + ClosedAdd<&'a Self::Scalar>,
    for<'a> Self: ClosedSub<&'a Self> + ClosedSub<&'a Self::Scalar>,
    for<'a> Self: ClosedMul<&'a Self> + ClosedMul<&'a Self::Scalar>,
    for<'a> Self: ClosedDiv<&'a Self> + ClosedDiv<&'a Self::Scalar>,
    for<'a> Self: ClosedRem<&'a Self> + ClosedRem<&'a Self::Scalar>,
    for<'a> Self::Scalar: ops::Add<&'a Self, Output = Self>
        + ops::Sub<&'a Self, Output = Self>
        + ops::Mul<&'a Self, Output = Self>
        + ops::Div<&'a Self, Output = Self>
{
}


mod sealed {
    pub trait Sealed {}
}
