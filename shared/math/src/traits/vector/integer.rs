use std::ops;

use super::Vector;
use crate::traits::{
    PrimInt, UnsignedInt,
    ops::{ClosedBitAnd, ClosedBitOr, ClosedBitXor}
};


pub trait IntVec: Vector<Scalar: PrimInt>
where
    Self: Eq,
    for<'a> Self: ops::Not<Output = Self>
        + ClosedBitAnd
        + ClosedBitAnd<Self::Scalar>
        + ClosedBitOr
        + ClosedBitOr<Self::Scalar>
        + ClosedBitXor
        + ClosedBitXor<Self::Scalar>
{
    type UnsignedScalar: UnsignedInt;

    fn checked_add(self, rhs: Self) -> Option<Self>;
    fn checked_sub(self, rhs: Self) -> Option<Self>;
    fn checked_mul(self, rhs: Self) -> Option<Self>;
    fn checked_div(self, rhs: Self) -> Option<Self>;

    fn wrapping_add(self, rhs: Self) -> Self;
    fn wrapping_sub(self, rhs: Self) -> Self;
    fn wrapping_mul(self, rhs: Self) -> Self;
    fn wrapping_div(self, rhs: Self) -> Self;

    fn saturating_add(self, rhs: Self) -> Self;
    fn saturating_sub(self, rhs: Self) -> Self;
    fn saturating_mul(self, rhs: Self) -> Self;
    fn saturating_div(self, rhs: Self) -> Self;

    fn manhattan_distance(self, rhs: Self) -> Self::UnsignedScalar;
    fn checked_manhattan_distance(self, rhs: Self) -> Option<Self::UnsignedScalar>;
    fn chebyshev_distance(self, rhs: Self) -> Self::UnsignedScalar;
}


pub trait IntVecRefOps: IntVec
where for<'a> Self: ClosedBitAnd<&'a Self>
        + ClosedBitAnd<&'a Self::Scalar>
        + ClosedBitOr<&'a Self>
        + ClosedBitOr<&'a Self::Scalar>
        + ClosedBitXor<&'a Self>
        + ClosedBitXor<&'a Self::Scalar>
{
}
