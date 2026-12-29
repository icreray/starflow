use bitvec::BitArr;

use derive_more::Deref;
use strum::{EnumCount, EnumIter, IntoEnumIterator};
use thiserror::Error;

use starflow_math::{
    traits::vector::Vector,
    vector::{Vec3I, Vec3USize}
};
use starflow_utils::default;


pub struct VoxelWorld {
    map: ChunkMap,

    chunk_pool: Vec<Chunk>,
    free_chunks: Vec<ChunkIndex>,

    dirty_headers: Vec<(LodLevel, MapIndex)>,
    dirty_chunks: Vec<ChunkIndex>
}

impl Default for VoxelWorld {
    fn default() -> Self {
        Self {
            map: [[default(); Self::MAP_CHUNK_COUNT]; LodLevel::COUNT],
            chunk_pool: default(),
            free_chunks: default(),
            dirty_headers: init_dirty_headers(),
            dirty_chunks: default()
        }
    }
}

fn init_dirty_headers() -> Vec<(LodLevel, MapIndex)> {
    LodLevel::iter()
        .flat_map(|lod| {
            (0..VoxelWorld::MAP_CHUNK_COUNT).map(move |i| (lod, MapIndex(i as u32)))
        })
        .collect()
}

pub type ChunkMap = [[ChunkHeader; VoxelWorld::MAP_CHUNK_COUNT]; LodLevel::COUNT];

impl VoxelWorld {
    // Chunk dimensions: 8*8*8 voxels
    pub const CHUNK_SHIFT: usize = 3;
    pub const CHUNK_SIZE: usize = (1 << Self::CHUNK_SHIFT);
    pub const CHUNK_MASK: usize = (Self::CHUNK_SIZE - 1);
    pub const CHUNK_VOXEL_COUNT: usize = (1 << (Self::CHUNK_SHIFT * 3));

    // Brickmap dimensions per LOD: 16*16*16 chunks:
    pub const MAP_SHIFT: usize = 4;
    pub const MAP_SIZE: usize = (1 << Self::MAP_SHIFT);
    pub const MAP_MASK: usize = (Self::MAP_SIZE - 1);
    pub const MAP_CHUNK_COUNT: usize = (1 << (Self::MAP_SHIFT * 3));
}

impl VoxelWorld {
    #[inline]
    pub fn chunk_header(&self, lod: LodLevel, index: impl Into<MapIndex>) -> ChunkHeader {
        self.map[lod as usize][*index.into() as usize]
    }

    #[inline]
    pub fn set_empty(&mut self, lod: LodLevel, index: impl Into<MapIndex>) {
        self.set_header(lod, index.into(), ChunkHeader::empty());
    }

    #[inline]
    pub fn set_missing(&mut self, lod: LodLevel, index: impl Into<MapIndex>) {
        self.set_header(lod, index.into(), ChunkHeader::missing());
    }

    #[inline]
    pub fn set_uniform(
        &mut self,
        lod: LodLevel,
        index: impl Into<MapIndex>,
        voxel: Voxel
    ) {
        self.set_header(lod, index.into(), ChunkHeader::uniform(voxel));
    }

    pub fn resolve_chunk(&self, world_pos: WorldChunkPos) -> Option<ResolvedChunk> {
        for lod in LodLevel::iter() {
            let Some(pos) = world_pos.at_lod(lod)
            else {
                continue;
            };

            let index: MapIndex = pos.into();
            let header = self.map[lod as usize][*index as usize];
            let kind = header.decode();

            match kind {
                ChunkKind::Missing => continue,
                kind => return Some(ResolvedChunk { lod, index, kind })
            }
        }
        None
    }

    pub fn set_chunk(
        &mut self,
        lod: LodLevel,
        index: impl Into<MapIndex>,
        chunk: Chunk
    ) -> Result<(), ChunkError> {
        let index = index.into();
        let old_header = self.chunk_header(lod, index);

        let new_header = match chunk.classify() {
            ChunkKind::Empty => {
                self.release_old_chunk(old_header);
                ChunkHeader::empty()
            }
            ChunkKind::Uniform(voxel) => {
                self.release_old_chunk(old_header);
                ChunkHeader::uniform(voxel)
            }
            ChunkKind::Mixed(_) => {
                let index = match old_header.decode() {
                    ChunkKind::Mixed(index) => {
                        self.chunk_pool[index.0 as usize] = chunk;
                        self.dirty_chunks.push(index);
                        index
                    }
                    _ => self.alloc_chunk(chunk).ok_or(ChunkError::PoolOverflow)?
                };
                ChunkHeader::mixed(index)
            }
            ChunkKind::Missing => unreachable!()
        };
        self.map[lod as usize][*index as usize] = new_header;
        self.dirty_headers.push((lod, index));
        Ok(())
    }

    fn set_header(&mut self, lod: LodLevel, index: MapIndex, header: ChunkHeader) {
        let old = self.map[lod as usize][*index as usize];
        if old != header {
            self.release_old_chunk(old);
            self.map[lod as usize][*index as usize] = header;
            self.dirty_headers.push((lod, index));
        }
    }

    fn alloc_chunk(&mut self, chunk: Chunk) -> Option<ChunkIndex> {
        let index = if let Some(index) = self.free_chunks.pop() {
            self.chunk_pool[index.0 as usize] = chunk;
            index
        }
        else {
            let index = ChunkIndex::try_new(self.chunk_pool.len() as u32)?;
            self.chunk_pool.push(chunk);
            index
        };
        self.dirty_chunks.push(index);
        Some(index)
    }

    fn release_old_chunk(&mut self, header: ChunkHeader) {
        if let ChunkKind::Mixed(index) = header.decode() {
            self.free_chunks.push(index);
        }
    }

    pub fn dirty_headers(
        &self
    ) -> impl Iterator<Item = (LodLevel, MapIndex, ChunkHeader)> {
        self.dirty_headers
            .iter()
            .copied()
            .map(|(lod, index)| (lod, index, self.chunk_header(lod, index)))
    }

    pub fn dirty_chunks(&self) -> impl Iterator<Item = (ChunkIndex, Chunk)> {
        self.dirty_chunks
            .iter()
            .map(|&index| (index, self.chunk_pool[*index as usize]))
    }

    pub fn reset_dirty(&mut self) {
        self.dirty_headers.clear();
        self.dirty_chunks.clear()
    }

    pub fn chunk_mut(&mut self, idx: ChunkIndex) -> &mut Chunk {
        &mut self.chunk_pool[*idx as usize]
    }
}

#[derive(Error, Debug)]
pub enum ChunkError {
    #[error("chunk pool exausted")]
    PoolOverflow
}


#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bytemuck", derive(bytemuck::NoUninit))]
pub struct ChunkHeader(u32);

impl Default for ChunkHeader {
    fn default() -> Self { Self::missing() }
}

impl ChunkHeader {
    const EMPTY_FLAG: u32 = 1 << 31;
    const UNIFORM_FLAG: u32 = 1 << 30;
    const PAYLOAD_MASK: u32 = (1 << 30) - 1;
    const MAX_INDEX: usize = Self::PAYLOAD_MASK as usize - 1;

    #[inline]
    pub const fn missing() -> Self { Self(Self::PAYLOAD_MASK) }

    #[inline]
    pub const fn empty() -> Self { Self(Self::EMPTY_FLAG) }

    #[inline]
    pub const fn uniform(voxel: Voxel) -> Self {
        Self(Self::UNIFORM_FLAG | (voxel.0 as u32))
    }

    #[inline]
    pub const fn mixed(index: ChunkIndex) -> Self { Self(index.0) }

    #[inline]
    pub const fn to_bits(self) -> u32 { self.0 }

    #[inline]
    pub const fn is_missing(self) -> bool { self.0 == Self::PAYLOAD_MASK }

    #[inline]
    pub const fn is_empty(self) -> bool { (self.0 & Self::EMPTY_FLAG) != 0 }

    #[inline]
    pub const fn is_uniform(self) -> bool { (self.0 & Self::UNIFORM_FLAG) != 0 }

    #[inline]
    pub const fn decode(self) -> ChunkKind {
        if self.is_missing() {
            ChunkKind::Missing
        }
        else if self.is_empty() {
            ChunkKind::Empty
        }
        else if self.is_uniform() {
            ChunkKind::Uniform(Voxel((self.0 & Self::PAYLOAD_MASK) as u16))
        }
        else {
            ChunkKind::Mixed(ChunkIndex::new_trunscated(self.0))
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkKind {
    Missing,
    Empty,
    Uniform(Voxel),
    Mixed(ChunkIndex)
}


#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Chunk {
    pub occupancy: BitArr!(for VoxelWorld::CHUNK_VOXEL_COUNT),
    pub voxels: [Voxel; VoxelWorld::CHUNK_VOXEL_COUNT]
}

impl Chunk {
    pub fn classify(&self) -> ChunkKind {
        if self.occupancy.as_raw_slice().iter().all(|&word| word == 0) {
            return ChunkKind::Empty;
        }
        if self
            .occupancy
            .as_raw_slice()
            .iter()
            .all(|&word| word == usize::MAX)
        {
            let first = self.voxels[0];
            if self.voxels.iter().all(|&voxel| voxel == first) {
                return ChunkKind::Uniform(first);
            }
        }
        ChunkKind::Mixed(ChunkIndex::INVALID)
    }
}


// Valid chunk position within map bounds
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deref)]
pub struct ChunkPos(Vec3USize);

impl ChunkPos {
    pub fn try_new(pos: Vec3USize) -> Option<Self> {
        if pos.cmplt(Vector::splat(VoxelWorld::MAP_SIZE)).all() {
            return Some(Self(pos));
        }
        None
    }

    pub fn new_unchecked(pos: Vec3USize) -> Self {
        debug_assert!(pos.cmplt(Vector::splat(VoxelWorld::MAP_SIZE)).all());
        Self(pos)
    }
}


// Valid map index
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deref)]
pub struct MapIndex(u32);

impl From<ChunkPos> for MapIndex {
    fn from(pos: ChunkPos) -> Self {
        let index = pos.x
            | (pos.y << (VoxelWorld::MAP_SHIFT))
            | (pos.z << (VoxelWorld::MAP_SHIFT * 2));
        Self(index as u32)
    }
}

impl From<MapIndex> for usize {
    fn from(value: MapIndex) -> Self { value.0 as usize }
}


// Chunk index in the chunk pool
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deref)]
pub struct ChunkIndex(u32);

impl ChunkIndex {
    pub const INVALID: Self = ChunkIndex(ChunkHeader::PAYLOAD_MASK);

    pub const fn is_valid(self) -> bool { self.0 < ChunkHeader::PAYLOAD_MASK }

    pub const fn try_new(index: u32) -> Option<Self> {
        if index <= ChunkHeader::MAX_INDEX as u32 {
            Some(Self(index))
        }
        else {
            None
        }
    }

    pub const fn new_trunscated(index: u32) -> Self {
        Self(index & ChunkHeader::PAYLOAD_MASK)
    }
}

impl From<ChunkIndex> for usize {
    fn from(value: ChunkIndex) -> Self { value.0 as usize }
}


#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "bytemuck", derive(bytemuck::Pod, bytemuck::Zeroable))]
pub struct Voxel(pub u16);


impl Voxel {
    pub const AIR: Self = Self(0);

    #[inline]
    pub const fn is_air(self) -> bool { self.0 == 0 }
}

// World-space voxel coords
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deref)]
pub struct WorldChunkPos(Vec3I);

impl WorldChunkPos {
    pub const SIZE: usize = VoxelWorld::MAP_SIZE << (LodLevel::COUNT - 1);
    pub const HALF_SIZE: usize = Self::SIZE / 2;

    pub fn try_new(pos: Vec3I) -> Option<Self> {
        let half = Vec3I::splat(Self::HALF_SIZE as i32);
        // TODO: aabb.contains
        if pos.cmpge(-half).all() && pos.cmplt(half).all() {
            Some(Self(pos))
        }
        else {
            None
        }
    }

    pub fn at_lod(self, lod: LodLevel) -> Option<ChunkPos> {
        let size = Vec3I::splat(VoxelWorld::MAP_SIZE as i32);
        let half = Vec3I::splat(VoxelWorld::MAP_SIZE as i32 / 2);

        let local = (self.0 >> lod as u32) + half;
        // TODO: aabb.contains
        if local.cmplt(Vec3I::ZERO).any() || local.cmpge(size).any() {
            return None;
        }

        Some(ChunkPos::new_unchecked(local.as_usizevec3()))
    }
}


#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, EnumCount, EnumIter)]
pub enum LodLevel {
    L0 = 0,
    L1 = 1,
    L2 = 2,
    L3 = 3
}

impl LodLevel {
    pub fn scale(self) -> usize { 1 << (self as usize) }
}


pub struct ResolvedChunk {
    pub lod: LodLevel,
    pub index: MapIndex,
    pub kind: ChunkKind
}


use bitvec::bitarr;

impl Chunk {
    pub fn new_air() -> Self {
        Self {
            occupancy: bitarr![0; VoxelWorld::CHUNK_VOXEL_COUNT],
            voxels: [Voxel::AIR; VoxelWorld::CHUNK_VOXEL_COUNT]
        }
    }

    pub fn filled(voxel: Voxel) -> Self {
        Self {
            occupancy: bitarr![1; VoxelWorld::CHUNK_VOXEL_COUNT],
            voxels: [voxel; VoxelWorld::CHUNK_VOXEL_COUNT]
        }
    }

    #[inline]
    pub fn set_voxel(&mut self, x: usize, y: usize, z: usize, voxel: Voxel) {
        let index =
            x | (y << VoxelWorld::CHUNK_SHIFT) | (z << (VoxelWorld::CHUNK_SHIFT * 2));

        self.voxels[index] = voxel;
        self.occupancy.set(index, !voxel.is_air());
    }
}
