pub mod vector;

pub use num_traits::*;


pub trait SignedInt: PrimInt + Signed {
    type Unsigned: UnsignedInt;
}


pub trait UnsignedInt: PrimInt + Unsigned {
    type Signed: SignedInt;
}

macro_rules! impl_signed_unsigned {
    ($(($signed:ty, $unsigned:ty)),+) => {
        $(
            impl SignedInt for $signed { type Unsigned = $unsigned; }
            impl UnsignedInt for $unsigned { type Signed = $signed; }
        )*
    };
}

impl_signed_unsigned!(
    (i8, u8),
    (i16, u16),
    (i32, u32),
    (i64, u64),
    (i128, u128),
    (isize, usize)
);


pub mod ops {
    use std::ops;

    macro_rules! define_closed_biop {
        ($closed_name:ident, [$($op:tt)+], [$($op_assign:tt)+]) => {
            pub trait $closed_name<Rhs = Self>:
                $($op)+<Rhs, Output = Self> + $($op_assign)+<Rhs>
            {}

            impl<T, Rhs> $closed_name<Rhs> for T where T:
                $($op)+<Rhs, Output = Self> + $($op_assign)+<Rhs>
            {}
        };
    }
    define_closed_biop!(ClosedAdd, [ops::Add], [ops::AddAssign]);
    define_closed_biop!(ClosedSub, [ops::Sub], [ops::SubAssign]);
    define_closed_biop!(ClosedMul, [ops::Mul], [ops::MulAssign]);
    define_closed_biop!(ClosedDiv, [ops::Div], [ops::DivAssign]);
    define_closed_biop!(ClosedRem, [ops::Rem], [ops::RemAssign]);
    define_closed_biop!(ClosedBitAnd, [ops::BitAnd], [ops::BitAndAssign]);
    define_closed_biop!(ClosedBitOr, [ops::BitOr], [ops::BitOrAssign]);
    define_closed_biop!(ClosedBitXor, [ops::BitXor], [ops::BitXorAssign]);
}
