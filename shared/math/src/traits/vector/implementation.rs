use super::{Vector, sealed};
use crate::{
    traits::SignedInt,
    vector::{bool::*, *}
};


macro_rules! impl_fn {
    ($type:ty {$(fn $fn_name:ident($($args:tt)*) $(-> $ret:ty)?;)+}) => {
        $(impl_fn!(@impl $type, $fn_name($($args)*) $(-> $ret)?);)+
    };
    // &mut self receiver
    (@impl $type:ty, $fn_name:ident(&mut self $(, $arg:ident : $arg_ty:ty)*) $(-> $ret:ty)?) => {
        #[inline]
        fn $fn_name(&mut self $(, $arg: $arg_ty)*) $(-> $ret)? {
            <$type>::$fn_name(self $(, $arg)*)
        }
    };
    // &self receiver
    (@impl $type:ty, $fn_name:ident(&self $(, $arg:ident : $arg_ty:ty)*) $(-> $ret:ty)?) => {
        #[inline]
        fn $fn_name(&self $(, $arg: $arg_ty)*) $(-> $ret)? {
            <$type>::$fn_name(self $(, $arg)*)
        }
    };
    // self receiver
    (@impl $type:ty, $fn_name:ident(self $(, $arg:ident : $arg_ty:ty)*) $(-> $ret:ty)?) => {
        #[inline]
        fn $fn_name(self $(, $arg: $arg_ty)*) $(-> $ret)? {
            <$type>::$fn_name(self $(, $arg)*)
        }
    };
    // Regular arguments without a receiver
    (@impl $type:ty, $fn_name:ident($($arg:ident : $arg_ty:ty),*) $(-> $ret:ty)?) => {
        #[inline]
        fn $fn_name($($arg: $arg_ty),*) $(-> $ret)? {
            <$type>::$fn_name($($arg),*)
        }
    };
}


macro_rules! impl_vector {
    ($scalar:ty => {$(($type:ty, $dim:literal, $mask:ty)),+}) => {
        $(
            impl sealed::Sealed for $type {}

            impl super::Vector for $type {
                type Scalar = $scalar;
                type Mask = $mask;

                type Array = [Self::Scalar; $dim];
                type Axes = [Self; $dim];

                const DIM: usize = $dim;

                const ZERO: Self = <$type>::ZERO;
                const ONE: Self = <$type>::ONE;
                const MIN: Self = <$type>::MIN;
                const MAX: Self = <$type>::MAX;
                const AXES: Self::Axes = <$type>::AXES;

                fn map<F>(self, f: F) -> Self
                where F: FnMut(Self::Scalar) -> Self::Scalar { <$type>::map(self, f) }

                impl_fn!($type {
                    fn splat(v: Self::Scalar) -> Self;
                    fn from_array(a: Self::Array) -> Self;
                    fn to_array(&self) -> Self::Array;
                    fn from_slice(slice: &[Self::Scalar]) -> Self;
                    fn write_to_slice(self, slice: &mut [Self::Scalar]);
                    fn select(mask: Self::Mask, if_true: Self, if_false: Self) -> Self;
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
                });
            }
        )*
    };
}

impl_vector!(f32 => {
    (Vec2, 2, Vec2B), (Vec3, 3, Vec3B), (Vec3A, 3, Vec3BA), (Vec4, 4, Vec4BA)
});
impl_vector!(f64 => {
    (Vec2D, 2, Vec2B), (Vec3D, 3, Vec3B), (Vec4D, 4, Vec4B)
});
impl_vector!(i8 => {
    (Vec2I8, 2, Vec2B), (Vec3I8, 3, Vec3B), (Vec4I8, 4, Vec4B)
});
impl_vector!(i16 => {
    (Vec2I16, 2, Vec2B), (Vec3I16, 3, Vec3B), (Vec4I16, 4, Vec4B)
});
impl_vector!(i32 => {
    (Vec2I, 2, Vec2B), (Vec3I, 3, Vec3B), (Vec4I, 4, Vec4B)
});
impl_vector!(i64 => {
    (Vec2I64, 2, Vec2B), (Vec3I64, 3, Vec3B), (Vec4I64, 4, Vec4B)
});
impl_vector!(isize => {
    (Vec2ISize, 2, Vec2B), (Vec3ISize, 3, Vec3B), (Vec4ISize, 4, Vec4B)
});
impl_vector!(u8 => {
    (Vec2U8, 2, Vec2B), (Vec3U8, 3, Vec3B), (Vec4U8, 4, Vec4B)
});
impl_vector!(u16 => {
    (Vec2U16, 2, Vec2B), (Vec3U16, 3, Vec3B), (Vec4U16, 4, Vec4B)
});
impl_vector!(u32 => {
    (Vec2U, 2, Vec2B), (Vec3U, 3, Vec3B), (Vec4U, 4, Vec4B)
});
impl_vector!(u64 => {
    (Vec2U64, 2, Vec2B), (Vec3U64, 3, Vec3B), (Vec4U64, 4, Vec4B)
});
impl_vector!(usize => {
    (Vec2USize, 2, Vec2B), (Vec3USize, 3, Vec3B), (Vec4USize, 4, Vec4B)
});


macro_rules! impl_vector_x {
    (@impl_xy $type:ty) => {
        const X: Self = <$type>::X;
        const Y: Self = <$type>::Y;
        #[inline] fn x(self) -> Self::Scalar { self.x }
        #[inline] fn y(self) -> Self::Scalar { self.y }
        impl_fn!($type {
            fn with_x(self, x: Self::Scalar) -> Self;
            fn with_y(self, y: Self::Scalar) -> Self;
        });
    };
    (@impl_xyz $type:ty) => {
        impl_vector_x!(@impl_xy $type);
        const Z: Self = <$type>::Z;
        #[inline] fn z(self) -> Self::Scalar { self.z }
        impl_fn!($type {
            fn with_z(self, z: Self::Scalar) -> Self;
        });
    };
    (@impl_xyzw $type:ty) => {
        impl_vector_x!(@impl_xyz $type);
        const W: Self = <$type>::W;
        #[inline] fn w(self) -> Self::Scalar { self.w }
        impl_fn!($type {
            fn with_w(self, w: Self::Scalar) -> Self;
        });
    };
    (@d2 $d2:ty => $d3:ty) => {
        impl super::Vector2 for $d2 {
            type Extended = $d3;
            impl_vector_x!(@impl_xy $d2);
            impl_fn!($d2 {
                fn new(x: Self::Scalar, y: Self::Scalar) -> Self;
                fn extend(self, z: Self::Scalar) -> Self::Extended;
            });
        }
    };
    (@d3 $d2:ty => $d3:ty => $d4:ty) => {
        impl super::Vector3 for $d3 {
            type Extended = $d4;
            type Truncated = $d2;
            impl_vector_x!(@impl_xyz $d3);
            impl_fn!($d3 {
                fn new(x: Self::Scalar, y: Self::Scalar, z: Self::Scalar) -> Self;
                fn extend(self, w: Self::Scalar) -> Self::Extended;
                fn truncate(self) -> Self::Truncated;
                fn cross(self, rhs: Self) -> Self;
            });
        }
    };
    (@d4 $d3:ty => $d4:ty) => {
        impl super::Vector4 for $d4 {
            type Truncated = $d3;
            impl_vector_x!(@impl_xyzw $d4);
            impl_fn!($d4 {
                fn new(x: Self::Scalar, y: Self::Scalar, z: Self::Scalar, w: Self::Scalar) -> Self;
                fn truncate(self) -> Self::Truncated;
            });
        }
    };
    ($(($d2:ty => $d3:ty => $d4:ty)),+) => {
        $(
            impl_vector_x!(@d2 $d2 => $d3);
            impl_vector_x!(@d3 $d2 => $d3 => $d4);
            impl_vector_x!(@d4 $d3 => $d4);
        )*
    };
}

impl_vector_x!(
    (Vec2 => Vec3 => Vec4),
    (Vec2D => Vec3D => Vec4D),
    (Vec2I8 => Vec3I8 => Vec4I8),
    (Vec2I16 => Vec3I16 => Vec4I16),
    (Vec2I => Vec3I => Vec4I),
    (Vec2I64 => Vec3I64 => Vec4I64),
    (Vec2ISize => Vec3ISize => Vec4ISize),
    (Vec2U8 => Vec3U8 => Vec4U8),
    (Vec2U16 => Vec3U16 => Vec4U16),
    (Vec2U => Vec3U => Vec4U),
    (Vec2U64 => Vec3U64 => Vec4U64),
    (Vec2USize => Vec3USize => Vec4USize)
);
impl_vector_x!(@d3 Vec2 => Vec3A => Vec4);


macro_rules! impl_mask_vector {
    ($(($dim:literal, $($type:ty),+)),+) => {
        $($(
            impl sealed::Sealed for $type {}

            impl super::MaskVec for $type {
                type Array = [bool; $dim];

                const DIM: usize = $dim;

                const FALSE: Self = <$type>::FALSE;
                const TRUE: Self = <$type>::TRUE;

                impl_fn!($type {
                    fn splat(v: bool) -> Self;
                    fn from_array(a: Self::Array) -> Self;
                    fn bitmask(self) -> u32;
                    fn any(self) -> bool;
                    fn all(self) -> bool;
                    fn test(self, index: usize) -> bool;
                    fn set(&mut self, index: usize, value: bool);
                });
            }
        )*)*
    };
}

impl_mask_vector!((2, Vec2B), (3, Vec3B, Vec3BA), (4, Vec4B, Vec4BA));


macro_rules! impl_signed_vector {
    ($($type:ty),+) => {
        $(
            impl super::SignedVec for $type
            {
                const NEG_ONE: Self = <$type>::NEG_ONE;

                impl_fn!($type {
                    fn abs(self) -> Self;
                    fn signum(self) -> Self;
                    fn is_negative_bitmask(self) -> u32;
                    fn is_negative_mask(self) -> Self::Mask;
                    fn distance_squared(self, rhs: Self) -> Self::Scalar;
                    fn div_euclid(self, rhs: Self) -> Self;
                    fn rem_euclid(self, rhs: Self) -> Self;
                });
            }
        )*
    };
}

impl_signed_vector!(
    Vec2I8, Vec2I16, Vec2I, Vec2I64, Vec2ISize, Vec2, Vec2D, Vec3I8, Vec3I16, Vec3I,
    Vec3I64, Vec3ISize, Vec3, Vec3A, Vec3D, Vec4I8, Vec4I16, Vec4I, Vec4I64, Vec4ISize,
    Vec4, Vec4D
);


macro_rules! impl_float_vector {
    ($($type:ty),+) => {
        $(
            impl super::FloatVec for $type {
                const NAN: Self = <$type>::NAN;
                const INFINITY: Self = <$type>::INFINITY;
                const NEG_INFINITY: Self = <$type>::NEG_INFINITY;

                impl_fn!($type {
                    fn copysign(self, rhs: Self) -> Self;
                    fn is_finite(self) -> bool;
                    fn is_finite_mask(self) -> Self::Mask;
                    fn is_nan(self) -> bool;
                    fn is_nan_mask(self) -> Self::Mask;
                    fn length(self) -> Self::Scalar;
                    fn length_recip(self) -> Self::Scalar;
                    fn distance(self, rhs: Self) -> Self::Scalar;
                    fn normalize(self) -> Self;
                    fn try_normalize(self) -> Option<Self>;
                    fn normalize_or(self, fallback: Self) -> Self;
                    fn normalize_or_zero(self) -> Self;
                    fn normalize_and_length(self) -> (Self, Self::Scalar);
                    fn is_normalized(self) -> bool;
                    fn project_onto(self, rhs: Self) -> Self;
                    fn reject_from(self, rhs: Self) -> Self;
                    fn project_onto_normalized(self, rhs: Self) -> Self;
                    fn reject_from_normalized(self, rhs: Self) -> Self;
                    fn round(self) -> Self;
                    fn floor(self) -> Self;
                    fn ceil(self) -> Self;
                    fn trunc(self) -> Self;
                    fn step(self, rhs: Self) -> Self;
                    fn smoothstep(self, edge0: Self, edge1: Self) -> Self;
                    fn saturate(self) -> Self;
                    fn fract(self) -> Self;
                    fn fract_gl(self) -> Self;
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
                    fn lerp(self, rhs: Self, s: Self::Scalar) -> Self;
                    fn lerp_monotonic(self, rhs: Self, s: Self::Scalar) -> Self;
                    fn move_towards(self, rhs: Self, d: Self::Scalar) -> Self;
                    fn midpoint(self, rhs: Self) -> Self;
                    fn abs_diff_eq(self, rhs: Self, max_abs_diff: Self::Scalar) -> bool;
                    fn clamp_length(self, min: Self::Scalar, max: Self::Scalar) -> Self;
                    fn clamp_length_max(self, max: Self::Scalar) -> Self;
                    fn clamp_length_min(self, min: Self::Scalar) -> Self;
                    fn mul_add(self, a: Self, b: Self) -> Self;
                    fn reflect(self, normal: Self) -> Self;
                    fn refract(self, normal: Self, eta: Self::Scalar) -> Self;
                });
            }
        )*
    };
}

impl_float_vector!(Vec2, Vec2D, Vec3, Vec3A, Vec3D, Vec4, Vec4D);


macro_rules! impl_int_vector {
    (signed: $($type:ty),+) => {
        $(impl_int_vector!(@impl $type, <<$type as Vector>::Scalar as SignedInt>::Unsigned);)*
    };
    (unsigned: $($type:ty),+) => {
        $(impl_int_vector!(@impl $type, <$type as Vector>::Scalar);)*
    };
    (@impl $type:ty, $unsigned_scalar:ty) => {
        impl super::IntVec for $type {
            type UnsignedScalar = $unsigned_scalar;

            impl_fn!($type {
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
                fn checked_manhattan_distance(
                    self,
                    rhs: Self
                ) -> Option<Self::UnsignedScalar>;

                fn chebyshev_distance(self, rhs: Self) -> Self::UnsignedScalar;
            });
        }
    }
}

impl_int_vector!(signed:
    Vec2I8, Vec2I16, Vec2I, Vec2I64, Vec2ISize,
    Vec3I8, Vec3I16, Vec3I, Vec3I64, Vec3ISize,
    Vec4I8, Vec4I16, Vec4I, Vec4I64, Vec4ISize
);
impl_int_vector!(unsigned:
    Vec2U8, Vec2U16, Vec2U, Vec2U64, Vec2USize,
    Vec3U8, Vec3U16, Vec3U, Vec3U64, Vec3USize,
    Vec4U8, Vec4U16, Vec4U, Vec4U64, Vec4USize
);
