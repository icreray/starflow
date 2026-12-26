struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};


@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    let ndc = vec2f(
        f32(i32(index & 1u) * 4 - 1),
        f32(i32(index & 2u) * 2 - 1)
    );

    return VertexOutput(
        vec4f(ndc, 0.0, 1.0),
        vec2f(
            (ndc.x + 1.0) * 0.5,
            (1.0 - ndc.y) * 0.5
        )
    );
}
