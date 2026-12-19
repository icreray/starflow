use std::ops;

use super::Vector;
use crate::traits::Signed;


pub trait SignedVec: Vector<Scalar: Signed>
where
    Self: ops::Neg<Output = Self>,
    for<'a> &'a Self: ops::Neg<Output = Self>
{
    const NEG_ONE: Self;

    fn abs(self) -> Self;
    fn signum(self) -> Self;
    fn is_negative_bitmask(self) -> u32;
    fn is_negative_mask(self) -> Self::Mask;
    fn distance_squared(self, rhs: Self) -> Self::Scalar;
    fn div_euclid(self, rhs: Self) -> Self;
    fn rem_euclid(self, rhs: Self) -> Self;
}
