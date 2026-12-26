import package::ray::{Ray, ray_from_camera};


override WG_X: u32 = 8;
override WG_Y: u32 = 8;


struct Camera {
    view_proj: mat4x4f,
    inv_view_proj: mat4x4f,
    position: vec3f
}


@group(0) @binding(0)
var<uniform> camera: Camera;

@group(1) @binding(0)
var output_texture: texture_storage_2d<rgba16float, write>;


@compute @workgroup_size(WG_X, WG_Y)
fn main(@builtin(global_invocation_id) id: vec3u) {
    let screen_size = textureDimensions(output_texture);
    let uv = (vec2f(id.xy) + 0.5) / vec2f(screen_size);
    let ray = ray_from_camera(camera.inv_view_proj, camera.position, uv);

    let color = ray.direction;

    textureStore(
        output_texture,
        vec2i(id.xy),
        vec4f(color, 1.0)
    );
}
