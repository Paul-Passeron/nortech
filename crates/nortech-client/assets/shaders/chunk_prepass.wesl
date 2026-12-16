import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};

@if(MOTION_VECTOR_PREPASS)
import bevy_pbr::render::pbr_prepass_functions::calculate_motion_vector;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var atlas_texture: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var atlas_sampler: sampler;

const ALPHA_CUTOFF: f32 = 0.5;

fn discard_cut_out(in: VertexOutput) {
    let layer = u32(round(in.uv_b.x));
    let alpha = textureSample(atlas_texture, atlas_sampler, in.uv, layer).a;
    if alpha < ALPHA_CUTOFF {
        discard;
    }
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    discard_cut_out(in);

    var out: FragmentOutput;

@if(NORMAL_PREPASS)
    out.normal = vec4(normalize(in.world_normal) * 0.5 + vec3(0.5), 1.0);

@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;

@if(MOTION_VECTOR_PREPASS)
    out.motion_vector = calculate_motion_vector(in.world_position, in.previous_world_position);

    return out;
}
@else
@fragment
fn fragment(in: VertexOutput) {
    discard_cut_out(in);
}
