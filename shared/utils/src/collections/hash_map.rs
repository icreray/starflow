use derive_more::{Deref, DerefMut};
pub use foldhash::fast::{FixedState, FoldHasher as DefaultHasher};
pub use hashbrown::HashMap;

use std::hash::BuildHasher;

use crate::default;


// TODO: Implement collection traits
/// Fast determenistic hash map
#[repr(transparent)]
#[derive(Clone, Deref, DerefMut, Debug)]
pub struct FixedHashMap<K, V>(HashMap<K, V, FixedHasher>);

impl<K, V> Default for FixedHashMap<K, V> {
    #[inline]
    fn default() -> Self { Self(HashMap::with_hasher(FixedHasher)) }
}

impl<K, V> FixedHashMap<K, V> {
    #[inline]
    #[must_use]
    pub fn new() -> Self { default() }

    #[inline]
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self(HashMap::with_capacity_and_hasher(capacity, FixedHasher))
    }

    #[inline]
    #[must_use]
    pub fn into_inner(self) -> HashMap<K, V, FixedHasher> { self.0 }
}

impl<K, V> PartialEq for FixedHashMap<K, V>
where HashMap<K, V, FixedHasher>: PartialEq
{
    #[inline]
    fn eq(&self, other: &Self) -> bool { self.0 == other.0 }
}

impl<K, V> Eq for FixedHashMap<K, V> where HashMap<K, V, FixedHasher>: Eq {}


#[derive(Clone, Copy, Default, Debug)]
pub struct FixedHasher;
impl BuildHasher for FixedHasher {
    type Hasher = DefaultHasher<'static>;

    fn build_hasher(&self) -> Self::Hasher { FIXED_HASHER.build_hasher() }
}

const FIXED_HASHER: FixedState = FixedState::with_seed(
    0b1001010111101110000001001100010000000011001001101011001001111000
);
