use bytemuck::{Pod, Zeroable};

use starflow_math::{
    traits::vector::Vector,
    vector::{Vec3, Vec3USize, Vec4}
};
use starflow_voxel::{
    Chunk, ChunkHeader, ChunkIndex, ChunkKind, ChunkPos, LodLevel, MapIndex, Voxel,
    VoxelWorld, WorldChunkPos
};
use starflow_window::WindowEvents;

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
    pub world_min: Vec3,
    pub base_voxel_size: Vec3
}

impl Default for VoxelWorldParams {
    fn default() -> Self {
        Self {
            world_min: Vec3::ZERO,
            base_voxel_size: Vec3::ONE
        }
    }
}


#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Debug, Pod, Zeroable)]
pub struct ExtractedVoxelWorldParams {
    pub world_min: Vec4,
    pub base_voxel_size: Vec4
}

impl IntoExtracted for VoxelWorldParams {
    type Extracted = ExtractedVoxelWorldParams;

    fn extract(&self) -> Self::Extracted {
        Self::Extracted {
            world_min: self.world_min.extend(1.0),
            base_voxel_size: self.base_voxel_size.extend(1.0)
        }
    }
}


pub fn gen_demo_world(voxels: &mut VoxelWorld) {
    use std::f32::consts::PI;

    let world_size = WorldChunkPos::SIZE;

    for z in 0..VoxelWorld::MAP_SIZE {
        for y in 0..VoxelWorld::MAP_SIZE {
            for x in 0..VoxelWorld::MAP_SIZE {
                let chunk_pos = ChunkPos::new_unchecked(Vec3USize::new(x, y, z));

                let mut chunk = Chunk {
                    occupancy: Default::default(),
                    voxels: [Voxel::AIR; VoxelWorld::CHUNK_VOXEL_COUNT]
                };

                for vz in 0..VoxelWorld::CHUNK_SIZE {
                    for vy in 0..VoxelWorld::CHUNK_SIZE {
                        for vx in 0..VoxelWorld::CHUNK_SIZE {
                            let wx = x * VoxelWorld::CHUNK_SIZE + vx;
                            let wy = y * VoxelWorld::CHUNK_SIZE + vy;
                            let wz = z * VoxelWorld::CHUNK_SIZE + vz;

                            // Heightmap in voxel coordinates.
                            let fx = wx as f32 / world_size as f32;
                            let fz = wz as f32 / world_size as f32;

                            let height = 12.0
                                + (fx * PI * 4.0).sin() * 5.0
                                + (fz * PI * 3.0).cos() * 4.0
                                + ((fx + fz) * PI * 6.0).sin() * 2.0;

                            if (wy as f32) <= height {
                                let index = vx
                                    | (vy << VoxelWorld::CHUNK_SHIFT)
                                    | (vz << (VoxelWorld::CHUNK_SHIFT * 2));

                                chunk.occupancy.set(index, true);

                                chunk.voxels[index] = if (wy as f32) > height - 2.0 {
                                    Voxel(2) // Grass
                                }
                                else if (wy as f32) > height - 5.0 {
                                    Voxel(3) // Dirt
                                }
                                else {
                                    Voxel(1) // Stone
                                };
                            }
                        }
                    }
                }

                if chunk.classify() == ChunkKind::Empty {
                    continue;
                }


                voxels
                    .set_chunk(LodLevel::L0, MapIndex::from(chunk_pos), chunk)
                    .expect("Chunk pool overflow");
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
