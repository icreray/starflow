#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size2<T> {
    pub width: T,
    pub height: T
}

impl<T> Size2<T> {
    pub fn new(width: T, height: T) -> Self { Self { width, height } }

    pub fn cast<U>(self) -> Size2<U>
    where U: From<T> {
        Size2 {
            width: self.width.into(),
            height: self.height.into()
        }
    }

    pub fn try_cast<U>(self) -> Result<Size2<U>, U::Error>
    where U: TryFrom<T> {
        Ok(Size2 {
            width: self.width.try_into()?,
            height: self.height.try_into()?
        })
    }
}

impl<T: Ord + Copy> Size2<T> {
    pub fn min(self, other: Size2<T>) -> Self {
        Self {
            width: self.width.min(other.width),
            height: self.height.min(other.height)
        }
    }

    pub fn max(self, other: Size2<T>) -> Self {
        Self {
            width: self.width.max(other.width),
            height: self.height.max(other.height)
        }
    }

    pub fn clamp(self, min: Size2<T>, max: Size2<T>) -> Self {
        Self {
            width: self.width.clamp(min.width, max.width),
            height: self.height.clamp(min.height, max.height)
        }
    }

    pub fn min_each(self, other: T) -> Self {
        Self {
            width: self.width.min(other),
            height: self.height.min(other)
        }
    }

    pub fn max_each(self, other: T) -> Self {
        Self {
            width: self.width.max(other),
            height: self.height.max(other)
        }
    }

    pub fn clamp_each(self, min: T, max: T) -> Self {
        Self {
            width: self.width.clamp(min, max),
            height: self.height.clamp(min, max)
        }
    }
}


use std::ops::Div;

#[allow(unused)]
#[cfg(feature = "winit")]
pub use winit::*;
#[cfg(feature = "winit")]
mod winit {
    use winit::dpi::PhysicalSize;

    use super::Size2;

    impl<T> From<PhysicalSize<T>> for Size2<T> {
        fn from(PhysicalSize { width, height }: PhysicalSize<T>) -> Self {
            Self { width, height }
        }
    }
}
