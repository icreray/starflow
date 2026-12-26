import package::ray::{Ray, ray_from_camera};


override WG_X: u32 = 8;
override WG_Y: u32 = 8;

const CLIP_DIM: i32 = 32;
const BRICK_SIZE: i32 = 8;

const BRICK_WORLD_SIZE: f32 = 8.0;
const CLIP_WORLD_SIZE: f32 = 256.0;

const VOXELS_PER_BRICK: u32 = 512u;
const EMPTY_BRICK: u32 = 0xffffffffu;

const INF: f32 = 1e30;
const EPS: f32 = 1e-4;


struct Camera {
    view_proj: mat4x4f,
    inv_view_proj: mat4x4f,
    position: vec3f
}

struct ClipParams {
    origin: vec4i,
}

struct Dda {
    cell: vec3i,
    step: vec3i,
    next_t: vec3f,
    delta_t: vec3f,
}

struct DdaAdvance {
    state: Dda,
    t: f32,
    normal: vec3f,
}

struct Hit {
    found: bool,
    t: f32,
    normal: vec3f,
    color: vec3f,
    voxel_coord: vec3i
}

const HIT_MISS = Hit(false, 0., vec3f(0.), vec3f(0.), vec3i(0));


@group(0) @binding(0)
var<uniform> camera: Camera;

@group(1) @binding(0)
var output_texture: texture_storage_2d<rgba16float, write>;

@group(2) @binding(0)
var<storage, read> brick_map: array<u32>;

@group(2) @binding(1)
var<storage, read> brick_pool: array<u32>;

@group(2) @binding(2)
var<uniform> clip: ClipParams;


fn axis_range(
    o: f32,
    d: f32,
    lo: f32,
    hi: f32
) -> vec2f {
    if (abs(d) < 1e-8) {
        if (o < lo || o > hi) {
            return vec2f(INF, -INF);
        }
        return vec2f(-INF, INF);
    }
    let a = (lo - o) / d;
    let b = (hi - o) / d;
    return vec2f(min(a, b), max(a, b));
}


fn intersect_clip(
    ray: Ray,
    box_min: vec3f,
    box_max: vec3f
) -> vec2f {
    let tx = axis_range(
        ray.origin.x,
        ray.direction.x,
        box_min.x,
        box_max.x
    );

    let ty = axis_range(
        ray.origin.y,
        ray.direction.y,
        box_min.y,
        box_max.y
    );

    let tz = axis_range(
        ray.origin.z,
        ray.direction.z,
        box_min.z,
        box_max.z
    );

    let t_enter = max(
        max(tx.x, ty.x),
        max(tz.x, 0.0)
    );

    let t_exit = min(
        min(tx.y, ty.y),
        tz.y
    );

    return vec2f(t_enter, t_exit);
}


fn init_dda(
    ray: Ray,
    t0: f32,
    grid_origin: vec3f,
    cell_size: f32
) -> Dda {
    let pos =
        ray.origin +
        ray.direction * (t0 + EPS);

    let cell = vec3i(floor(
        (pos - grid_origin) / cell_size
    ));

    let step = select(
        vec3i(-1),
        vec3i(1),
        ray.direction >= vec3f(0.0)
    );

    let moving = abs(ray.direction) > vec3f(1e-8);

    // Avoid division by zero for parallel axes.
    let inv_dir = select(
        vec3f(0.0),
        vec3f(1.0) / ray.direction,
        moving
    );

    let offset = select(
        vec3f(0.0),
        vec3f(1.0),
        step > vec3i(0)
    );

    let boundary =
        grid_origin +
        (vec3f(cell) + offset) * cell_size;

    let next_t = select(
        vec3f(INF),
        (boundary - ray.origin) * inv_dir,
        moving
    );

    let delta_t = select(
        vec3f(INF),
        vec3f(cell_size) * abs(inv_dir),
        moving
    );

    return Dda(
        cell,
        step,
        next_t,
        delta_t
    );
}


fn advance_dda(d: Dda) -> DdaAdvance {
    var state = d;

    let next_t = min(
        min(state.next_t.x, state.next_t.y),
        state.next_t.z
    );

    var normal = vec3f(0.0);

    if (state.next_t.x <= next_t + 1e-5) {
        state.cell.x += state.step.x;
        state.next_t.x += state.delta_t.x;

        if (dot(normal, normal) == 0.0) {
            normal = vec3f(-f32(state.step.x), 0.0, 0.0);
        }
    }

    if (state.next_t.y <= next_t + 1e-5) {
        state.cell.y += state.step.y;
        state.next_t.y += state.delta_t.y;

        if (dot(normal, normal) == 0.0) {
            normal = vec3f(0.0, -f32(state.step.y), 0.0);
        }
    }

    if (state.next_t.z <= next_t + 1e-5) {
        state.cell.z += state.step.z;
        state.next_t.z += state.delta_t.z;

        if (dot(normal, normal) == 0.0) {
            normal = vec3f(0.0, 0.0, -f32(state.step.z));
        }
    }

    return DdaAdvance(state, next_t, normal);
}


fn flatten3(p: vec3u, dim: u32) -> u32 {
    return (p.z * dim + p.y) * dim + p.x;
}


fn trace_brick(
    ray: Ray,
    brick_cell: vec3i,
    brick_id: u32,
    t_begin: f32,
    t_end: f32,
    entry_normal: vec3f,
    clip_min: vec3f
) -> Hit {

    var dda = init_dda(
        ray,
        t_begin,
        clip_min,
        1.0
    );

    var t = t_begin;
    var normal = entry_normal;

    let brick_offset = brick_id * VOXELS_PER_BRICK;
    let brick_min = brick_cell * BRICK_SIZE;

    // A ray can cross at most a small number
    // of voxel cells inside an 8x8x8 brick.
    for (var i = 0u; i < 32u; i += 1u) {
        if (t >= t_end) {
            break;
        }
        let local_cell = dda.cell - brick_min;
        // We have left the current brick.
        if (
            any(local_cell < vec3i(0)) ||
            any(local_cell >= vec3i(BRICK_SIZE))
        ) {
            break;
        }
        let local_index = flatten3(
            vec3u(local_cell),
            u32(BRICK_SIZE)
        );
        let address = brick_offset + local_index;
        let material = brick_pool[address];
        if (material != 0u) {
            return Hit(
                true,
                t,
                normal,
                material_color(material),
                dda.cell
            );
        }
        let advance = advance_dda(dda);
        if (advance.t >= t_end) {
            break;
        }
        dda = advance.state;
        t = advance.t;
        normal = advance.normal;
    }

    return HIT_MISS;
}


fn trace_world(ray: Ray) -> Hit {
    let clip_min = vec3f(clip.origin.xyz);
    let clip_max =
        clip_min + vec3f(CLIP_WORLD_SIZE);
    let interval = intersect_clip(
        ray,
        clip_min,
        clip_max
    );
    if (interval.y < interval.x) {
        return HIT_MISS;
    }
    var t = interval.x;
    var dda = init_dda(
        ray,
        t,
        clip_min,
        BRICK_WORLD_SIZE
    );
    var entry_normal = vec3f(0.0);

    // At most 32+32+32 brick crossings.
    for (var i = 0u; i < 96u; i += 1u) {
        // Stop outside the clipmap.
        if (
            any(dda.cell < vec3i(0)) ||
            any(dda.cell >= vec3i(CLIP_DIM))
        ) {
            break;
        }
        let brick_index = flatten3(
            vec3u(dda.cell),
            u32(CLIP_DIM)
        );
        let brick_id = brick_map[brick_index];
        // Calculate where the ray leaves this brick.
        let advance = advance_dda(dda);

        let brick_end = min(
            advance.t,
            interval.y
        );
        // Only enter the inner DDA for occupied bricks.
        if (
            brick_id != EMPTY_BRICK &&
            brick_end > t
        ) {
            let hit = trace_brick(
                ray,
                dda.cell,
                brick_id,
                t,
                brick_end,
                entry_normal,
                clip_min
            );

            if (hit.found) {
                return hit;
            }
        }
        // We reached the clipmap boundary.
        if (advance.t >= interval.y) {
            break;
        }
        dda = advance.state;
        t = advance.t;
        entry_normal = advance.normal;
    }

    return HIT_MISS;
}


@compute @workgroup_size(WG_X, WG_Y)
fn main(@builtin(global_invocation_id) id: vec3u) {
    let screen_size = textureDimensions(output_texture);

    let uv = (vec2f(id.xy) + 0.5) / vec2f(screen_size);
    let ray = ray_from_camera(
        camera.inv_view_proj,
        camera.position,
        uv
    );

    let hit = trace_world(ray);
    var color = vec3f(0.08, 0.12, 0.18);

    if (hit.found) {
        var normal = -ray.direction;
        if (dot(hit.normal, hit.normal) > 0.5) {
            normal = hit.normal;
        }
        let light_dir = normalize(
            vec3f(-0.4, 0.8, 0.3)
        );
        let diffuse = max(
            dot(normal, light_dir),
            0.0
        );
        let base = hit.color;
        let debug_color = vec3f(
            f32(hit.voxel_coord.x % BRICK_SIZE) / f32(BRICK_SIZE),
            f32(hit.voxel_coord.y % BRICK_SIZE) / f32(BRICK_SIZE),
            f32(hit.voxel_coord.z % BRICK_SIZE) / f32(BRICK_SIZE)
        );
        color = mix(base, debug_color, 0.5) * (0.2 + 0.8 * diffuse);
    }

    textureStore(
        output_texture,
        vec2i(id.xy),
        vec4f(color, 1.0)
    );
}


fn material_color(id: u32) -> vec3f {
    if (id == 1u) {
        return vec3f(0.25, 0.65, 0.25);
    }
    if (id == 2u) {
        return vec3f(0.85, 0.25, 0.15);
    }
    return vec3f(0.8, 0.8, 0.8);
}
