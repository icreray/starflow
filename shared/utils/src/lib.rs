pub use default::default;


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size2<T> {
    pub width: T,
    pub height: T
}

impl<T> Size2<T> {
    pub fn new(width: T, height: T) -> Self { Self { width, height } }
}


#[allow(unused)]
#[cfg(feature = "winit")]
pub use winit::*;
#[cfg(feature = "winit")]
mod winit {
    use winit::dpi::PhysicalSize;

    use crate::Size2;

    impl<T> From<PhysicalSize<T>> for Size2<T> {
        fn from(PhysicalSize { width, height }: PhysicalSize<T>) -> Self {
            Self { width, height }
        }
    }
}
