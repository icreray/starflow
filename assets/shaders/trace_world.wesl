import package::ray::{Ray, ray_point_at, ray_from_camera};
import package::consts::{INF, TIE_EPS, PARALLEL_EPS};
import package::dda::{Dda, dda_init, dda_step};
import package::voxel_data::{
    CHUNK_SIZE, MAP_SIZE, LOD_COUNT,
    KIND_EMPTY, KIND_UNIFORM, KIND_MIXED, KIND_MISSING,
    world, map, occupancy, voxels,
    find_chunk, load_voxel
};

override WG_X: u32 = 8;
override WG_Y: u32 = 8;


// -- Trace result types

struct RayAabbHit {
    hit: bool,
    t_enter: f32,
    t_exit: f32,
    normal: vec3i,
}

struct WorldHit {
    hit: bool,
    t: f32,
    position: vec3f,
    normal: vec3i,
    voxel: u32,
    lod: u32
}

const WORLD_MISS = WorldHit(false, 0.0, vec3f(0.0), vec3i(0), 0u, 0u);


// -- World AABB intersection --

fn intersect_world(
    ray: Ray,
    box_min: vec3f,
    box_max: vec3f
) -> RayAabbHit {
    
    let is_moving = abs(ray.direction) > vec3f(PARALLEL_EPS);
    let inv_dir = 1.0 / ray.direction;

    let t0 = (box_min - ray.origin) * inv_dir;
    let t1 = (box_max - ray.origin) * inv_dir;

    let t_near_axis = select(vec3f(-INF), min(t0, t1), is_moving);
    let t_far_axis = select(vec3f(INF), max(t0, t1), is_moving);

    let is_outside = (!is_moving) &
        ((ray.origin < box_min) | (ray.origin >= box_max));

    let t_near = max(t_near_axis.x, max(t_near_axis.y, t_near_axis.z));
    let t_far = min(t_far_axis.x, min(t_far_axis.y, t_far_axis.z));
    let t_enter = max(t_near, 0.0);

    if (!any(is_moving) || any(is_outside) || t_far <= t_enter) {
        return RayAabbHit(false, 0.0, 0.0, vec3i(0));
    }

    var normal = vec3i(0);

    if (t_near >= 0.0) {
        let eps = TIE_EPS * max(1.0, abs(t_near));
        let entry_axes = is_moving &
            (abs(t_near_axis - vec3f(t_near)) <= vec3f(eps));

        normal = -vec3i(sign(ray.direction)) * vec3i(entry_axes);
    }

    return RayAabbHit(true, t_enter, t_far, normal);
}


// -- Main trace function --

fn trace_world(ray: Ray) -> WorldHit {
    // World dims
    let base_voxel_size = world.base_voxel_size.xyz;
    let base_chunk_size = base_voxel_size * f32(CHUNK_SIZE);
    let world_chunk_dims = MAP_SIZE << (LOD_COUNT - 1u);

    let world_half_chunks =
        i32((MAP_SIZE << (LOD_COUNT - 1u)) / 2u);

    let world_half_extent =
        vec3f(f32(world_half_chunks)) * base_chunk_size;

    let world_min = world.origin.xyz - world_half_extent;
    let world_max = world.origin.xyz + world_half_extent;

    // Clip ray against world
    let aabb = intersect_world(ray, world_min, world_max);
    if (!aabb.hit) {
        return WORLD_MISS;
    }

    // Rebase ray to world entry
    var clipped_ray = ray;
    clipped_ray.origin = ray_point_at(ray, aabb.t_enter);
    let world_exit = aabb.t_exit - aabb.t_enter;

    // --------------------------------------------------
    // OUTER DDA: base chunk traversal
    // --------------------------------------------------

    var outer = dda_init(
        clipped_ray,
        world.origin.xyz,
        base_chunk_size,
        aabb.normal
    );

    loop {
        // Check world bounds.
        let half = vec3i(world_half_chunks);
        if (any(outer.cell < -half) ||
            any(outer.cell >= half)) {
            break;
        }

        // Current outer segment
        let page_exit = min(
            outer.t_max.x,
            min(outer.t_max.y, outer.t_max.z)
        );
        let segment_end = min(page_exit, world_exit);
        let segment_length = segment_end - outer.t;
        if (segment_length <= 0.0) {
            break;
        }

        // Resolve finest lod
        let chunk = find_chunk(outer.cell);

        if (chunk.kind == KIND_EMPTY || chunk.kind == KIND_MISSING) {
            // Nothing to trace in this segment.
        }
        else if (chunk.kind == KIND_UNIFORM) {
            if (chunk.id != 0u) {
                let hit_t = aabb.t_enter + outer.t;

                return WorldHit(
                    true,
                    hit_t,
                    ray_point_at(ray, hit_t),
                    outer.normal,
                    chunk.id,
                    chunk.lod
                );
            }
        }
        else if (chunk.kind == KIND_MIXED) {
            let scale = 1u << chunk.lod;
            
            // Coarse chunk origin in world coordinates.
           let chunk_base_pos =
                (chunk.page - vec3i(i32(MAP_SIZE / 2u)))
                * i32(scale);

            let chunk_min = world.origin.xyz +
                vec3f(chunk_base_pos) * base_chunk_size;

            let voxel_size = base_voxel_size * f32(scale);
            var local_ray = clipped_ray;
            local_ray.origin = ray_point_at(
                clipped_ray,
                outer.t
            );

            // ------------------------------------------
            // INNER DDA: voxel traversal
            // ------------------------------------------

            var inner = dda_init(
                local_ray,
                chunk_min,
                voxel_size,
                outer.normal
            );

            loop {
                if (inner.t >= segment_length) {
                    break;
                }
                if (any(inner.cell < vec3i(0)) ||
                    any(inner.cell >= vec3i(i32(CHUNK_SIZE)))) {
                    break;
                }
                // TODO: Use occupancy mask to skip empty areas
                let material = load_voxel(
                    chunk.id,
                    inner.cell
                );
                if (material != 0u) {
                    let hit_t = aabb.t_enter +
                        outer.t +
                        inner.t;

                    return WorldHit(
                        true,
                        hit_t,
                        ray_point_at(ray, hit_t),
                        inner.normal,
                        material,
                        chunk.lod
                    );
                }
                let voxel_exit = min(
                    inner.t_max.x,
                    min(inner.t_max.y, inner.t_max.z)
                );
                if (voxel_exit >= segment_length) {
                    break;
                }
                dda_step(&inner);
            }
        }

        if (segment_end >= world_exit) {
            break;
        }
        dda_step(&outer);
    }

    return WORLD_MISS;
}


struct Camera {
    view_proj: mat4x4f,
    inv_view_proj: mat4x4f,
    position: vec3f
}


@group(1) @binding(0)
var<uniform> camera: Camera;

@group(2) @binding(0)
var output_texture: texture_storage_2d<rgba16float, write>;

fn trace_color(ray: Ray) -> vec3f {
    const SKY_COLOR: vec3f = vec3f(0.05, 0.05, 0.15);
    const LIGHT_COLOR: vec3f = vec3f(0.8, 0.7 ,0.3);
    const LIGHT_POS: vec3f = vec3f(1e3, 1e5, 1e5);

    let hit = trace_world(ray);
    if (!hit.hit) {
        return SKY_COLOR;
    }

    let normal = vec3f(hit.normal);
    let base_color = material_color(hit.voxel);
    
    let ambient = 0.05;
    let light_dir = normalize(LIGHT_POS - hit.position);
    let diffuse = LIGHT_COLOR * max(dot(normal, light_dir), 0.0);

    let shininess = 32.0;
    let h = normalize(light_dir - ray.direction);
    let specular = LIGHT_COLOR * pow(max(dot(normal, h), 0.0), shininess) * 0.5;

    let freshnel = pow(1.0 - max(dot(normal, -ray.direction), 0.0), 3.0) * 0.2;
    let rim = LIGHT_COLOR * freshnel;

    return base_color * (ambient + diffuse) + specular + rim;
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

    var color = trace_color(ray);

    textureStore(
        output_texture,
        vec2i(id.xy),
        vec4f(color, 1.0)
    );
}


fn material_color(material: u32) -> vec3f {
    switch material {
        case 1u: { return vec3f(0.3, 0.3, 0.3); }
        case 2u: { return vec3f(0.9, 0.3, 0.2); }
        case 3u: { return vec3f(0.3, 0.9, 0.3); }
        case 4u: { return vec3f(0.8, 0.8, 0.8); }
        default: { return vec3f(0.5, 0.5, 0.5); }
    }
}