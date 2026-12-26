pub use glam::{camera::lh::view, dcamera::lh::view as viewd};


pub mod proj {
    use glam::{camera::lh::proj::vulkan as proj, dcamera::lh::proj::vulkan as projd};

    use crate::{
        matrix::{Mat4, Mat4D},
        traits::Float
    };


    #[derive(Clone, Copy, PartialEq, Debug)]
    pub struct PerspectiveProj<T: Float> {
        pub fov: T,
        pub aspect: T,
        pub near: T,
        pub far: T
    }

    macro_rules! impl_default {
        ($($scalar_ty:ty),*) => {
            $(
                impl Default for PerspectiveProj<$scalar_ty> {
                    fn default() -> Self {
                        Self {
                            fov: 60.0.to_radians(),
                            aspect: 800.0 / 600.0,
                            near: 0.1,
                            far: 1000.0
                        }
                    }
                }
            )*
        };
    }

    impl_default!(f32, f64);

    impl PerspectiveProj<f32> {
        pub fn to_mat4(&self) -> Mat4 {
            proj::perspective(self.fov, self.aspect, self.near, self.far)
        }
    }

    impl PerspectiveProj<f64> {
        pub fn to_mat4(&self) -> Mat4D {
            projd::perspective(self.fov, self.aspect, self.near, self.far)
        }
    }
}
