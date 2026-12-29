use bytemuck::{Pod, Zeroable};

use starflow_math::vector::{Vec3, Vec3USize, Vec4};
use starflow_voxel::{
    Chunk, ChunkHeader, ChunkIndex, ChunkPos, LodLevel, MapIndex, Voxel, VoxelWorld
};
use starflow_window::WindowEvents;
use strum::IntoEnumIterator;

use crate::{
    camera::Camera,
    render::{IntoExtracted, RenderState}
};


#[derive(Default)]
pub struct World {
    pub camera: Camera,
    pub voxels: VoxelWorld,
    pub voxels_params: VoxelWorldParams
}

impl World {
    pub fn update(&mut self, events: &WindowEvents) {
        if let Some(event) = &events.resized {
            let aspect = event.new_size.width as f32 / event.new_size.height as f32;
            self.camera.proj.aspect = aspect;
        }
    }

    pub fn extract(&self, state: &mut RenderState) {
        state.camera = self.camera.extract();
        state.voxel_world_params = self.voxels_params.extract();
        extract_voxels(&self.voxels, &mut state.voxels);
    }
}


#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VoxelWorldParams {
    pub origin: Vec3,
    pub base_voxel_size: Vec3
}

impl Default for VoxelWorldParams {
    fn default() -> Self {
        Self {
            origin: Vec3::ZERO,
            base_voxel_size: Vec3::ONE
        }
    }
}


#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Debug, Pod, Zeroable)]
pub struct ExtractedVoxelWorldParams {
    pub origin: Vec4,
    pub base_voxel_size: Vec4
}

impl IntoExtracted for VoxelWorldParams {
    type Extracted = ExtractedVoxelWorldParams;

    fn extract(&self) -> Self::Extracted {
        Self::Extracted {
            origin: self.origin.extend(1.0),
            base_voxel_size: self.base_voxel_size.extend(1.0)
        }
    }
}


const MAT_STONE: Voxel = Voxel(1);
const MAT_DIRT: Voxel = Voxel(2);
const MAT_GRASS: Voxel = Voxel(3);
const MAT_SNOW: Voxel = Voxel(4);

fn gaussian(x: f32, z: f32, cx: f32, cz: f32, radius: f32) -> f32 {
    let dx = (x - cx) / radius;
    let dz = (z - cz) / radius;

    (-0.5 * (dx * dx + dz * dz)).exp()
}

fn terrain_height(x: f32, z: f32) -> f32 {
    let rolling =
        6.0 * (x * 0.035).sin() * (z * 0.030).cos() + 3.0 * ((x + z) * 0.060).sin();

    let lod0 = 42.0 * gaussian(x, z, 0.0, 0.0, 38.0);
    let lod1 = 48.0 * gaussian(x, z, 96.0, -32.0, 25.0);
    let lod2 = 64.0 * gaussian(x, z, -195.0, 165.0, 42.0);
    let lod3 = 88.0 * gaussian(x, z, 380.0, -335.0, 62.0);

    -28.0 + rolling + lod0 + lod1 + lod2 + lod3
}

fn terrain_material(y: f32, height: f32, voxel_size: f32) -> Voxel {
    if y > height {
        return Voxel::AIR;
    }

    if height > 35.0 && y > height - voxel_size * 2.0 {
        return MAT_SNOW;
    }

    if y > height - voxel_size * 1.5 {
        return MAT_GRASS;
    }

    if y > height - voxel_size * 6.0 {
        return MAT_DIRT;
    }

    MAT_STONE
}

fn generate_terrain_chunk(lod: LodLevel, pos: ChunkPos) -> Chunk {
    let scale = lod.scale() as i32;
    let chunk_size = VoxelWorld::CHUNK_SIZE as i32;
    let half_map = (VoxelWorld::MAP_SIZE / 2) as i32;

    let span = chunk_size * scale;

    // World-space chunk origin, in base-voxel units.
    let origin = [
        (pos.x as i32 - half_map) * span,
        (pos.y as i32 - half_map) * span,
        (pos.z as i32 - half_map) * span
    ];

    let mut chunk = Chunk::new_air();

    for z in 0..VoxelWorld::CHUNK_SIZE {
        let wz = origin[2] + z as i32 * scale + scale / 2;

        for x in 0..VoxelWorld::CHUNK_SIZE {
            let wx = origin[0] + x as i32 * scale + scale / 2;

            // Height only depends on X/Z, so calculate once per column.
            let height = terrain_height(wx as f32, wz as f32);

            for y in 0..VoxelWorld::CHUNK_SIZE {
                let wy = origin[1] + y as i32 * scale + scale / 2;

                let material = terrain_material(wy as f32, height, scale as f32);

                if !material.is_air() {
                    chunk.set_voxel(x, y, z, material);
                }
            }
        }
    }

    chunk
}

pub fn gen_demo_world(voxels: &mut VoxelWorld) {
    for lod in LodLevel::iter() {
        for z in 0..VoxelWorld::MAP_SIZE {
            for y in 0..VoxelWorld::MAP_SIZE {
                for x in 0..VoxelWorld::MAP_SIZE {
                    let pos = ChunkPos::new_unchecked(Vec3USize::new(x, y, z));
                    let chunk = generate_terrain_chunk(lod, pos);
                    let _ = voxels.set_chunk(lod, pos, chunk);
                }
            }
        }
    }
}


#[derive(Default, Clone, Debug)]
pub struct ExtractedVoxelWorld {
    pub dirty_headers: Vec<(LodLevel, MapIndex, ChunkHeader)>,
    pub dirty_chunks: Vec<(ChunkIndex, Chunk)>
}

pub fn extract_voxels(voxels: &VoxelWorld, extracted: &mut ExtractedVoxelWorld) {
    extracted.dirty_headers = voxels.dirty_headers().collect();
    extracted.dirty_chunks = voxels.dirty_chunks().collect();
}
