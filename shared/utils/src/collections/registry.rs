use core::fmt;
use std::{
    borrow::Borrow,
    hash::{Hash, Hasher},
    marker::PhantomData,
    ops::{Index, IndexMut}
};

use thiserror::Error;

use crate::{collections::FixedHashMap, default};


pub struct Registry<T: RegistryTag> {
    lookup: FixedHashMap<T::Key, Handle<T>>,
    entries: Vec<T::Value>
}

impl<T: RegistryTag> Default for Registry<T> {
    #[inline]
    fn default() -> Self {
        Self {
            lookup: default(),
            entries: default()
        }
    }
}

impl<T: RegistryTag> Registry<T> {
    #[inline]
    #[must_use]
    pub fn new() -> Self { default() }

    #[inline]
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            lookup: FixedHashMap::with_capacity(capacity),
            entries: Vec::with_capacity(capacity)
        }
    }

    #[inline]
    pub fn len(&self) -> usize { self.entries.len() }

    #[inline]
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    pub fn reserve(&mut self, additional: usize) {
        self.lookup.reserve(additional);
        self.entries.reserve(additional);
    }

    pub fn set(&mut self, key: T::Key, value: T::Value) -> Handle<T> {
        if let Some(&handle) = self.lookup.get(&key) {
            self.entries[handle.index] = value;
            handle
        }
        else {
            let handle = Handle::from_index(self.entries.len());
            self.lookup.insert(key, handle);
            self.entries.push(value);
            handle
        }
    }

    #[inline]
    pub fn handle<Q>(&self, key: &Q) -> Option<Handle<T>>
    where
        T::Key: Borrow<Q>,
        Q: Eq + Hash + ?Sized
    {
        self.lookup.get(key).copied()
    }

    #[inline]
    pub fn handle_or_err<'a, Q>(
        &self,
        key: &'a Q
    ) -> Result<Handle<T>, RegistryError<T::Key>>
    where
        T::Key: Borrow<Q> + From<&'a Q>,
        Q: Eq + Hash + ?Sized
    {
        self.handle(key)
            .ok_or_else(|| RegistryError::not_found::<T>(key.into()))
    }

    #[inline]
    pub fn get<Q>(&self, key: &Q) -> Option<&T::Value>
    where
        T::Key: Borrow<Q>,
        Q: Eq + Hash + ?Sized
    {
        self.handle(key).map(|handle| &self[handle])
    }

    #[inline]
    pub fn get_or_err<'a, Q>(
        &self,
        key: &'a Q
    ) -> Result<&T::Value, RegistryError<T::Key>>
    where
        T::Key: Borrow<Q> + From<&'a Q>,
        Q: Eq + Hash + ?Sized
    {
        self.handle_or_err(key).map(|handle| &self[handle])
    }
}

impl<T: RegistryTag> Index<Handle<T>> for Registry<T> {
    type Output = T::Value;

    #[inline]
    fn index(&self, handle: Handle<T>) -> &Self::Output { &self.entries[handle.index] }
}

impl<T: RegistryTag> IndexMut<Handle<T>> for Registry<T> {
    #[inline]
    fn index_mut(&mut self, handle: Handle<T>) -> &mut Self::Output {
        &mut self.entries[handle.index]
    }
}

impl<T: RegistryTag> fmt::Debug for Registry<T>
where
    T::Key: fmt::Debug,
    T::Value: fmt::Debug
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Registry")
            .field("lookup", &self.lookup)
            .field("entries", &self.entries)
            .finish()
    }
}


pub struct Handle<T: RegistryTag> {
    index: usize,
    _phantom: PhantomData<fn() -> T>
}

impl<T: RegistryTag> Clone for Handle<T> {
    #[inline]
    fn clone(&self) -> Self { *self }
}

impl<T: RegistryTag> Copy for Handle<T> {}

impl<T: RegistryTag> PartialEq for Handle<T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool { self.index == other.index }
}

impl<T: RegistryTag> Eq for Handle<T> {}

impl<T: RegistryTag> Hash for Handle<T> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) { self.index.hash(state); }
}


impl<T: RegistryTag> Handle<T> {
    #[inline]
    #[must_use]
    fn from_index(index: usize) -> Self {
        Self {
            index,
            _phantom: PhantomData
        }
    }
}

impl<T: RegistryTag> fmt::Debug for Handle<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Handle").field(&self.index).finish()
    }
}


#[derive(Error, Debug)]
pub enum RegistryError<K> {
    #[error("Entry `{key:?}` not found in registry `{registry}`")]
    NotFound { registry: &'static str, key: K }
}

impl<K> RegistryError<K> {
    pub fn not_found<T: RegistryTag>(key: K) -> Self {
        Self::NotFound {
            registry: T::NAME,
            key
        }
    }
}


pub trait RegistryTag: Sized + 'static {
    const NAME: &str;
    type Key: Eq + Hash;
    type Value;
}


#[macro_export]
macro_rules! define_registry {
    ($visibility:vis $tag:ident<$k:ty, $v:ty>) => {
        $visibility enum $tag {}
        impl $crate::collections::RegistryTag for $tag {
            const NAME: &str = stringify!($tag);
            type Key = $k;
            type Value = $v;
        }
    };
}


pub trait HasRegistry<T: RegistryTag> {
    fn get_registry(&self) -> &Registry<T>;
    fn get_registry_mut(&mut self) -> &mut Registry<T>;
}

#[macro_export]
macro_rules! mark_as_multiregistry {
    (
        $multiregistry:ty { $($tag:ty => self.$field:ident),+ }
    ) => {
        $(
            impl $crate::collections::HasRegistry<$tag> for $multiregistry
            {
                #[inline]
                fn get_registry(&self) -> &$crate::collections::Registry<$tag> {
                    &self.$field
                }

                #[inline]
                fn get_registry_mut(&mut self) -> &mut $crate::collections::Registry<$tag> {
                    &mut self.$field
                }
            }
        )+
    };
}


#[macro_export]
macro_rules! impl_multiregistry_index {
    ($multiregistry:ty) => {
        impl<T: $crate::collections::RegistryTag>
            std::ops::Index<$crate::collections::Handle<T>> for $multiregistry
        where Self: $crate::collections::HasRegistry<T>
        {
            type Output = T::Value;

            #[inline]
            fn index(&self, handle: $crate::collections::Handle<T>) -> &Self::Output {
                &$crate::collections::HasRegistry::<T>::get_registry(self)[handle]
            }
        }
    };
}

#[macro_export]
macro_rules! impl_multiregistry_index_mut {
    ($multiregistry:ty) => {
        impl<T: $crate::collections::RegistryTag>
            std::ops::IndexMut<$crate::collections::Handle<T>> for $multiregistry
        where Self: $crate::collections::HasRegistry<T>
        {
            #[inline]
            fn index_mut(
                &mut self,
                handle: $crate::collections::Handle<T>
            ) -> &mut Self::Output {
                &mut $crate::collections::HasRegistry::<T>::get_registry_mut(self)[handle]
            }
        }
    };
}
