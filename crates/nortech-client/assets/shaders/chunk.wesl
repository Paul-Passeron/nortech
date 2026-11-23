import bevy_pbr::render::mesh_functions::{get_world_from_local, mesh_position_local_to_clip};

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) texture_id: u32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) color: vec4<f32>,
};

fn color_of_texture(texture_id: u32) -> vec4<f32> {
    switch texture_id {
        case 1u: { return vec4<f32>(0.26, 0.14, 0.07, 1.0); }
        case 2u: { return vec4<f32>(0.19, 0.19, 0.19, 1.0); }
        case 3u: { return vec4<f32>(0.19, 0.65, 0.19, 1.0); }
        default: { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
    }
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    let light_direction = normalize(vec3(0.1, 0.3, 0.58));
    var out: VertexOutput;
    let world_from_local = get_world_from_local(vertex.instance_index);
    out.clip_position = mesh_position_local_to_clip(world_from_local, vec4<f32>(vertex.position, 1.0));
    let coeff = ((dot(light_direction, vertex.normal) + 1.0) / 2.0) * 0.8 + 0.2;
    out.color = color_of_texture(vertex.texture_id) * coeff;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
