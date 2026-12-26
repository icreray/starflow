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

pub trait AppRunner {
    type Input;
    type Error;

    fn run<A>() -> AppExit<A::Error, Self::Error>
    where A: AppInit<Self::Input>;
}

pub trait With<T>: App {
    fn get(&self) -> &T;
    fn get_mut(&mut self) -> &mut T;
}
