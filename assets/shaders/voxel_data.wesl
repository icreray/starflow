// -- Voxel configuartion --

override LOD_COUNT: u32 = 4;

// Chunk dimensions: 8*8*8 voxels
override CHUNK_SHIFT: u32 = 3;
override CHUNK_SIZE: u32 = (1u << CHUNK_SHIFT);
override CHUNK_MASK: u32 = (CHUNK_SIZE - 1u);
override CHUNK_VOXEL_COUNT: u32 = (1u << (CHUNK_SHIFT * 3u));

override CHUNK_OCCUPANCY_DWORDS: u32 = CHUNK_VOXEL_COUNT >> 5u;
override CHUNK_VOXEL_DWORDS: u32 = CHUNK_VOXEL_COUNT >> 1u;

// Brickmap dimensions per LOD: 16*16*16 chunks:
override MAP_SHIFT: u32 = 4u;
override MAP_SIZE: u32 = (1u << MAP_SHIFT);
override MAP_MASK: u32 = (MAP_SIZE - 1u);
override MAP_CHUNK_COUNT: u32 = (1u << (MAP_SHIFT * 3u));


// -- Chunk headers --

override EMPTY_FLAG: u32 = 1u << 31u;
override UNIFORM_FLAG: u32 = 1u << 30u;
override PAYLOAD_MASK: u32 = (1u << 30u) - 1u;
override MISSING_HEADER: u32 = PAYLOAD_MASK;

override KIND_MISSING: u32 = 0u;
override KIND_EMPTY: u32 = 1u;
override KIND_UNIFORM: u32 = 2u;
override KIND_MIXED: u32 = 3u;


// -- Data structures --

struct WorldParams {
    origin: vec4f,
    base_voxel_size: vec4f,
}

struct ChunkMap {
    per_lod: array<u32, 4096> // MAP_CHUNK_COUNT
}

struct ChunkOccupancy {
    packed: array<u32, 16> // (CHUNK_VOXEL_COUNT / (8 * 32))
}

struct ChunkVoxels {
    packed: array<u32, 256> // CHUNK_VOXEL_COUNT / 2 
}

struct ChunkRef {
    kind: u32,
    id: u32,
    lod: u32,
    page: vec3i
}


// -- Bindings --

@group(0) @binding(0)
var<uniform> world: WorldParams;

@group(0) @binding(1)
var<storage, read> map: array<ChunkMap, 4>; // LOD_COUNT

@group(0) @binding(2)
var<storage, read> occupancy: array<ChunkOccupancy>;

@group(0) @binding(3)
var<storage, read> voxels: array<ChunkVoxels>;


// -- Indexing --

fn map_index(chunk_pos: vec3u) -> u32 {
    return chunk_pos.x
        | (chunk_pos.y << MAP_SHIFT)
        | (chunk_pos.z << (MAP_SHIFT * 2));
}

fn voxel_index(voxel_pos: vec3u) -> u32 {
    return voxel_pos.x
        | (voxel_pos.y << CHUNK_SHIFT)
        | (voxel_pos.z << (CHUNK_SHIFT * 2));
}


// -- Voxel access --

fn is_voxel_occupied(chunk_id: u32, voxel_id: u32) -> bool {
    let packed = occupancy[chunk_id].packed[voxel_id >> 5u]; // get "voxel_id / 32" dword
    return (packed & (1u << (voxel_id & 31u))) != 0; // check "voxel_id % 32" bit
}

fn get_voxel(chunk_id: u32, voxel_id: u32) -> u32 {
    let packed = voxels[chunk_id].packed[voxel_id >> 1u]; // One dword contains 2-voxels
    return (packed >> ((voxel_id & 1u) * 16u)) & 0xffffu; // Unpack voxel
}

fn load_voxel(chunk_id: u32, cell: vec3i) -> u32 {
    let voxel_id = voxel_index(vec3u(cell));
    if (is_voxel_occupied(chunk_id, voxel_id)) {
        return get_voxel(chunk_id, voxel_id);
    }
    return 0u;
}


// -- LOD lookup --

fn find_chunk(base_page: vec3i) -> ChunkRef {
    for (var lod = 0u; lod < 4u; lod++) {
        let page = (base_page >> vec3u(lod)) + vec3i(i32(MAP_SIZE / 2));

        if (any(page < vec3i(0)) ||
            any(page >= vec3i(16))) {
            continue;
        }
        let p = vec3u(page);

        let map_index = map_index(p);
        let header = map[lod].per_lod[map_index];

        if (header == MISSING_HEADER) {
            continue;
        }

        var kind: u32;
        if ((header & EMPTY_FLAG) != 0u) {
            kind = KIND_EMPTY;
        }
        else if ((header & UNIFORM_FLAG) != 0u) {
            kind = KIND_UNIFORM;
        }
        else {
            kind = KIND_MIXED;
        }

        return ChunkRef(
            kind,
            header & PAYLOAD_MASK,
            lod,
            page
        );
    }

    return ChunkRef(KIND_MISSING, 0u, 0u, vec3i(0));
}
