mod float;
mod implementation;
mod mask;
mod signed;

pub use self::{float::*, mask::*, signed::*};

use std::{
    fmt,
    iter::{Product, Sum},
    ops::{self, Index, IndexMut}
};

use crate::traits::Num;


/// Generic numeric vector of any length
pub trait Vector: sealed::Sealed
where
    Self: Clone + Copy + Default + PartialEq,
    Self: Index<usize, Output = Self::Scalar> + IndexMut<usize>,
    for<'a> Self: ops::Add<Output = Self>
        + ops::Add<&'a Self, Output = Self>
        + ops::AddAssign
        + ops::AddAssign<&'a Self>
        + ops::Add<Self::Scalar, Output = Self>
        + ops::Add<&'a Self::Scalar, Output = Self>
        + ops::AddAssign<&'a Self::Scalar>
        + ops::AddAssign<Self::Scalar>,
    for<'a> Self: ops::Sub<Output = Self>
        + ops::Sub<&'a Self, Output = Self>
        + ops::SubAssign
        + ops::SubAssign<&'a Self>
        + ops::Sub<Self::Scalar, Output = Self>
        + ops::Sub<&'a Self::Scalar, Output = Self>
        + ops::SubAssign<&'a Self::Scalar>
        + ops::SubAssign<Self::Scalar>,
    for<'a> Self: ops::Mul<Output = Self>
        + ops::Mul<&'a Self, Output = Self>
        + ops::MulAssign
        + ops::MulAssign<&'a Self>
        + ops::Mul<Self::Scalar, Output = Self>
        + ops::Mul<&'a Self::Scalar, Output = Self>
        + ops::MulAssign<&'a Self::Scalar>
        + ops::MulAssign<Self::Scalar>,
    for<'a> Self: ops::Div<Output = Self>
        + ops::Div<&'a Self, Output = Self>
        + ops::DivAssign
        + ops::DivAssign<&'a Self>
        + ops::Div<Self::Scalar, Output = Self>
        + ops::Div<&'a Self::Scalar, Output = Self>
        + ops::DivAssign<&'a Self::Scalar>
        + ops::DivAssign<Self::Scalar>,
    for<'a> Self: ops::Rem<Output = Self>
        + ops::Rem<&'a Self, Output = Self>
        + ops::RemAssign
        + ops::RemAssign<&'a Self>
        + ops::Rem<Self::Scalar, Output = Self>
        + ops::Rem<&'a Self::Scalar, Output = Self>
        + ops::RemAssign<&'a Self::Scalar>
        + ops::RemAssign<Self::Scalar>,
    for<'a> Self::Scalar: ops::Add<Self, Output = Self>
        + ops::Add<&'a Self, Output = Self>
        + ops::Sub<Self, Output = Self>
        + ops::Sub<&'a Self, Output = Self>
        + ops::Mul<Self, Output = Self>
        + ops::Mul<&'a Self, Output = Self>
        + ops::Div<Self, Output = Self>
        + ops::Div<&'a Self, Output = Self>,
    Self: AsRef<Self::Array> + AsMut<Self::Array>,
    Self: fmt::Debug + fmt::Display,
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


mod sealed {
    pub trait Sealed {}
}
