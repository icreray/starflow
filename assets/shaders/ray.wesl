struct Ray {
    origin: vec3f,
    direction: vec3f
}

fn ray_point_at(ray: Ray, t: f32) -> vec3f {
    return ray.origin + t * ray.direction;
}

fn ray_from_camera(inv_view_proj: mat4x4f, camera_pos: vec3f, uv: vec2f) -> Ray {
    let ndc = uv * 2.0 - 1.0;
    let far_h = inv_view_proj * vec4f(ndc, 1.0, 1.0);
    let far_world = far_h.xyz / far_h.w;

    return Ray(
        camera_pos,
        normalize(far_world - camera_pos.xyz)
    );
}
