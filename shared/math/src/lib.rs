pub mod camera;
pub mod direction;
pub mod traits;

// Re-export glam types with {type}{dimensions}{scalar} naming convention
pub mod ext {
    pub use glam::FloatExt;
}

pub mod vector {
    pub mod swizzles {
        pub use glam::swizzles;
    }

    pub use glam::{
        f32::{Vec2, Vec3, Vec3A, Vec4, vec2, vec3, vec3a, vec4},
        f64::{
            DVec2 as Vec2D, DVec3 as Vec3D, DVec4 as Vec4D, dvec2 as vec2d,
            dvec3 as vec3d, dvec4 as vec4d
        },
        i8::{
            I8Vec2 as Vec2I8, I8Vec3 as Vec3I8, I8Vec4 as Vec4I8, i8vec2 as vec2i8,
            i8vec3 as vec3i8, i8vec4 as vec4i8
        },
        i16::{
            I16Vec2 as Vec2I16, I16Vec3 as Vec3I16, I16Vec4 as Vec4I16,
            i16vec2 as vec2i16, i16vec3 as vec3i16, i16vec4 as vec4i16
        },
        i32::{
            IVec2 as Vec2I, IVec3 as Vec3I, IVec4 as Vec4I, ivec2 as vec2i,
            ivec3 as vec3i, ivec4 as vec4i
        },
        i64::{
            I64Vec2 as Vec2I64, I64Vec3 as Vec3I64, I64Vec4 as Vec4I64,
            i64vec2 as vec2i64, i64vec3 as vec3i64, i64vec4 as vec4i64
        },
        isize::{
            ISizeVec2 as Vec2ISize, ISizeVec3 as Vec3ISize, ISizeVec4 as Vec4ISize,
            isizevec2 as vec2isize, isizevec3 as vec3isize, isizevec4 as vec4isize
        },
        u8::{
            U8Vec2 as Vec2U8, U8Vec3 as Vec3U8, U8Vec4 as Vec4U8, u8vec2 as vec2u8,
            u8vec3 as vec3u8, u8vec4 as vec4u8
        },
        u16::{
            U16Vec2 as Vec2U16, U16Vec3 as Vec3U16, U16Vec4 as Vec4U16,
            u16vec2 as vec2u16, u16vec3 as vec3u16, u16vec4 as vec4u16
        },
        u32::{
            UVec2 as Vec2U, UVec3 as Vec3U, UVec4 as Vec4U, uvec2 as vec2u,
            uvec3 as vec3u, uvec4 as vec4u
        },
        u64::{
            U64Vec2 as Vec2U64, U64Vec3 as Vec3U64, U64Vec4 as Vec4U64,
            u64vec2 as vec2u64, u64vec3 as vec3u64, u64vec4 as vec4u64
        },
        usize::{
            USizeVec2 as Vec2USize, USizeVec3 as Vec3USize, USizeVec4 as Vec4USize,
            usizevec2 as vec2usize, usizevec3 as vec3usize, usizevec4 as vec4usize
        }
    };


    pub mod bool {
        pub use glam::bool::{
            BVec2 as Vec2B, BVec3 as Vec3B, BVec3A as Vec3BA, BVec4 as Vec4B,
            BVec4A as Vec4BA, bvec2 as vec2b, bvec3 as vec3b, bvec3a as vec3ba,
            bvec4 as vec4, bvec4a as vec4ba
        };
    }
}

pub mod matrix {
    pub use glam::{
        f32::{Mat2, Mat3, Mat3A, Mat4, mat2, mat3, mat3a, mat4},
        f64::{
            DMat2 as Mat2D, DMat3 as Mat3D, DMat4 as Mat4D, dmat2 as mat2d,
            dmat3 as mat3d, dmat4 as mat4d
        }
    };
}


pub mod quaternion {
    pub use glam::{
        f32::{Quat, quat},
        f64::{DQuat as QuatD, dquat}
    };
}


pub mod affine {
    pub use glam::{
        f32::{Affine2, Affine3, Affine3A},
        f64::{DAffine2, DAffine3}
    };
}
