#[cfg(feature = "derive")]
pub use starflow_core_derive::With;

pub trait App {
    type Error;

    fn update(&mut self) -> Result<(), Self::Error>;
}

pub trait AppInit<I>
where Self: App + Sized
{
    fn try_new(input: I) -> Result<Self, Self::Error>;
}

#[must_use]
pub enum AppExit<E, RE> {
    Success,
    Error(E),
    RunnerError(RE)
}

pub trait AppRunner<A>
where A: AppInit<Self::Input>
{
    type Input;
    type Error;

    fn run() -> AppExit<A::Error, Self::Error>
    where A: AppInit<Self::Input>;
}


pub trait With<T>: App {
    fn with_ref(&self) -> &T;
    fn with_mut(&mut self) -> &mut T;
}

pub trait AppExt: App {
    fn get<T>(&self) -> &T
    where Self: With<T> {
        With::<T>::with_ref(self)
    }

    fn get_mut<T>(&mut self) -> &mut T
    where Self: With<T> {
        With::<T>::with_mut(self)
    }
}

impl<T: App> AppExt for T {}
