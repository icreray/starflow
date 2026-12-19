use super::Vector;
use crate::traits::Float;


pub trait FloatVec: Vector<Scalar: Float> {
    const NAN: Self;
    const INFINITY: Self;
    const NEG_INFINITY: Self;

    // Floating-point properties
    fn copysign(self, rhs: Self) -> Self;

    fn is_finite(self) -> bool;
    fn is_finite_mask(self) -> Self::Mask;

    fn is_nan(self) -> bool;
    fn is_nan_mask(self) -> Self::Mask;

    // Length and distance
    fn length(self) -> Self::Scalar;
    fn length_recip(self) -> Self::Scalar;
    fn distance(self, rhs: Self) -> Self::Scalar;

    // Normalization
    fn normalize(self) -> Self;
    fn try_normalize(self) -> Option<Self>;
    fn normalize_or(self, fallback: Self) -> Self;
    fn normalize_or_zero(self) -> Self;

    fn normalize_and_length(self) -> (Self, Self::Scalar);
    fn is_normalized(self) -> bool;

    // Projection and rejection
    fn project_onto(self, rhs: Self) -> Self;
    fn reject_from(self, rhs: Self) -> Self;

    fn project_onto_normalized(self, rhs: Self) -> Self;
    fn reject_from_normalized(self, rhs: Self) -> Self;

    // Rounding and interpolation
    fn round(self) -> Self;
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn trunc(self) -> Self;

    fn step(self, rhs: Self) -> Self;
    fn smoothstep(self, edge0: Self, edge1: Self) -> Self;
    fn saturate(self) -> Self;

    fn fract(self) -> Self;
    fn fract_gl(self) -> Self;

    // Exponential and trigonometric functions
    fn exp(self) -> Self;
    fn exp2(self) -> Self;

    fn ln(self) -> Self;
    fn log2(self) -> Self;
    fn powf(self, n: Self::Scalar) -> Self;

    fn sqrt(self) -> Self;

    fn cos(self) -> Self;
    fn sin(self) -> Self;
    fn sin_cos(self) -> (Self, Self);

    fn recip(self) -> Self;

    // Interpolation and movement
    fn lerp(self, rhs: Self, s: Self::Scalar) -> Self;
    fn lerp_monotonic(self, rhs: Self, s: Self::Scalar) -> Self;

    fn move_towards(self, rhs: Self, d: Self::Scalar) -> Self;
    fn midpoint(self, rhs: Self) -> Self;

    fn abs_diff_eq(self, rhs: Self, max_abs_diff: Self::Scalar) -> bool;

    // Length constraints
    fn clamp_length(self, min: Self::Scalar, max: Self::Scalar) -> Self;
    fn clamp_length_max(self, max: Self::Scalar) -> Self;
    fn clamp_length_min(self, min: Self::Scalar) -> Self;

    // Geometric operations
    fn mul_add(self, a: Self, b: Self) -> Self;
    fn reflect(self, normal: Self) -> Self;
    fn refract(self, normal: Self, eta: Self::Scalar) -> Self;
}
