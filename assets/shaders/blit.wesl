import package::fullscreen::VertexOutput;


// @group(0) @binding(0)
// var source_texture: texture_2d<f32>;

// @group(0) @binding(1)
// var source_sampler: sampler;s


@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
    // var color = textureSample(source_texture, source_sampler, in.uv);
    let color = vec4f(in.uv, 1.0, 1.0);
    return color;
}
