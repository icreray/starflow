use starflow_math::vector::{Vec3I, vec3i};

pub const CLIP_DIM: usize = 32;
pub const BRICK_SIZE: usize = 8;

pub const VOXELS_PER_BRICK: usize = 512;
pub const PAGE_ENTRIES: usize = 32 * 32 * 32;

pub const MAX_BRICKS: usize = 4096;

const EMPTY_BRICK: u32 = u32::MAX;
const WORLD_SIZE: i32 = (CLIP_DIM * BRICK_SIZE) as i32;

pub struct VoxelWorld {
    origin: Vec3I,
    page_table: Vec<u32>,
    brick_pool: Vec<u32>,
    revision: u64
}

impl Default for VoxelWorld {
    fn default() -> Self { Self::with_origin(vec3i(-128, -128, -128)) }
}

impl VoxelWorld {
    pub fn with_origin(origin: Vec3I) -> Self {
        Self {
            origin,
            page_table: vec![EMPTY_BRICK; PAGE_ENTRIES],
            brick_pool: Vec::new(),
            revision: 0
        }
    }

    fn index(p: [usize; 3], dim: usize) -> usize { (p[2] * dim + p[1]) * dim + p[0] }

    pub fn set_voxel(&mut self, world_pos: Vec3I, material: u32) -> bool {
        let p = [
            world_pos[0] - self.origin[0],
            world_pos[1] - self.origin[1],
            world_pos[2] - self.origin[2]
        ];

        // Outside the clipmap.
        if p.iter().any(|v| *v < 0 || *v >= WORLD_SIZE) {
            return false;
        }

        let p = [p[0] as usize, p[1] as usize, p[2] as usize];

        let brick = [p[0] / BRICK_SIZE, p[1] / BRICK_SIZE, p[2] / BRICK_SIZE];
        let local = [p[0] % BRICK_SIZE, p[1] % BRICK_SIZE, p[2] % BRICK_SIZE];
        let page_index = Self::index(brick, CLIP_DIM);
        let mut brick_id = self.page_table[page_index];

        // Allocate physical brick on first non-empty voxel.
        if brick_id == EMPTY_BRICK {
            if material == 0 {
                return true;
            }

            let next_id = self.brick_pool.len() / VOXELS_PER_BRICK;
            if next_id >= MAX_BRICKS {
                return false;
            }

            brick_id = next_id as u32;
            self.brick_pool.resize((next_id + 1) * VOXELS_PER_BRICK, 0);
            self.page_table[page_index] = brick_id;
        }

        let voxel_index = Self::index(local, BRICK_SIZE);
        let address = brick_id as usize * VOXELS_PER_BRICK + voxel_index;
        self.brick_pool[address] = material;
        self.revision += 1;
        true
    }

    pub fn origin(&self) -> Vec3I { self.origin }

    pub fn page_table(&self) -> &[u32] { &self.page_table }

    pub fn brick_pool(&self) -> &[u32] { &self.brick_pool }

    pub fn revision(&self) -> u64 { self.revision }
}


pub fn gen_demo_world(world: &mut VoxelWorld) {
    // Ground.
    for z in -40..40 {
        for x in -40..40 {
            assert!(world.set_voxel(vec3i(x, -8, z), 1));
        }
    }

    // A block in front of the camera.
    for z in -20..-12 {
        for y in -7..2 {
            for x in -4..4 {
                assert!(world.set_voxel(vec3i(x, y, z), 2));
            }
        }
    }
}
