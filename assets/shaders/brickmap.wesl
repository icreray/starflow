const BRICK_SIZE = 8u;
const BRICK_VOXELS = 512u;
const CLIP_SIZE = 32u;
const EMPTY_BRICK = 0xffffffffu;

fn brick_map_index(p: vec3u) -> u32 {
    return (p.z * CLIP_SIZE + p.y) * CLIP_SIZE + p.x;
}

fn voxel_index(p: vec3u) -> u32 {
    return (p.z * BRICK_SIZE + p.y) * BRICK_SIZE + p.x;
}